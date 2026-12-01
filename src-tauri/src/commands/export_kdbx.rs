//! Encrypted exports never alter an open session's credentials or save state.
use super::{
    credentials::VaultPassword,
    entries::ExportResult,
    vault_open::{OpenGuard, OperationGuard},
    with_resolved_vault_session, with_vault_session,
};
use crate::{
    config::ConfigStore,
    vault::{self, VaultSession, VaultSessions, XmlExportScope},
};
use serde::Deserialize;
use std::{path::PathBuf, sync::Mutex};
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;
use zeroize::Zeroizing;

/// Password is guarded during deserialization, including an unpolled future.
/// No Debug, Serialize, Clone or application-config representation is provided.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExportKey {
    password: VaultPassword,
    keyfile: Option<String>,
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn export_kdbx(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    path: String,
    scope: XmlExportScope,
    key: Option<ExportKey>,
) -> Result<ExportResult, String> {
    let cancelled = || "EXPORT_CANCELLED".to_owned();
    let policies = config.encrypted_export_preferences()?;
    if policies.1 != key.is_some() {
        return Err(cancelled());
    }
    let active_guard =
        OpenGuard::capture(vaults.inner(), session.inner()).map_err(|_| cancelled())?;
    let active_origin = active_guard.origin();
    let guard = OperationGuard::new();
    let (id, source) = with_resolved_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.source_read_origin(),
    )?;
    if vaults.active_id().as_deref() != Some(id.as_str()) {
        return Err(cancelled());
    }
    let origin = guard.bind(id.clone(), source);
    origin.ensure_current(&app).map_err(|_| cancelled())?;
    let destination = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || {
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        let config = app.state::<ConfigStore>();
        let current_policies = || {
            let latest = config.encrypted_export_preferences()?;
            if latest.0 != policies.0 || latest.1 != policies.1 {
                return Err(cancelled());
            }
            Ok(latest)
        };
        let written_path = {
            let mut active = session.lock().map_err(|_| cancelled())?;
            vaults.with_export_session(&mut active, &id, |target, reserved| {
                origin.ensure_target(target).map_err(|_| cancelled())?;
                active_origin
                    .ensure_current(vaults.inner())
                    .map_err(|_| cancelled())?;
                current_policies()?;
                let path = vault::export_destination::resolve_destination(&destination)?;
                vault::export_destination::refuse_open_sources(&path, reserved)?;
                let selected_keyfile = key
                    .as_ref()
                    .and_then(|key| key.keyfile.as_deref())
                    .map(PathBuf::from);
                if let Some(keyfile) = selected_keyfile.as_ref() {
                    vault::export_destination::refuse_open_sources(
                        &path,
                        std::slice::from_ref(keyfile),
                    )?;
                }
                // Acquisition follows destination and source admission. Only
                // requested output keyfile bytes are read, bounded and guarded.
                let keyfile = Zeroizing::new(
                    vault::read_keyfile(selected_keyfile.as_deref())
                        .map_err(|_| "EXPORT_KEYFILE_FAILED".to_owned())?,
                );
                origin.ensure_target(target).map_err(|_| cancelled())?;
                active_origin
                    .ensure_current(vaults.inner())
                    .map_err(|_| cancelled())?;
                current_policies()?;
                let output_key = key
                    .as_ref()
                    .map(|key| (key.password.as_str(), keyfile.as_deref()));
                let bytes = Zeroizing::new(
                    target.export_scoped_kdbx_content(&scope, policies.0, output_key)?,
                );
                origin.ensure_target(target).map_err(|_| cancelled())?;
                active_origin
                    .ensure_current(vaults.inner())
                    .map_err(|_| cancelled())?;
                current_policies()?;
                let final_path = vault::export_destination::resolve_destination(&destination)?;
                if final_path != path {
                    return Err(cancelled());
                }
                vault::export_destination::refuse_open_sources(&final_path, reserved)?;
                if let Some(keyfile) = selected_keyfile.as_ref() {
                    vault::export_destination::refuse_open_sources(
                        &final_path,
                        std::slice::from_ref(keyfile),
                    )?;
                }
                vault::file_io::write_named(&final_path, &bytes, "加密导出")?;
                Ok(final_path)
            })?
        };
        // Output credentials have no role in post-export actions.
        drop(key);
        let post_action_failed =
            with_vault_session(vaults.inner(), session.inner(), Some(&id), |target| {
                if origin.ensure_target(target).is_err()
                    || active_origin.ensure_current(vaults.inner()).is_err()
                {
                    return Ok(false);
                }
                let latest = config.encrypted_export_preferences()?;
                let mut failed = false;
                if policies.2
                    && latest.2
                    && origin.ensure_target(target).is_ok()
                    && active_origin.ensure_current(vaults.inner()).is_ok()
                {
                    let Some(path) = written_path.to_str() else {
                        return Ok(true);
                    };
                    failed |= app.opener().open_path(path, None::<&str>).is_err();
                }
                let latest = config.encrypted_export_preferences()?;
                if policies.3
                    && latest.3
                    && origin.ensure_target(target).is_ok()
                    && active_origin.ensure_current(vaults.inner()).is_ok()
                {
                    failed |= app.opener().reveal_item_in_dir(&written_path).is_err();
                }
                Ok(failed)
            })
            .unwrap_or(true);
        Ok(ExportResult { post_action_failed })
    })
    .await
    .map_err(|_| "EXPORT_KDBX_FAILED".to_owned())?
}
