//! Source-bound icon file jobs; image bytes never cross renderer IPC.
use super::custom_icons::{capture_icon_origin, reserve_icon_worker, IconOrigin};
use crate::vault::{self, CustomIconImportResult, VaultSession, VaultSessions};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::Manager;
use zeroize::Zeroizing;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

const MAX_PATH_BYTES: usize = 32_768;
const MAX_BATCH_INPUT: usize = 32 * 1024 * 1024;
const MAX_BATCH_OUTPUT: usize = 64 * 1024 * 1024;
const MAX_ARCHIVE_OVERHEAD: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CustomIconFile {
    path: String,
    /// SAF display name only; a URI/path never becomes the stored icon name.
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum CustomIconExportDestination {
    File {
        path: String,
    },
    Folder {
        path: String,
        #[serde(rename = "fallbackName")]
        fallback_name: String,
    },
    Archive {
        path: String,
        #[serde(rename = "fallbackName")]
        fallback_name: String,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CustomIconExportResult {
    exported: usize,
    failed: usize,
}

fn checked_path(value: &str) -> Result<PathBuf, String> {
    if value.is_empty() || value.len() > MAX_PATH_BYTES || value.contains('\0') {
        return Err("图标文件路径无效".into());
    }
    let path = PathBuf::from(value);
    if !vault::file_io::is_document_uri(&path) && !path.is_absolute() {
        return Err("图标文件路径必须是绝对路径".into());
    }
    #[cfg(not(mobile))]
    if vault::file_io::is_document_uri(&path) {
        return Err("此平台不支持文档 URI".into());
    }
    Ok(path)
}

fn input_name(file: &CustomIconFile, path: &Path) -> Result<Option<String>, String> {
    let label = if vault::file_io::is_document_uri(path) {
        file.name.as_deref()
    } else {
        path.file_name().and_then(|name| name.to_str())
    };
    if label.is_some_and(|name| name.len() > 4096 || name.contains(['\0', '/', '\\'])) {
        return Err("图标文件名无效".into());
    }
    Ok(label
        .and_then(|label| Path::new(label).file_stem())
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map(str::to_owned))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn import_custom_icons(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    files: Vec<CustomIconFile>,
    expected_revision: u64,
    token: String,
) -> Result<CustomIconImportResult, String> {
    if files.len() > 64 {
        return Err("一次最多导入 64 个图标".into());
    }
    let files = files
        .into_iter()
        .map(|file| {
            let path = checked_path(&file.path)?;
            let name = input_name(&file, &path)?;
            Ok((path, name))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let mut prepared = Vec::with_capacity(files.len());
        let mut total = 0usize;
        for (path, name) in files {
            origin.with_target(&app, |_, _| Ok(()))?;
            if !vault::file_io::is_document_uri(&path)
                && !std::fs::metadata(&path).is_ok_and(|meta| meta.is_file())
            {
                return Err("图标来源不是可读取的常规文件；未导入任何内容".into());
            }
            let bytes = Zeroizing::new(
                vault::file_io::read_with_limit(
                    &path,
                    "图标图片",
                    vault::custom_icons::MAX_ICON_INPUT_BYTES as u64,
                )
                .map_err(|_| "无法读取图标图片或文件过大；未导入任何内容".to_owned())?,
            );
            total = total.checked_add(bytes.len()).ok_or("图标文件总量超限")?;
            if total > MAX_BATCH_INPUT {
                return Err("本次图标文件总量超过 32 MiB；未导入任何内容".into());
            }
            origin.with_target(&app, |_, _| Ok(()))?;
            prepared.push(vault::custom_icons::prepare_custom_icon(
                &bytes,
                name.as_deref(),
            )?);
        }
        origin.with_target(&app, |target, lifetime| {
            target.import_custom_icons(prepared, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "图标导入任务异常；请刷新图标列表".to_owned())?
}

fn folder_path(path: &Path) -> Result<PathBuf, String> {
    if vault::file_io::is_document_uri(path) {
        return Err("文档 URI 不支持批量目录导出".into());
    }
    let metadata = std::fs::symlink_metadata(path).map_err(|_| "无法读取图标导出目录")?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("图标导出目录无效".into());
    }
    path.canonicalize()
        .map_err(|_| "无法解析图标导出目录".into())
}

/// KeePass FilterFileName substitutions, with a bounded filesystem-safe suffix.
fn file_stem(name: &str, fallback: &str) -> String {
    let mut stem = String::new();
    for ch in name.chars() {
        let ch = match ch {
            '\0'..='\u{1f}' | '"' | '*' | ':' | '?' => continue,
            '/' | '\\' | '|' => '-',
            '<' => '(',
            '>' => ')',
            ch => ch,
        };
        if stem.len() + ch.len_utf8() > 160 {
            break;
        }
        stem.push(ch);
    }
    let length = stem.trim_end_matches([' ', '.']).len();
    stem.truncate(length);
    if stem.is_empty() {
        return if fallback == "Export" {
            "Export".into()
        } else {
            file_stem(fallback, "Export")
        };
    }
    // Device basenames remain reserved on Windows even with a .png suffix.
    let device = stem.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            device.strip_prefix(prefix).is_some_and(|tail| {
                matches!(
                    tail,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
    if reserved {
        stem.insert(0, '_');
    }
    stem
}

fn archive_file_name(stem: &str, used: &mut HashSet<String>) -> Result<String, String> {
    for suffix in 0..4096 {
        let filename = if suffix == 0 {
            format!("{stem}.png")
        } else {
            format!("{stem} ({suffix}).png")
        };
        // Stored names are case-sensitive, but common extractors on Windows
        // and default macOS volumes are not. Keep the archive portable.
        if used.insert(filename.to_lowercase()) {
            return Ok(filename);
        }
    }
    Err("图标文件名冲突过多".into())
}

fn encode_archive(
    entries: &[(Option<String>, Vec<u8>)],
    fallback_name: &str,
) -> Result<Vec<u8>, String> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o600);
    let mut used = HashSet::with_capacity(entries.len());
    for (name, bytes) in entries {
        let stem = file_stem(name.as_deref().unwrap_or(""), fallback_name);
        let filename = archive_file_name(&stem, &mut used)?;
        writer
            .start_file(filename, options)
            .map_err(|_| "无法创建 ZIP 图标包".to_owned())?;
        writer
            .write_all(bytes)
            .map_err(|_| "无法创建 ZIP 图标包".to_owned())?;
    }
    let bytes = writer
        .finish()
        .map_err(|_| "无法完成 ZIP 图标包".to_owned())?
        .into_inner();
    if bytes.len() > MAX_BATCH_OUTPUT.saturating_add(MAX_ARCHIVE_OVERHEAD) {
        return Err("本次 ZIP 图标包超过 65 MiB；未写入任何文件".into());
    }
    Ok(bytes)
}

/// A synced private sibling is published without replacing an existing name.
fn write_new_png(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let temporary = path.with_file_name(format!(".secpivot-icon-{}.tmp", uuid::Uuid::new_v4()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| publish_new_png(&temporary, path));
    let _ = std::fs::remove_file(&temporary);
    if result.is_ok() {
        if let Some(parent) = path.parent() {
            if let Ok(directory) = std::fs::File::open(parent) {
                let _ = directory.sync_all();
            }
        }
    }
    result
}

#[cfg(windows)]
fn publish_new_png(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let temporary: Vec<_> = temporary.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<_> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // Flags=0 deliberately refuses an existing destination, including a raced name.
    if unsafe {
        windows_sys::Win32::Storage::FileSystem::MoveFileExW(
            temporary.as_ptr(),
            destination.as_ptr(),
            0,
        )
    } == 0
    {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn publish_new_png(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    // Same-directory link creation is atomic and cannot overwrite a raced name.
    std::fs::hard_link(temporary, destination)
}

fn write_export(
    app: &tauri::AppHandle,
    origin: &IconOrigin,
    destination: &CustomIconExportDestination,
    prepared_folder: Option<&Path>,
    name: Option<&str>,
    bytes: &[u8],
) -> Result<(), String> {
    let vaults = app.state::<VaultSessions>();
    let session = app.state::<Mutex<VaultSession>>();
    let mut active = session.lock().map_err(|_| "图标来源无效")?;
    vaults.with_export_session(&mut active, &origin.session_id, |target, reserved| {
        origin.ensure_target(target, vaults.inner())?;
        let single = match destination {
            CustomIconExportDestination::File { path } => Some((path.as_str(), "PNG 图标")),
            CustomIconExportDestination::Archive { path, .. } => {
                Some((path.as_str(), "ZIP 图标包"))
            }
            CustomIconExportDestination::Folder { .. } => None,
        };
        if let Some((path, what)) = single {
            let chosen = checked_path(path)?;
            #[cfg(mobile)]
            if vault::file_io::is_document_uri(&chosen) {
                vault::export_destination::refuse_document_sources(&chosen, reserved)?;
                origin.ensure_target(target, vaults.inner())?;
                return vault::file_io::write_named(&chosen, bytes, what);
            }
            let resolved = vault::export_destination::resolve_destination(&chosen)?;
            vault::export_destination::refuse_open_sources(&resolved, reserved)?;
            origin.ensure_target(target, vaults.inner())?;
            if vault::export_destination::resolve_destination(&chosen)? != resolved {
                return Err("图标导出目标已改变".into());
            }
            vault::export_destination::refuse_open_sources(&resolved, reserved)?;
            return vault::file_io::write_named(&resolved, bytes, what);
        }
        let CustomIconExportDestination::Folder {
            path,
            fallback_name,
        } = destination
        else {
            return Err("图标导出目标无效".into());
        };
        let folder = folder_path(&checked_path(path)?)?;
        if Some(folder.as_path()) != prepared_folder {
            return Err("图标导出目录已改变".into());
        }
        let stem = file_stem(name.unwrap_or(""), fallback_name);
        for suffix in 0..4096 {
            let filename = if suffix == 0 {
                format!("{stem}.png")
            } else {
                format!("{stem} ({suffix}).png")
            };
            let path = folder.join(filename);
            // An existing file, directory or symlink consumes a name.
            match std::fs::symlink_metadata(&path) {
                Ok(_) => continue,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err("无法检查图标导出目标".into()),
            }
            vault::export_destination::refuse_open_sources(&path, reserved)?;
            origin.ensure_target(target, vaults.inner())?;
            match write_new_png(&path, bytes) {
                Ok(()) => return Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(_) => return Err("无法写入 PNG 图标".into()),
            }
        }
        Err("图标文件名冲突过多".into())
    })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn export_custom_icons(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    destination: CustomIconExportDestination,
    expected_revision: u64,
    token: String,
) -> Result<CustomIconExportResult, String> {
    if uuids.is_empty() || uuids.len() > 512 || uuids.iter().any(|uuid| uuid.len() > 36) {
        return Err("图标导出选择无效".into());
    }
    let prepared_folder = match &destination {
        CustomIconExportDestination::File { path } => {
            checked_path(path)?;
            if uuids.len() != 1 {
                return Err("多个图标需选择导出目录".into());
            }
            None
        }
        CustomIconExportDestination::Folder {
            path,
            fallback_name,
        } => {
            if fallback_name.len() > 4096 || fallback_name.contains('\0') {
                return Err("图标导出名称无效".into());
            }
            Some(folder_path(&checked_path(path)?)?)
        }
        CustomIconExportDestination::Archive {
            path,
            fallback_name,
        } => {
            checked_path(path)?;
            if fallback_name.len() > 4096 || fallback_name.contains('\0') {
                return Err("图标导出名称无效".into());
            }
            None
        }
    };
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        false,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let sources = origin.with_target(&app, |target, lifetime| {
            target.custom_icon_export_inputs(&uuids, expected_revision, lifetime)
        })?;
        let mut prepared = Vec::with_capacity(sources.len());
        let mut total = 0usize;
        // Finish decoding every selected image before the first external write.
        for source in sources {
            origin.with_target(&app, |_, _| Ok(()))?;
            let bytes = vault::custom_icons::encode_custom_icon_png(&source.bytes)?;
            total = total.checked_add(bytes.len()).ok_or("图标导出总量超限")?;
            if total > MAX_BATCH_OUTPUT {
                return Err("本次 PNG 图标总量超过 64 MiB；未写入任何文件".into());
            }
            prepared.push((source.name, bytes));
        }
        if let CustomIconExportDestination::Archive { fallback_name, .. } = &destination {
            let exported = prepared.len();
            let archive = encode_archive(&prepared, fallback_name)?;
            write_export(&app, &origin, &destination, None, None, &archive)?;
            return Ok(CustomIconExportResult {
                exported,
                failed: 0,
            });
        }
        let mut result = CustomIconExportResult {
            exported: 0,
            failed: 0,
        };
        for (name, bytes) in prepared {
            match write_export(
                &app,
                &origin,
                &destination,
                prepared_folder.as_deref(),
                name.as_deref(),
                &bytes,
            ) {
                Ok(()) => result.exported += 1,
                Err(_) => result.failed += 1,
            }
        }
        Ok(result)
    })
    .await
    .map_err(|_| "图标导出任务异常；请检查已选择的导出目标".to_owned())?
}
