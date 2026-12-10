//! `VaultSession` lifecycle: open/create/close/save/change-key/save-as plus
//! the lock-free prepare/persist handoff internals (extracted from mod.rs).

use super::helpers::{
    apply_cipher, apply_compression, apply_kdf, wipe_secret_bytes, wipe_secret_string,
};
use super::persist::{
    persist_change, persist_save, persist_save_with_db, prepare_local_create, prepare_local_open,
    prepare_remote_create, prepare_remote_open, read_keyfile, PersistOutcome, RemoteMergeJob,
    RemoteMergeResult, RemoteRefreshJob, RemoteRefreshResult, SaveJob, SaveTarget,
};
use super::serialize::{build_group_tree, custom_data_entries, icon_to_data_url, now_iso};
use super::*;
use crate::remote::{RemoteStorage, REMOTE_URI_PREFIX};
use keepass::config::{CompressionConfig, KdfConfig, OuterCipherConfig};
use keepass::Database;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;
use zeroize::Zeroizing;

/// Consecutive failed saves before the vault degrades to read-only.
const SAVE_FAILURE_READ_ONLY_LIMIT: u32 = 3;

fn apply_database_meta_patch(
    db: &mut Database,
    patch: &DatabaseSettingsPatch,
    entry_templates_group: Option<Uuid>,
) {
    if let Some(history_max_items) = patch.history_max_items {
        db.meta.history_max_items = history_max_items.map(|value| value as isize);
    }
    if let Some(recycle_bin_enabled) = patch.recycle_bin_enabled {
        db.meta.recyclebin_enabled = recycle_bin_enabled;
    }
    if let Some(history_max_size) = patch.history_max_size {
        db.meta.history_max_size = history_max_size.map(|value| value as isize);
    }
    if patch.entry_templates_group.is_some() {
        db.meta.entry_templates_group = entry_templates_group;
    }
}

fn parse_templates_group(patch: &DatabaseSettingsPatch) -> Result<Option<Uuid>, String> {
    match &patch.entry_templates_group {
        Some(Some(uuid)) => {
            Some(Uuid::parse_str(uuid).map_err(|_| "模板分组 UUID 无效".to_owned())).transpose()
        }
        Some(None) | None => Ok(None),
    }
}

fn apply_persisted_database_settings(
    current: &mut Database,
    persisted: &Database,
    patch: &DatabaseSettingsPatch,
) {
    if patch.kdf.is_some() || patch.kdf_parameters.is_some() {
        current.config.kdf_config = persisted.config.kdf_config.clone();
    }
    if patch.cipher.is_some() {
        current.config.outer_cipher_config = persisted.config.outer_cipher_config.clone();
    }
    if patch.compression.is_some() {
        current.config.compression_config = persisted.config.compression_config.clone();
    }
    if patch.history_max_items.is_some() {
        current.meta.history_max_items = persisted.meta.history_max_items;
    }
    if patch.history_max_size.is_some() {
        current.meta.history_max_size = persisted.meta.history_max_size;
    }
    if patch.recycle_bin_enabled.is_some() {
        current.meta.recyclebin_enabled = persisted.meta.recyclebin_enabled;
    }
    if patch.entry_templates_group.is_some() {
        current.meta.entry_templates_group = persisted.meta.entry_templates_group;
    }
}

impl VaultSession {
    pub fn is_open(&self) -> bool {
        self.db.is_some()
    }

    pub(crate) fn has_unsaved_changes(&self) -> bool {
        self.dirty
    }

    /// Compare only the live session lifetime after an upload has committed.
    pub(crate) fn has_lifetime(&self, lifetime: Uuid) -> bool {
        self.is_open() && self.history_lifetime == lifetime
    }

    /// Nonsecret identity for delayed copy-window admission; no vault snapshot
    /// or credential needs to cross the renderer boundary.
    #[cfg(desktop)]
    pub(crate) fn copy_window_origin(&self) -> Option<(Uuid, u64)> {
        self.is_open()
            .then_some((self.history_lifetime, self.revision))
    }

    /// Cheap per-tab summary for the tab bar: `(path, file name, dirty)`.
    pub fn tab_summary(&self) -> Option<(String, String, bool)> {
        let path = self.path.as_ref()?;
        let file_name = Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        Some((path.clone(), file_name, self.dirty))
    }

    /// Decrypt and open an existing `.kdbx`, optionally with a keyfile.
    pub fn open(
        &mut self,
        path: &Path,
        password: &str,
        keyfile: Option<&Path>,
    ) -> Result<VaultState, String> {
        let (db, mut keyfile_bytes, hash) = prepare_local_open(path, password, keyfile)?;
        let state = self.adopt_local(db, path, password, std::mem::take(&mut *keyfile_bytes))?;
        self.local_base_hash = Some(hash);
        Ok(state)
    }

