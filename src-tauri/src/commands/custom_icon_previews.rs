//! Read-only raster previews; all decoding occurs outside the session lock.
use super::custom_icons::{capture_icon_origin, reserve_icon_worker};
use crate::vault::{self, VaultSession, VaultSessions};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Serialize;
use std::{collections::BTreeMap, sync::Mutex};
use zeroize::Zeroizing;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CustomIconPreviews {
    token: String,
    revision: u64,
    icons: BTreeMap<String, String>,
    unavailable: Vec<String>,
}

#[tauri::command]
pub(crate) async fn get_custom_icon_previews(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    expected_revision: u64,
) -> Result<CustomIconPreviews, String> {
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        None,
        false,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let inputs = origin.with_target(&app, |target, lifetime| {
            target.custom_icon_preview_inputs(expected_revision, lifetime)
        })?;
        let mut icons = BTreeMap::new();
        let mut unavailable = Vec::new();
        let mut total = 0usize;
        for (uuid, bytes) in inputs {
            origin.with_target(&app, |_, _| Ok(()))?;
            let png = vault::custom_icons::encode_custom_icon_preview(&bytes);
            origin.with_target(&app, |_, _| Ok(()))?;
            let Ok(png) = png else {
                unavailable.push(uuid);
                continue;
            };
            let png = Zeroizing::new(png);
            let encoded = BASE64.encode(png.as_slice());
            let length = "data:image/png;base64,".len() + encoded.len();
            if total.saturating_add(length) > 16 * 1024 * 1024 {
                unavailable.push(uuid);
                continue;
            }
            total += length;
            icons.insert(uuid, format!("data:image/png;base64,{encoded}"));
        }
        origin.with_target(&app, |_, lifetime| {
            Ok(CustomIconPreviews {
                token: lifetime.to_string(),
                revision: expected_revision,
                icons,
                unavailable,
            })
        })
    })
    .await
    .map_err(|_| "图标预览任务异常；请重新打开选择器")?
}
