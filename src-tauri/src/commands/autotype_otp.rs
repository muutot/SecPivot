//! Advanced OTP input never sends the seed or generated code to the renderer.

use super::with_vault_session;
use crate::platform::autotype;
use crate::vault::{
    AutoTypeOtpKind, AutoTypeOtpResult, AutoTypeOtpStatus, VaultSession, VaultSessions,
};
use std::sync::Mutex;
use tauri::Manager;

#[tauri::command]
pub(crate) fn auto_type_otp(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    kind: AutoTypeOtpKind,
) -> Result<AutoTypeOtpResult, String> {
    let mut replay = autotype::ReplaySession::new(&app).map_err(|_| "OTP_REPLAY_UNAVAILABLE")?;
    if !replay.is_current() {
        return Err("OTP_REPLAY_CANCELLED".into());
    }
    let (context, state) = with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| {
            let prepared = target.prepare_otp_autotype(&uuid, kind)?;
            // HOTP advanced the revision; bind the resulting source, not the
            // revision before consuming the counter.
            replay.bind_source(target.autotype_origin());
            Ok(prepared)
        },
    )
    .map_err(|_| "OTP_PREPARATION_FAILED")?;
    let status = if !replay.is_current() {
        AutoTypeOtpStatus::Cancelled
    } else if let Some(window) = app.get_webview_window("main") {
        if replay.prepare_window(&window).is_err()
            || autotype::run_sequence_admitted("{PASSWORD}", &context, replay, || true).is_err()
        {
            AutoTypeOtpStatus::Failed
        } else {
            AutoTypeOtpStatus::Completed
        }
    } else {
        AutoTypeOtpStatus::Failed
    };
    // Always report a consumed HOTP's masked state, including replay refusal.
    Ok(AutoTypeOtpResult { state, status })
}
