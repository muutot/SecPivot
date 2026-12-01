//! Lock-free save/persist primitives: build the decrypted `Database`, run the
//! KDF, serialize, and write to local disk or remote storage (extracted from
//! mod.rs).

use super::helpers::{
    apply_cipher, apply_compression, apply_kdf, build_database_key, classify_open_error,
    write_database_bytes,
};
use super::RemoteMode;
use crate::remote::backup::{remote_key_basename, validate_remote_key, write_local_copy};
use crate::remote::RemoteStorage;
use chrono::{NaiveDateTime, SubsecRound, Utc};
use keepass::{Database, DatabaseKey};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use zeroize::Zeroizing;

/// A successful authoritative commit can carry a failed optional mirror or
/// local backup-retention cleanup.
/// Callers must adopt its hash/key and surface the warning, never retry as if
/// the upload had failed.
#[derive(Debug)]
pub(crate) struct PersistOutcome {
    pub hash: [u8; 32],
    pub mirror_warning: Option<String>,
}

impl From<[u8; 32]> for PersistOutcome {
    fn from(hash: [u8; 32]) -> Self {
        Self {
            hash,
            mirror_warning: None,
        }
    }
}

pub(crate) enum SaveTarget {
    Local(PathBuf),
    LocalBackup {
        path: PathBuf,
        settings: crate::config::LocalBackupSettings,
    },
    Remote {
        storage: Arc<dyn RemoteStorage>,
        key: String,
        mode: RemoteMode,
        local_dir: PathBuf,
        backup_count: usize,
        backup_template: String,
        base_hash: [u8; 32],
    },
}

impl SaveTarget {
    pub(crate) fn local(path: &Path, settings: &crate::config::LocalBackupSettings) -> Self {
        if settings.enabled && !super::file_io::is_document_uri(path) {
            Self::LocalBackup {
                path: path.to_path_buf(),
                settings: settings.clone(),
            }
        } else {
            Self::Local(path.to_path_buf())
        }
    }
}

fn save_local_database(
    db: &Database,
    path: &Path,
    key: DatabaseKey,
    settings: &crate::config::LocalBackupSettings,
) -> Result<PersistOutcome, String> {
    persist_snapshot(db, &key, &SaveTarget::local(path, settings), false)
}

/// Error prefix for a save that detected the remote file changed elsewhere.
/// The frontend matches this marker to offer 覆盖远程/下载远程/保留本地.
/// Single source lives in the remote module (conditional-write conflicts use
/// the same wire format).
pub(crate) const REMOTE_CHANGED_MARKER: &str = crate::remote::REMOTE_CONFLICT_MARKER;

/// New keyfile bytes stay guarded through preparation and result handoff.
/// Transfer the bytes only when a session actually adopts them.
pub(crate) type PreparedKeyfile = Zeroizing<Option<Vec<u8>>>;

/// Result of a remote open/create: database, guarded keyfile, normalized key
/// and the SHA-256 of the remote file bytes (the sync base hash).
type PreparedRemote = (Database, PreparedKeyfile, String, PersistOutcome);

/// Everything `persist_save` needs. `password`/`keyfile` are clones so the
/// KDF can run without the lock; both stay guarded until the job exits. `revision`
/// records the session's edit counter so the completion step can tell whether
/// edits landed while the save ran.
pub(crate) struct SaveJob {
    pub db: Database,
    pub password: Zeroizing<String>,
    pub keyfile: Zeroizing<Option<Vec<u8>>>,
    pub target: SaveTarget,
    pub revision: u64,
    /// Skip the remote conflict check (explicit "覆盖远程" user choice).
    pub force: bool,
}

/// Snapshot needed to download and replace a remote session without holding
/// the registry lock across transport I/O or KDF parsing.
pub(crate) struct RemoteRead {
    pub storage: Arc<dyn RemoteStorage>,
    pub key: String,
}
pub(crate) fn read_remote_file(
    source: RemoteRead,
) -> Result<super::open_file::CapturedOpenFile, String> {
    let key = validate_remote_key(&source.key)?;
    let bytes = source
        .storage
        .get(&key)
        .map_err(|e| format!("下载远程最新版本失败: {e}"))?;
    super::open_file::CapturedOpenFile::new(bytes)
}