    /// Create an empty vault with the given KDF / cipher / compression and
    /// persist it immediately. A keyfile may be attached as a second factor.
    pub fn create(
        &mut self,
        path: &Path,
        password: &str,
        kdf: &str,
        cipher: &str,
        compression: &str,
        keyfile: Option<&Path>,
    ) -> Result<VaultState, String> {
        let (db, mut keyfile_bytes, outcome) = prepare_local_create(
            path,
            password,
            kdf,
            cipher,
            compression,
            keyfile,
            &self.local_backup,
        )?;
        self.adopt_local(db, path, password, std::mem::take(&mut *keyfile_bytes))?;
        self.adopt_persisted(outcome);
        self.snapshot()
    }

    /// Open an existing vault stored on S3. `key` is the object key (e.g.
    /// `vaults/private.kdbx`); the display path becomes `s3://<key>`.
    #[allow(clippy::too_many_arguments)]
    pub fn open_remote(
        &mut self,
        storage: Arc<dyn RemoteStorage>,
        key: &str,
        password: &str,
        keyfile: Option<&Path>,
        mode: RemoteMode,
        local_dir: &Path,
        backup_count: usize,
        backup_template: &str,
    ) -> Result<VaultState, String> {
        let (db, mut keyfile_bytes, key, base_hash) = prepare_remote_open(
            storage.clone(),
            key,
            password,
            keyfile,
            mode,
            local_dir,
            backup_count,
            backup_template,
        )?;
        self.adopt_remote(
            db,
            storage,
            &key,
            password,
            std::mem::take(&mut *keyfile_bytes),
            mode,
            local_dir,
            backup_count,
            backup_template,
            base_hash,
        )
    }

    /// Create an empty vault and upload it to S3 immediately.
    #[allow(clippy::too_many_arguments)]
    pub fn create_remote(
        &mut self,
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
    ) -> Result<VaultState, String> {
        let (db, mut keyfile_bytes, key, base_hash) = prepare_remote_create(
            storage.clone(),
            key,
            password,
            kdf,
            cipher,
            compression,
            keyfile,
            mode,
            local_dir,
            backup_count,
            backup_template,
        )?;
        self.adopt_remote(
            db,
            storage,
            &key,
            password,
            std::mem::take(&mut *keyfile_bytes),
            mode,
            local_dir,
            backup_count,
            backup_template,
            base_hash,
        )
    }

    pub fn close(&mut self) {
        self.close_impl(true);
    }

    /// Lock the vault but keep the KeePassRPC SRP session keys in memory, so a
    /// freshly unlocked vault is reused by the Kee extension without a new
    /// side-channel password (official KeePassRPC behavior, opt-in via
    /// `rpc.keep_session_after_lock`). Master password, keyfile, and
    /// KeePassHttp bridge keys are still wiped — only the RPC keys survive,
    /// and the server answers "locked" for data requests while the vault is
    /// closed.
    pub fn close_keeping_rpc_session(&mut self) {
        self.close_impl(false);
    }

    /// Restart the SRP session-key countdown. Called on every vault unlock
    /// and whenever a new key is registered; a zero timeout disables expiry.
    pub(crate) fn reset_rpc_key_expiry(&mut self) {
        self.rpc_keys_expiry = (self.rpc_session_timeout_secs > 0 && !self.rpc_keys.is_empty())
            .then(|| {
                std::time::Instant::now()
                    + std::time::Duration::from_secs(self.rpc_session_timeout_secs)
            });
    }

    /// Wipe the SRP session keys once their configured lifetime has lapsed.
    /// A lazy check at key lookup is enough: an expired key must never be
    /// handed out, and nothing else depends on prompt removal.
    pub(crate) fn expire_rpc_keys_if_due(&mut self) {
        if let Some(expiry) = self.rpc_keys_expiry {
            if std::time::Instant::now() >= expiry && !self.rpc_keys.is_empty() {
                for (_, mut key) in self.rpc_keys.drain() {
                    wipe_secret_bytes(&mut key);
                }
                self.rpc_keys_expiry = None;
            }
        }
    }

    fn close_impl(&mut self, wipe_rpc_keys: bool) {
        self.pending_file_reload = None;
        self.reset_journal_state();
        self.path = None;
        self.local_base_hash = None;
        // Wipe secret material before dropping the buffers: setting `None`
        // alone leaves the master password and keyfile contents on the heap.
        if let Some(mut password) = self.password.take() {
            wipe_secret_string(&mut password);
        }
        if let Some(mut keyfile) = self.keyfile.take() {
            wipe_secret_bytes(&mut keyfile);
        }
        for (_, mut key) in self.bridge_keys.drain() {
            wipe_secret_bytes(&mut key);
        }
        if wipe_rpc_keys {
            for (_, mut key) in self.rpc_keys.drain() {
                wipe_secret_bytes(&mut key);
            }
            self.rpc_keys_expiry = None;
        }
        self.db = None;
        self.history_lifetime = uuid::Uuid::nil();
        self.dirty = false;
        self.modified_at.clear();
        self.remote = None;
        self.mirror_warning = None;
        self.cached_snapshot = None;
        self.pending_autotype = None;
        self.tcato_last_window.clear();
    }