pub(crate) struct RemoteRefreshJob {
    #[cfg(test)]
    pub storage: Arc<dyn RemoteStorage>,
    pub key: String,
    pub password: Zeroizing<String>,
    pub keyfile: Zeroizing<Option<Vec<u8>>>,
    pub mode: RemoteMode,
    pub local_dir: PathBuf,
    pub backup_count: usize,
    pub backup_template: String,
    pub revision: u64,
}

/// Snapshot needed to download, merge and upload a remote session without
/// holding the registry lock. Completion adopts the result only when the
/// originating session revision is unchanged.
pub(crate) struct RemoteMergeJob {
    pub local_db: Database,
    pub storage: Arc<dyn RemoteStorage>,
    pub key: String,
    pub password: Zeroizing<String>,
    pub keyfile: Zeroizing<Option<Vec<u8>>>,
    pub mode: RemoteMode,
    pub local_dir: PathBuf,
    pub backup_count: usize,
    pub backup_template: String,
    pub revision: u64,
}

pub(crate) struct RemoteRefreshResult {
    pub db: Database,
    pub base_hash: [u8; 32],
}

pub(crate) struct RemoteMergeResult {
    pub db: Database,
    pub base_hash: [u8; 32],
    pub mirror_warning: Option<String>,
}

/// Classified remote-merge failure. Only persistence failures should count
/// toward the session's read-only degradation; download, decrypt and merge
/// errors happened before any save was attempted.
#[derive(Debug)]
pub(crate) struct RemoteMergeError {
    pub message: String,
    pub persist_failure: bool,
}

/// Read an optional keyfile into memory (called without the session lock).
/// Capped at 10 MiB: a keyfile is key material, never a multi-GB blob, and an
/// uncapped read turns a misclick into an OOM.
pub(crate) fn read_keyfile(keyfile: Option<&Path>) -> Result<Option<Vec<u8>>, String> {
    const MAX_KEYFILE_BYTES: u64 = 10 * 1024 * 1024;
    match keyfile {
        Some(keyfile_path) => {
            // Metadata is unavailable for mobile document URIs, so the length
            // is checked after the read there instead.
            if !super::file_io::is_document_uri(keyfile_path) {
                let meta = std::fs::metadata(keyfile_path)
                    .map_err(|e| format!("无法读取密钥文件: {e}"))?;
                if meta.len() > MAX_KEYFILE_BYTES {
                    return Err("密钥文件超过 10 MiB 上限".to_owned());
                }
            }
            let bytes =
                super::file_io::read_with_limit(keyfile_path, "密钥文件", MAX_KEYFILE_BYTES)?;
            if bytes.len() as u64 > MAX_KEYFILE_BYTES {
                return Err("密钥文件超过 10 MiB 上限".to_owned());
            }
            Ok(Some(bytes))
        }
        None => Ok(None),
    }
}

/// Lock-free half of `open`: read the file, build the key (KDF) and parse
/// the database. Returns the decrypted `Database` plus the keyfile bytes.
pub(crate) fn prepare_local_open(
    path: &Path,
    password: &str,
    keyfile: Option<&Path>,
) -> Result<(Database, PreparedKeyfile, [u8; 32]), String> {
    let file = super::open_file::CapturedOpenFile::local(path)?.authorize(false)?;
    prepare_local_open_captured(file, password, keyfile, || Ok(()))
}

/// IPC supplies an exact-byte authorized input; internal callers cannot
/// silently accept a newer minor without choosing an explicit policy.
pub(crate) fn prepare_local_open_captured(
    file: super::open_file::AuthorizedOpenFile,
    password: &str,
    keyfile: Option<&Path>,
    admitted: impl FnOnce() -> Result<(), String>,
) -> Result<(Database, PreparedKeyfile, [u8; 32]), String> {
    let keyfile_bytes = Zeroizing::new(read_keyfile(keyfile)?);
    let key = build_database_key(password, keyfile_bytes.as_deref())?;
    let db = Database::parse(file.bytes(), key).map_err(classify_open_error)?;
    admitted()?;
    Ok((db, keyfile_bytes, crate::crypto::sha256_bytes(file.bytes())))
}

/// Lock-free half of `create`: build the database, run the KDF and write the
/// new vault file. Returns the database plus the keyfile bytes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_local_create(
    path: &Path,
    password: &str,
    kdf: &str,
    cipher: &str,
    compression: &str,
    keyfile: Option<&Path>,
    settings: &crate::config::LocalBackupSettings,
) -> Result<(Database, PreparedKeyfile, PersistOutcome), String> {
    let keyfile_bytes = Zeroizing::new(read_keyfile(keyfile)?);
    let key = build_database_key(password, keyfile_bytes.as_deref())?;
    let mut db = Database::new();
    db.meta.master_key_changed = Some(Utc::now().naive_utc().trunc_subsecs(0));
    apply_kdf(&mut db, kdf)?;
    apply_cipher(&mut db, cipher)?;
    apply_compression(&mut db, compression)?;
    let outcome = save_local_database(&db, path, key, settings)?;
    Ok((db, keyfile_bytes, outcome))
}