    pub fn state(&mut self) -> Result<Option<VaultState>, String> {
        if !self.is_open() {
            return Ok(None);
        }
        Ok(Some(self.snapshot()?))
    }

    /// Read the open database's storage settings (KDF, cipher, compression,
    /// history cap, recycle-bin flag). `None` when no vault is open.
    pub fn database_settings(&self) -> Result<Option<DatabaseSettings>, String> {
        if !self.is_open() {
            return Ok(None);
        }
        let db = self.require_db()?;
        let kdf = match &db.config.kdf_config {
            KdfConfig::Aes { .. } => "Aes",
            KdfConfig::Argon2 { .. } => "Argon2",
            KdfConfig::Argon2id { .. } => "Argon2id",
            _ => "Unknown",
        };
        let cipher = match &db.config.outer_cipher_config {
            OuterCipherConfig::AES256 => "Aes256",
            OuterCipherConfig::Twofish => "Twofish",
            OuterCipherConfig::ChaCha20 => "ChaCha20",
            _ => "Unknown",
        };
        let compression = match &db.config.compression_config {
            CompressionConfig::None => "None",
            CompressionConfig::GZip => "Gzip",
            _ => "Unknown",
        };
        Ok(Some(DatabaseSettings {
            kdf: kdf.to_owned(),
            kdf_parameters: KdfParameters::from_config(&db.config.kdf_config)?,
            cipher: cipher.to_owned(),
            compression: compression.to_owned(),
            history_max_items: db.meta.history_max_items.map(|value| value as i64),
            history_max_size: db.meta.history_max_size.map(|value| value as i64),
            recycle_bin_enabled: db.meta.recyclebin_enabled.unwrap_or(true),
            entry_templates_group: db.meta.entry_templates_group.map(|uuid| uuid.to_string()),
        }))
    }

    /// Apply a partial update to database-level settings (history cap and
    /// recycle-bin flag). Absent fields are kept; `null` resets to default.
    pub fn update_database_settings(
        &mut self,
        patch: &DatabaseSettingsPatch,
    ) -> Result<VaultState, String> {
        if patch.is_empty() {
            return self.snapshot_without_icons();
        }
        let templates_group = parse_templates_group(patch)?;
        if !patch.changes_storage() {
            let db = self.require_db_mut()?;
            apply_database_meta_patch(db, patch, templates_group);
            self.mark_dirty();
            return self.snapshot_without_icons();
        }

        let job = self.prepare_database_settings_update(patch)?;
        let revision = job.revision;
        let (db, new_hash) = match persist_save_with_db(job) {
            Ok(result) => result,
            Err(e) => {
                if matches!(
                    super::classify_save_error(&e),
                    super::SaveErrorClass::Persistent
                ) {
                    self.note_save_failure();
                }
                return Err(e);
            }
        };
        self.complete_database_settings_update(patch, revision, db, new_hash)
    }

    pub fn save(&mut self) -> Result<VaultState, String> {
        let job = self.prepare_save(false)?;
        let revision = job.revision;
        let new_hash = match persist_save(job) {
            Ok(hash) => hash,
            Err(e) => {
                if matches!(
                    super::classify_save_error(&e),
                    super::SaveErrorClass::Persistent
                ) {
                    self.note_save_failure();
                }
                return Err(e);
            }
        };
        self.complete_save(revision, new_hash)
    }

    /// Re-encrypt and persist the vault with a new master key (password
    /// and/or keyfile). The session continues with the new key.
    pub fn change_master_key(
        &mut self,
        password: &str,
        keyfile: Option<&Path>,
    ) -> Result<VaultState, String> {
        let keyfile_bytes = Zeroizing::new(read_keyfile(keyfile)?);
        let (db, target, revision) = self.prepare_change()?;
        let (new_hash, changed_at) =
            match persist_change(db, password, keyfile_bytes.as_deref(), &target) {
                Ok(outcome) => outcome,
                Err(e) => {
                    if matches!(
                        super::classify_save_error(&e),
                        super::SaveErrorClass::Persistent
                    ) {
                        self.note_save_failure();
                    }
                    return Err(e);
                }
            };
        self.complete_change(
            password,
            keyfile_bytes.as_deref(),
            revision,
            new_hash,
            changed_at,
        )
    }

    /// Save As: persist the current database (same master key) to a new local
    /// path, then switch the session to that path. On success a remote
    /// session becomes a plain local one — later saves go to the new file,
    /// never back to S3. On failure the session is left untouched.
    pub fn save_as(&mut self, path: &Path) -> Result<VaultState, String> {
        let job = self.prepare_save_as(path)?;
        let revision = job.revision;
        let outcome = persist_save(job)?;
        self.complete_save_as(path.to_path_buf(), revision, outcome)
    }
}