/// Lock-free half of `open_remote`: validate the key, download from S3
/// (network), build the key (KDF), parse, and mirror locally if requested.
/// Returns the database, keyfile bytes and the normalized object key.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_remote_open(
    storage: Arc<dyn RemoteStorage>,
    key: &str,
    password: &str,
    keyfile: Option<&Path>,
    mode: RemoteMode,
    local_dir: &Path,
    backup_count: usize,
    backup_template: &str,
) -> Result<PreparedRemote, String> {
    let key = validate_remote_key(key)?;
    let data = storage
        .get(&key)
        .map_err(|e| format!("下载远程文件失败: {e}"))?;
    let file = super::open_file::CapturedOpenFile::new(data)?.authorize(false)?;
    prepare_remote_open_captured(
        file,
        &key,
        password,
        keyfile,
        mode,
        local_dir,
        backup_count,
        backup_template,
        || Ok(()),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_remote_open_captured(
    file: super::open_file::AuthorizedOpenFile,
    key: &str,
    password: &str,
    keyfile: Option<&Path>,
    mode: RemoteMode,
    local_dir: &Path,
    backup_count: usize,
    backup_template: &str,
    admitted: impl FnOnce() -> Result<(), String>,
) -> Result<PreparedRemote, String> {
    let key = validate_remote_key(key)?;
    let keyfile_bytes = Zeroizing::new(read_keyfile(keyfile)?);
    let db_key = build_database_key(password, keyfile_bytes.as_deref())?;
    let db = Database::parse(file.bytes(), db_key).map_err(classify_open_error)?;
    admitted()?;
    if mode == RemoteMode::SaveLocal {
        write_local_copy(
            local_dir,
            &remote_key_basename(&key),
            file.bytes(),
            backup_count,
            backup_template,
        )?;
    }
    Ok((
        db,
        keyfile_bytes,
        key,
        crate::crypto::sha256_bytes(file.bytes()).into(),
    ))
}

/// Lock-free half of `create_remote`: build the database, run the KDF,
/// serialize, upload through the configured remote transport and mirror locally
/// if requested.
/// Returns the database, keyfile bytes and the normalized object key.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_remote_create(
    storage: Arc<dyn RemoteStorage>,
    key: &str,
    password: &str,
    kdf: &str,
    cipher: &str,
    compression: &str,
    keyfile: Option<&Path>,
    mode: RemoteMode,
    local_dir: &Path,
    backup_count: usize,
    backup_template: &str,
) -> Result<PreparedRemote, String> {
    let key = validate_remote_key(key)?;
    let keyfile_bytes = Zeroizing::new(read_keyfile(keyfile)?);
    let db_key = build_database_key(password, keyfile_bytes.as_deref())?;
    let mut db = Database::new();
    db.meta.master_key_changed = Some(Utc::now().naive_utc().trunc_subsecs(0));
    apply_kdf(&mut db, kdf)?;
    apply_cipher(&mut db, cipher)?;
    apply_compression(&mut db, compression)?;
    let mut buffer = Vec::new();
    db.save(&mut Cursor::new(&mut buffer), db_key)
        .map_err(|e| format!("序列化数据库失败: {e}"))?;
    storage
        .put(&key, &buffer)
        .map_err(|e| format!("上传远程文件失败: {e}"))?;
    let mirror_warning = if mode == RemoteMode::SaveLocal {
        write_local_copy(
            local_dir,
            &remote_key_basename(&key),
            &buffer,
            backup_count,
            backup_template,
        )
        .err()
        .map(|e| format!("远程已保存，本地副本更新失败: {e}"))
    } else {
        None
    };
    Ok((
        db,
        keyfile_bytes,
        key,
        PersistOutcome {
            hash: crate::crypto::sha256_bytes(&buffer),
            mirror_warning,
        },
    ))
}

/// Serialize `db` with `key` and persist it to the given target. Runs
/// entirely outside the session lock.
pub(crate) fn persist_snapshot(
    db: &Database,
    key: &DatabaseKey,
    target: &SaveTarget,
    force: bool,
) -> Result<PersistOutcome, String> {
    let mut buffer = Vec::new();
    db.save(&mut Cursor::new(&mut buffer), key.clone())
        .map_err(|e| format!("序列化数据库失败: {e}"))?;
    match target {
        SaveTarget::Remote {
            storage,
            key,
            mode,
            local_dir,
            backup_count,
            backup_template,
            base_hash,
        } => {
            if !force {
                // Conflict check: refuse to overwrite a remote file that
                // changed since it was opened/last saved. The observed ETag
                // preconditioned the upload below, so a writer that slips in
                // between the check and the put is rejected (HTTP 412) rather
                // than silently clobbered.
                let (current, etag) = storage
                    .get_with_etag(key)
                    .map_err(|e| format!("读取远程当前版本失败: {e}"))?;
                let conflict = |current: &[u8]| {
                    format!(
                        "{REMOTE_CHANGED_MARKER}远程库已被其他设备修改（远程 {} 字节 / 本地 {} 字节），请选择合并、覆盖远程、下载远程或保留本地",
                        current.len(),
                        buffer.len(),
                    )
                };
                if crate::crypto::sha256_bytes(&current) != *base_hash {
                    return Err(conflict(&current));
                }
                if etag.is_none() {
                    // Servers without ETag support cannot precondition the
                    // upload: re-read immediately before the put so a writer
                    // that slipped in during serialization is still caught.
                    // Best-effort (a writer inside the final RTT still wins),
                    // but it closes the wide serialize-then-put window.
                    let (current, _) = storage
                        .get_with_etag(key)
                        .map_err(|e| format!("读取远程当前版本失败: {e}"))?;
                    if crate::crypto::sha256_bytes(&current) != *base_hash {
                        return Err(conflict(&current));
                    }
                }
                storage
                    .put_if_match(key, &buffer, etag.as_deref())
                    .map_err(|e| format!("上传远程文件失败: {e}"))?;
            } else {
                storage
                    .put(key, &buffer)
                    .map_err(|e| format!("上传远程文件失败: {e}"))?;
            }
            let mirror_warning = if *mode == RemoteMode::SaveLocal {
                write_local_copy(
                    local_dir,
                    &remote_key_basename(key),
                    &buffer,
                    *backup_count,
                    backup_template,
                )
                .err()
                .map(|e| format!("远程已保存，本地副本更新失败: {e}"))
            } else {
                None
            };
            Ok(PersistOutcome {
                hash: crate::crypto::sha256_bytes(&buffer),
                mirror_warning,
            })
        }
        SaveTarget::Local(path) => {
            write_database_bytes(path, &buffer)?;
            Ok(crate::crypto::sha256_bytes(&buffer).into())
        }
        SaveTarget::LocalBackup { path, settings } => {
            let warning = super::local_backup::write(path, &buffer, settings)?;
            Ok(PersistOutcome {
                hash: crate::crypto::sha256_bytes(&buffer),
                mirror_warning: warning,
            })
        }
    }
}

/// Full lock-free save: derive the session key (KDF), then serialize and
/// persist. Secret clones are zeroized afterwards.
pub(crate) fn persist_save(job: SaveJob) -> Result<PersistOutcome, String> {
    persist_save_with_db(job).map(|(_, hash)| hash)
}

/// Persist a save job and return its database snapshot for a later locked
/// adoption step. Secret clones are wiped even when key construction fails.
pub(crate) fn persist_save_with_db(job: SaveJob) -> Result<(Database, PersistOutcome), String> {
    let key = build_database_key(&job.password, job.keyfile.as_deref())?;
    let hash = persist_snapshot(&job.db, &key, &job.target, job.force)?;
    Ok((job.db, hash))
}

/// Lock-free persist with an externally supplied master key (used by
/// `change_master_key`). The caller owns the new password/keyfile.
pub(crate) fn persist_change(
    mut db: Database,
    password: &str,
    keyfile: Option<&[u8]>,
    target: &SaveTarget,
) -> Result<(PersistOutcome, NaiveDateTime), String> {
    let key = build_database_key(password, keyfile)?;
    // KDBX timestamps have whole-second precision. Return the exact value
    // that was committed so concurrent edits and later saves retain it.
    let changed_at = Utc::now().naive_utc().trunc_subsecs(0);
    db.meta.master_key_changed = Some(changed_at);
    // Consume the one-time request in the same authoritative write as the
    // new key. A failed write leaves the live request available for retry.
    if db.meta.master_key_change_force_once == Some(true) {
        db.meta.master_key_change_force_once = Some(false);
    }
    let outcome = persist_snapshot(&db, &key, target, false)?;
    Ok((outcome, changed_at))
}

/// Download, decrypt and optionally mirror the latest remote database. Runs
/// entirely outside the session lock; cloned secrets are always zeroized.
#[cfg(test)]
pub(crate) fn persist_remote_refresh(job: RemoteRefreshJob) -> Result<RemoteRefreshResult, String> {
    let file = read_remote_file(RemoteRead {
        storage: job.storage.clone(),
        key: job.key.clone(),
    })?
    .authorize(false)?;
    persist_remote_refresh_captured(job, file, || Ok(()))
}
pub(crate) fn persist_remote_refresh_captured(
    job: RemoteRefreshJob,
    file: super::open_file::AuthorizedOpenFile,
    admitted: impl FnOnce() -> Result<(), String>,
) -> Result<RemoteRefreshResult, String> {
    let db_key = build_database_key(&job.password, job.keyfile.as_deref())?;
    let db = Database::parse(file.bytes(), db_key).map_err(classify_open_error)?;
    admitted()?;
    if job.mode == RemoteMode::SaveLocal {
        write_local_copy(
            &job.local_dir,
            &remote_key_basename(&job.key),
            file.bytes(),
            job.backup_count,
            &job.backup_template,
        )
        .map_err(|e| format!("刷新本地副本失败: {e}"))?;
    }
    Ok(RemoteRefreshResult {
        db,
        base_hash: crate::crypto::sha256_bytes(file.bytes()),
    })
}

/// Download, decrypt, merge and upload a remote database outside the session
/// lock. The downloaded bytes are the conflict base, so a racing write still
/// returns `REMOTE_CHANGED`.
#[cfg(test)]
pub(crate) fn persist_remote_merge(
    job: RemoteMergeJob,
) -> Result<RemoteMergeResult, RemoteMergeError> {
    let file = read_remote_file(RemoteRead {
        storage: job.storage.clone(),
        key: job.key.clone(),
    })
    .and_then(|file| file.authorize(false))
    .map_err(|message| RemoteMergeError {
        message,
        persist_failure: false,
    })?;
    persist_remote_merge_captured(job, file, || Ok(()))
}
pub(crate) fn persist_remote_merge_captured(
    job: RemoteMergeJob,
    file: super::open_file::AuthorizedOpenFile,
    mut admitted: impl FnMut() -> Result<(), String>,
) -> Result<RemoteMergeResult, RemoteMergeError> {
    let db_key = build_database_key(&job.password, job.keyfile.as_deref()).map_err(|message| {
        RemoteMergeError {
            message,
            persist_failure: false,
        }
    })?;
    let remote_db =
        Database::parse(file.bytes(), db_key.clone()).map_err(|e| RemoteMergeError {
            message: classify_open_error(e),
            persist_failure: false,
        })?;
    admitted().map_err(|message| RemoteMergeError {
        message,
        persist_failure: false,
    })?;
    let merged = super::merge::merge_databases(&job.local_db, &remote_db).map_err(|message| {
        RemoteMergeError {
            message,
            persist_failure: false,
        }
    })?;
    admitted().map_err(|message| RemoteMergeError {
        message,
        persist_failure: false,
    })?;
    let target = SaveTarget::Remote {
        storage: job.storage.clone(),
        key: job.key.clone(),
        mode: job.mode,
        local_dir: job.local_dir.clone(),
        backup_count: job.backup_count,
        backup_template: job.backup_template.clone(),
        base_hash: crate::crypto::sha256_bytes(file.bytes()),
    };
    let base_hash = persist_snapshot(&merged, &db_key, &target, false).map_err(|message| {
        let persist_failure = !message.starts_with(REMOTE_CHANGED_MARKER);
        RemoteMergeError {
            message,
            persist_failure,
        }
    })?;
    Ok(RemoteMergeResult {
        db: merged,
        base_hash: base_hash.hash,
        mirror_warning: base_hash.mirror_warning,
    })
}

/// Write attachment bytes extracted under the lock (file I/O outside it).
pub(crate) fn write_attachment_file(data: &[u8], dest: &str) -> Result<(), String> {
    super::file_io::write_named(Path::new(dest), data, "附件")
}

/// Write CSV/XML/HTML content built under the lock (file I/O outside it).
pub(crate) fn write_csv_file(path: &str, content: &str) -> Result<(), String> {
    super::file_io::write_named(Path::new(path), content.as_bytes(), "文件")
}

#[cfg(test)]
mod export_tests {
    use super::*;

    #[test]
    fn export_writers_preserve_exact_text_and_attachment_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let text = dir.path().join("export.csv");
        let binary = dir.path().join("attachment.bin");
        let text_path = text.to_str().unwrap();
        let binary_path = binary.to_str().unwrap();
        write_csv_file(text_path, "original").unwrap();
        write_csv_file(text_path, "\u{feff}Title,Password\r\n合成,synthetic\r\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(text).unwrap(),
            "\u{feff}Title,Password\r\n合成,synthetic\r\n"
        );
        write_attachment_file(b"original", binary_path).unwrap();
        write_attachment_file(&[0, 255, 1, 0], binary_path).unwrap();
        assert_eq!(std::fs::read(binary).unwrap(), [0, 255, 1, 0]);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn export_writers_report_failure_without_removing_destination_or_leaving_temp() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("destination");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("keep.txt"), b"keep").unwrap();
        assert!(write_csv_file(target.to_str().unwrap(), "new")
            .unwrap_err()
            .contains("文件"));
        assert!(write_attachment_file(b"new", target.to_str().unwrap())
            .unwrap_err()
            .contains("附件"));
        assert_eq!(std::fs::read(target.join("keep.txt")).unwrap(), b"keep");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