impl VaultSession {
    // -- internals ----------------------------------------------------------

    /// Locked half of `open`/`create`: adopt a decrypted database prepared
    /// outside the lock. Cheap — no KDF, no file I/O.
    pub(crate) fn adopt_local(
        &mut self,
        db: Database,
        path: &Path,
        password: &str,
        keyfile: Option<Vec<u8>>,
    ) -> Result<VaultState, String> {
        self.replace(db, path, password, keyfile);
        self.snapshot()
    }

    /// Locked half of `open_remote`/`create_remote`: adopt a decrypted
    /// database prepared outside the lock. Cheap — no KDF, no network I/O.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn adopt_remote(
        &mut self,
        db: Database,
        storage: Arc<dyn RemoteStorage>,
        key: &str,
        password: &str,
        keyfile: Option<Vec<u8>>,
        mode: RemoteMode,
        local_dir: &Path,
        backup_count: usize,
        backup_template: &str,
        base_hash: impl Into<PersistOutcome>,
    ) -> Result<VaultState, String> {
        self.pending_file_reload = None;
        let outcome = base_hash.into();
        self.mirror_warning = outcome.mirror_warning;
        self.remote = Some(RemoteTarget {
            storage,
            key: key.to_owned(),
            mode,
            local_dir: local_dir.to_path_buf(),
            backup_count,
            backup_template: backup_template.to_owned(),
            base_hash: outcome.hash,
        });
        self.local_base_hash = None;
        self.path = Some(format!("{REMOTE_URI_PREFIX}{key}"));
        wipe_replaced_password(&mut self.password, password);
        wipe_replaced_keyfile(&mut self.keyfile, keyfile);
        self.reset_journal_state();
        self.db = Some(db);
        self.history_lifetime = uuid::Uuid::new_v4();
        self.dirty = false;
        self.modified_at = now_iso();
        // New database identity: IO failures against the previous target must
        // not leak into the read-only degradation counter.
        self.save_failures = 0;
        self.cached_snapshot = None;
        self.snapshot()
    }

    /// Replace the session with a freshly opened/created local database. Any
    /// remote target from a previous session is dropped: saving a local vault
    /// must never upload to a stale S3 target.
    /// Drop any pending journal baseline/failure across a database adoption
    /// or close: the next mutation starts from the adopted database.
    fn reset_journal_state(&mut self) {
        self.journal_before = None;
        self.journal_failed = false;
    }

    fn replace(&mut self, db: Database, path: &Path, password: &str, keyfile: Option<Vec<u8>>) {
        self.pending_file_reload = None;
        self.reset_journal_state();
        self.local_base_hash = None;
        self.path = Some(path.to_string_lossy().into_owned());
        wipe_replaced_password(&mut self.password, password);
        wipe_replaced_keyfile(&mut self.keyfile, keyfile);
        self.db = Some(db);
        self.history_lifetime = uuid::Uuid::new_v4();
        self.dirty = false;
        self.modified_at = now_iso();
        self.remote = None;
        self.mirror_warning = None;
        // Same as adopt_remote: opening a different database resets the
        // consecutive-save-failure counter for the previous target.
        self.save_failures = 0;
        self.cached_snapshot = None;
    }

    pub(crate) fn mark_dirty(&mut self) {
        self.pending_file_reload = None;
        self.journal_mutation();
        self.dirty = true;
        self.revision += 1;
        self.modified_at = now_iso();
    }

    /// Append one journal batch for the mutation that is about to be marked
    /// dirty: `before` is the pre-mutation database (the publisher's replaced
    /// database, or the live database for in-place edits, which requires one
    /// clone). An over-limit or invalid journal refuses the mutation before any
    /// session state changes; an empty difference writes nothing.
    pub(crate) fn journal_changes(&mut self, before: &Database) -> Result<(), String> {
        let mut candidate = self.require_db()?.clone();
        super::database_journal::append_changes(before, &mut candidate)?;
        self.db = Some(candidate);
        self.cached_snapshot = None;
        Ok(())
    }

    /// Best-effort journal append for the mutation being marked dirty. The
    /// publisher's replaced database is the "before" state; in-place edits
    /// clone the live database first, because they mutated it in place. An
    /// over-limit or corrupt journal never blocks the edit: journaling pauses
    /// and the next save refuses until the journal is valid again.
    fn journal_mutation(&mut self) {
        let Some(before) = self.journal_before.take() else {
            return;
        };
        match self.journal_changes(&before) {
            Ok(()) => {}
            Err(_) => self.journal_failed = true,
        }
    }

    /// Advance the revision for a session-visible change (group expansion or
    /// save-target replacement) without adding unsaved database changes.
    pub(crate) fn bump_revision(&mut self) {
        self.pending_file_reload = None;
        self.revision += 1;
        self.cached_snapshot = None;
    }

    /// Whether the write path is disabled after repeated save failures.
    pub fn is_read_only(&self) -> bool {
        self.save_failures >= SAVE_FAILURE_READ_ONLY_LIMIT
    }

    pub(super) fn ensure_writable(&self) -> Result<(), String> {
        if self.is_read_only() {
            return Err(
                "数据库已进入只读模式：连续保存失败，请使用「另存为」到可写位置后继续".to_owned(),
            );
        }
        Ok(())
    }

    pub(crate) fn note_save_failure(&mut self) {
        self.save_failures = self.save_failures.saturating_add(1);
        self.bump_status_revision();
    }

    pub(crate) fn adopt_persisted(&mut self, outcome: PersistOutcome) {
        self.note_save_success();
        if let Some(remote) = self.remote.as_mut() {
            remote.base_hash = outcome.hash;
        } else {
            self.local_base_hash = Some(outcome.hash);
        }
        self.mirror_warning = outcome.mirror_warning;
        self.bump_status_revision();
    }

    fn bump_status_revision(&mut self) {
        self.status_revision += 1;
        self.cached_snapshot = None;
    }

    pub(super) fn mutation_status(&self) -> MutationStatus {
        MutationStatus {
            status_revision: self.status_revision,
            dirty: self.dirty,
            read_only: self.is_read_only(),
            mirror_warning: self.mirror_warning.clone(),
            modified_at: self.modified_at.clone(),
        }
    }

    pub(crate) fn note_save_success(&mut self) {
        self.save_failures = 0;
    }

    pub(crate) fn require_db(&self) -> Result<&Database, String> {
        self.db.as_ref().ok_or_else(|| "数据库未打开".to_owned())
    }

    pub(crate) fn require_db_mut(&mut self) -> Result<&mut Database, String> {
        if self.journal_before.is_none() {
            self.journal_before = self.db.as_ref().map(|db| std::sync::Arc::new(db.clone()));
        }
        self.db.as_mut().ok_or_else(|| "数据库未打开".to_owned())
    }

    /// Database access for session bookkeeping that must not reach the change
    /// journal (lock-free completions re-applying already-persisted state).
    fn db_mut_unjournaled(&mut self) -> Result<&mut Database, String> {
        self.db.as_mut().ok_or_else(|| "数据库未打开".to_owned())
    }

    fn require_path(&self) -> Result<&str, String> {
        self.path
            .as_deref()
            .ok_or_else(|| "数据库未打开".to_owned())
    }

    fn require_password(&self) -> Result<&str, String> {
        self.password
            .as_deref()
            .ok_or_else(|| "数据库未打开".to_owned())
    }

    pub(crate) fn snapshot(&mut self) -> Result<VaultState, String> {
        self.build_snapshot(true)
    }

    /// Mutation result: rebuild the tree but omit the custom-icon image
    /// payload (`custom_icons: None`), so favorites/expansion/CRUD no longer
    /// re-transmit every favicon over IPC. The renderer caches icons from the
    /// last authoritative snapshot and merges them back locally.
    pub(crate) fn snapshot_without_icons(&mut self) -> Result<VaultState, String> {
        self.build_snapshot(false)
    }

    fn build_snapshot(&mut self, include_icons: bool) -> Result<VaultState, String> {
        // Rebuild the tree only when the database changed; repeated full
        // reads (e.g. get_vault_state polling) reuse the cached snapshot.
        // Light mutation snapshots bypass the cache because the revision just
        // changed, and they must never serve as the full-state cache.
        if include_icons {
            if let Some((revision, cached)) = &self.cached_snapshot {
                if *revision == self.revision {
                    return Ok(cached.clone());
                }
            }
        }
        let db = self.require_db()?;
        let path = self.require_path()?;
        let state = VaultState {
            path: path.to_owned(),
            file_name: Path::new(path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(path)
                .to_owned(),
            root: build_group_tree(db),
            dirty: self.dirty,
            read_only: self.is_read_only(),
            mirror_warning: self.mirror_warning.clone(),
            modified_at: self.modified_at.clone(),
            revision: self.revision,
            status_revision: self.status_revision,
            custom_icons: include_icons.then(|| {
                db.iter_all_custom_icons()
                    .map(|icon| (icon.id().uuid().to_string(), icon_to_data_url(&icon.data)))
                    .collect()
            }),
            meta_custom_data: custom_data_entries(&db.meta.custom_data)
                .into_iter()
                .filter(|entry| !entry.key.starts_with(super::database_journal::PREFIX))
                .collect(),
            database_name: db.meta.database_name.clone(),
            database_description: db.meta.database_description.clone(),
            entry_templates_group: db.meta.entry_templates_group.map(|uuid| uuid.to_string()),
        };
        if include_icons {
            self.cached_snapshot = Some((self.revision, state.clone()));
        }
        Ok(state)
    }

    /// Capture everything `persist_save` needs. Cheap (no KDF, no I/O): a
    /// database clone plus the target info, so the slow work can run outside
    /// the session lock.
    pub(crate) fn prepare_save(&self, force: bool) -> Result<SaveJob, String> {
        self.ensure_writable()?;
        let (db, target, revision) = self.prepare_change()?;
        Ok(SaveJob {
            db,
            password: Zeroizing::new(self.require_password()?.to_owned()),
            keyfile: Zeroizing::new(self.keyfile.clone()),
            target,
            revision,
            force,
        })
    }

    /// Locked half of `save_as`: capture the database clone, master key and
    /// explicit new local path. Cheap — no KDF, no disk I/O, so the heavy
    /// re-encrypt + write can run outside the lock.
    pub(crate) fn prepare_save_as(&self, path: &Path) -> Result<SaveJob, String> {
        self.ensure_journal_intact()?;
        let db = self.require_db()?.clone();
        Ok(SaveJob {
            db,
            password: Zeroizing::new(self.require_password()?.to_owned()),
            keyfile: Zeroizing::new(self.keyfile.clone()),
            target: self.local_save_target(path),
            revision: self.revision,
            force: false,
        })
    }

    /// Capture the remote target and cloned key material for a lock-free
    /// download-and-replace operation.
    /// Nonsecret binding for a captured read; includes the actual sync base.
    pub(crate) fn source_read_origin(&self) -> Result<(uuid::Uuid, u64, [u8; 32]), String> {
        self.require_db()?;
        let hash = match &self.remote {
            Some(remote) => remote.base_hash,
            None => self.local_base_hash.ok_or(super::open_file::CANCELLED)?,
        };
        Ok((self.history_lifetime, self.revision, hash))
    }
    /// Capture no password, keyfile or decrypted database before a prompt.
    pub(crate) fn prepare_remote_read(&self) -> Result<super::persist::RemoteRead, String> {
        let remote = self.remote.as_ref().ok_or("当前会话不是远程数据库")?;
        Ok(super::persist::RemoteRead {
            storage: remote.storage.clone(),
            key: remote.key.clone(),
        })
    }

    /// Refuse a read-only merge before transport, without cloning credentials.
    pub(crate) fn prepare_remote_merge_read(&self) -> Result<super::persist::RemoteRead, String> {
        self.ensure_writable()?;
        self.prepare_remote_read()
    }

    pub(crate) fn prepare_remote_refresh(&self) -> Result<RemoteRefreshJob, String> {
        let remote = self
            .remote
            .as_ref()
            .ok_or_else(|| "当前会话不是远程数据库".to_owned())?;
        Ok(RemoteRefreshJob {
            #[cfg(test)]
            storage: remote.storage.clone(),
            key: remote.key.clone(),
            password: Zeroizing::new(self.require_password()?.to_owned()),
            keyfile: Zeroizing::new(self.keyfile.clone()),
            mode: remote.mode,
            local_dir: remote.local_dir.clone(),
            backup_count: remote.backup_count,
            backup_template: remote.backup_template.clone(),
            revision: self.revision,
        })
    }

    /// Build the rewritten database and save job under the lock. Applying the
    /// settings to a clone keeps validation failures atomic; KDF, serialization
    /// and storage I/O run later without the session lock.
    pub(crate) fn prepare_database_settings_update(
        &self,
        patch: &DatabaseSettingsPatch,
    ) -> Result<SaveJob, String> {
        let templates_group = parse_templates_group(patch)?;
        let (mut db, target, revision) = self.prepare_change()?;
        apply_database_meta_patch(&mut db, patch, templates_group);
        if let Some(parameters) = &patch.kdf_parameters {
            if patch
                .kdf
                .as_deref()
                .is_some_and(|algorithm| algorithm != parameters.algorithm())
            {
                return Err("KDF algorithm and parameters do not match".into());
            }
            db.config.kdf_config = parameters.to_config()?;
        } else if let Some(kdf) = &patch.kdf {
            apply_kdf(&mut db, kdf)?;
        }
        if let Some(cipher) = &patch.cipher {
            apply_cipher(&mut db, cipher.as_str())?;
        }
        if let Some(compression) = &patch.compression {
            apply_compression(&mut db, compression)?;
        }
        Ok(SaveJob {
            db,
            password: Zeroizing::new(self.require_password()?.to_owned()),
            keyfile: Zeroizing::new(self.keyfile.clone()),
            target,
            revision,
            force: false,
        })
    }

    /// Adopt a persisted storage-settings rewrite. If edits landed while the
    /// save ran, copy only the requested settings onto the live database and
    /// keep it dirty; the persisted snapshot remains the latest save base.
    pub(crate) fn complete_database_settings_update(
        &mut self,
        patch: &DatabaseSettingsPatch,
        revision: u64,
        persisted_db: Database,
        new_hash: impl Into<PersistOutcome>,
    ) -> Result<VaultState, String> {
        self.adopt_persisted(new_hash.into());
        if self.revision == revision {
            self.db = Some(persisted_db);
            self.mark_dirty();
            self.dirty = false;
        } else {
            let current = self.db_mut_unjournaled()?;
            apply_persisted_database_settings(current, &persisted_db, patch);
            self.mark_dirty();
        }
        self.modified_at = now_iso();
        self.cached_snapshot = None;
        self.snapshot()
    }

    /// Adopt a downloaded database only if the originating session did not
    /// change while I/O ran. Refresh intentionally discards the dirty state
    /// captured at prepare time, but never edits that arrived afterwards.
    pub(crate) fn complete_remote_refresh(
        &mut self,
        revision: u64,
        result: RemoteRefreshResult,
    ) -> Result<VaultState, String> {
        if self.revision != revision {
            return Err("远程刷新期间数据库已发生修改，请重试".to_owned());
        }
        // A successful refresh re-syncs with the remote, so reset the
        // consecutive-save-failure counter like the other success paths.
        self.note_save_success();
        self.mirror_warning = None;
        self.reset_journal_state();
        self.db = Some(result.db);
        self.dirty = false;
        self.revision += 1;
        self.modified_at = now_iso();
        self.cached_snapshot = None;
        if let Some(remote) = self.remote.as_mut() {
            remote.base_hash = result.base_hash;
        }
        self.snapshot()
    }

    /// Capture the local clone, remote target and key material for lock-free
    /// remote merge + upload.
    pub(crate) fn prepare_remote_merge(&self) -> Result<RemoteMergeJob, String> {
        self.ensure_writable()?;
        let remote = self
            .remote
            .as_ref()
            .ok_or_else(|| "当前会话不是远程数据库".to_owned())?;
        Ok(RemoteMergeJob {
            local_db: self.require_db()?.clone(),
            storage: remote.storage.clone(),
            key: remote.key.clone(),
            password: Zeroizing::new(self.require_password()?.to_owned()),
            keyfile: Zeroizing::new(self.keyfile.clone()),
            mode: remote.mode,
            local_dir: remote.local_dir.clone(),
            backup_count: remote.backup_count,
            backup_template: remote.backup_template.clone(),
            revision: self.revision,
        })
    }

    /// Adopt a persisted merge only if no newer local edit landed during the
    /// remote operation. The uploaded bytes remain a valid remote merge, but
    /// a stale completion must never replace newer in-memory work.
    pub(crate) fn complete_remote_merge(
        &mut self,
        revision: u64,
        result: RemoteMergeResult,
    ) -> Result<VaultState, String> {
        self.adopt_persisted(PersistOutcome {
            hash: result.base_hash,
            mirror_warning: result.mirror_warning,
        });
        if self.revision != revision {
            return Err(
                "远程合并期间数据库已发生修改；远程已保存合并结果，请重新同步本地更改".to_owned(),
            );
        }
        self.reset_journal_state();
        self.db = Some(result.db);
        self.dirty = false;
        self.revision += 1;
        self.modified_at = now_iso();
        self.cached_snapshot = None;

        self.snapshot()
    }

    /// Locked completion of `save_as`: switch the session target to the new
    /// local path (dropping any remote target) and mark clean unless edits
    /// landed while the save ran. Only called after the persist succeeded.
    pub(crate) fn complete_save_as(
        &mut self,
        path: PathBuf,
        revision: u64,
        outcome: PersistOutcome,
    ) -> Result<VaultState, String> {
        self.note_save_success();
        self.path = Some(path.to_string_lossy().into_owned());
        self.remote = None;
        self.mirror_warning = outcome.mirror_warning;
        self.local_base_hash = Some(outcome.hash);
        if self.revision == revision {
            self.dirty = false;
            self.modified_at = now_iso();
        }
        // The saved target and recovery flags changed even when edits arrived
        // meanwhile. Publish a new revision without marking those edits clean.
        self.bump_revision();
        self.snapshot()
    }

    /// Cheap snapshot of the database and save target, used when the caller
    /// supplies a fresh master key (`change_master_key`). Returns the current
    /// edit revision so the completion step can detect concurrent edits.
    pub(crate) fn prepare_change(&self) -> Result<(Database, SaveTarget, u64), String> {
        self.ensure_writable()?;
        self.ensure_journal_intact()?;
        let db = self.require_db()?.clone();
        let target = match &self.remote {
            Some(remote) => SaveTarget::Remote {
                storage: remote.storage.clone(),
                key: remote.key.clone(),
                mode: remote.mode,
                local_dir: remote.local_dir.clone(),
                backup_count: remote.backup_count,
                backup_template: remote.backup_template.clone(),
                base_hash: remote.base_hash,
            },
            None => self.local_save_target(Path::new(self.require_path()?)),
        };
        Ok((db, target, self.revision))
    }

    fn local_save_target(&self, path: &Path) -> SaveTarget {
        SaveTarget::local(path, &self.local_backup)
    }

    /// Cheap capture for uploading this vault onto a remote target the caller
    /// already resolved (profile, object key, save mode). No transport I/O and
    /// no KDF under the lock. The upload skips the remote conflict check: the
    /// command decided beforehand whether the object may be replaced, so a
    /// stale base hash must not mask an intentional first upload.
    pub(crate) fn prepare_upload_to_remote(
        &self,
        target: &RemoteTarget,
    ) -> Result<SaveJob, String> {
        self.ensure_writable()?;
        self.ensure_journal_intact()?;
        Ok(SaveJob {
            db: self.require_db()?.clone(),
            password: Zeroizing::new(self.require_password()?.to_owned()),
            keyfile: Zeroizing::new(self.keyfile.clone()),
            target: SaveTarget::Remote {
                storage: target.storage.clone(),
                key: target.key.clone(),
                mode: target.mode,
                local_dir: target.local_dir.clone(),
                backup_count: target.backup_count,
                backup_template: target.backup_template.clone(),
                base_hash: target.base_hash,
            },
            revision: self.revision,
            force: true,
        })
    }

    /// Locked completion of `upload_to_remote`: adopt the remote target that
    /// just received this database, mirroring `complete_save_as`. Edits that
    /// landed while the upload ran keep the session dirty and are not claimed
    /// as persisted.
    pub(crate) fn complete_upload_to_remote(
        &mut self,
        target: RemoteTarget,
        revision: u64,
        outcome: PersistOutcome,
    ) -> Result<VaultState, String> {
        self.note_save_success();
        self.path = Some(format!("{REMOTE_URI_PREFIX}{}", target.key));
        self.remote = Some(RemoteTarget {
            base_hash: outcome.hash,
            ..target
        });
        self.local_base_hash = None;
        self.mirror_warning = outcome.mirror_warning;
        self.reset_journal_state();
        if self.revision == revision {
            self.dirty = false;
            self.modified_at = now_iso();
        }
        // The save target changed even when edits arrived meanwhile.
        self.bump_revision();
        self.snapshot()
    }

    /// Locked completion of `save`: mark the session clean (unless edits
    /// landed while the save ran) and re-snapshot.
    pub(crate) fn complete_save(
        &mut self,
        revision: u64,
        new_hash: impl Into<PersistOutcome>,
    ) -> Result<VaultState, String> {
        self.adopt_persisted(new_hash.into());
        if self.revision == revision {
            self.dirty = false;
            self.modified_at = now_iso();
            self.cached_snapshot = None;
        }
        self.snapshot()
    }

    /// Locked completion of `change_master_key`: adopt the new credentials
    /// and re-snapshot. Only called after the persist succeeded.
    pub(crate) fn complete_change(
        &mut self,
        password: &str,
        keyfile: Option<&[u8]>,
        revision: u64,
        new_hash: impl Into<PersistOutcome>,
        changed_at: chrono::NaiveDateTime,
    ) -> Result<VaultState, String> {
        // Update only the committed master-key metadata; edits made while the
        // worker saved must remain in the current database and stay dirty.
        let meta = &mut self.db_mut_unjournaled()?.meta;
        meta.master_key_changed = Some(changed_at);
        if meta.master_key_change_force_once == Some(true) {
            meta.master_key_change_force_once = Some(false);
        }
        self.cached_snapshot = None;
        self.adopt_persisted(new_hash.into());
        // Swapping to the new master password must wipe the old one from
        // memory instead of letting it drop unzeroed.
        if let Some(mut old) = self.password.take() {
            wipe_secret_string(&mut old);
        }
        self.password = Some(password.to_owned());
        wipe_replaced_keyfile(&mut self.keyfile, keyfile.map(Vec::from));
        if self.revision == revision {
            self.dirty = false;
            self.modified_at = now_iso();
            self.cached_snapshot = None;
        }
        self.snapshot()
    }
}

/// Replace the session's master password, wiping the previous value from
/// memory instead of letting it drop unzeroed (adopt_remote/replace swap in a
/// different database, so the old password is never reused).
fn wipe_replaced_password(slot: &mut Option<String>, password: &str) {
    if let Some(mut old) = slot.take() {
        wipe_secret_string(&mut old);
    }
    *slot = Some(password.to_owned());
}

/// Wipe a stored keyfile before replacing it with another keyfile or None.
fn wipe_replaced_keyfile(slot: &mut Option<Vec<u8>>, keyfile: Option<Vec<u8>>) {
    if let Some(mut old) = slot.take() {
        wipe_secret_bytes(&mut old);
    }
    *slot = keyfile;
}
