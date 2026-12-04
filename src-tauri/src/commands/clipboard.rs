//! Clipboard read/clear IPC commands (extracted from commands.rs), plus the
//! backend-enforced scheduled wipe: a safety net that clears copied secrets
//! even if the webview process dies before the renderer's JS timer fires.
//!
//! One worker holds only the latest zeroizing fingerprint and deadline.
//! Replacement/cancel drops pending state immediately, while an in-flight
//! wipe verifies its generation and clipboard content under the native lock.

use crate::platform::clipboard;
mod scheduler;

use scheduler::LatestDeadline;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use zeroize::Zeroizing;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CopyWindowOrigin {
    pub token: String,
    pub session_id: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClipboardWriteReceipt {
    clear_seconds: u64,
    window_token: Option<String>,
}

/// Capability only; does not read or write the shared clipboard.
#[tauri::command]
pub(crate) fn clipboard_privacy_supported() -> bool {
    cfg!(all(desktop, target_os = "windows"))
}

/// Windows writes privacy formats, text and native wipe ownership in one
/// transaction. None is the authoritative unsupported-platform response.
#[tauri::command]
pub(crate) fn clipboard_write_text(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    config: tauri::State<'_, crate::config::ConfigStore>,
    text: String,
    window_origin: Option<CopyWindowOrigin>,
) -> Result<Option<ClipboardWriteReceipt>, String> {
    let text = Zeroizing::new(text);
    #[cfg(all(desktop, target_os = "windows"))]
    {
        let (privacy, seconds) = config.clipboard_preferences()?;
        let generation = copy_native_text_with_privacy(&text, seconds, privacy)?;
        // The native write released publication before taking the active
        // session mutex. record_copy also validates this exact generation.
        let requested_token = window_origin.as_ref().map(|origin| origin.token.clone());
        let window_token =
            super::window_copy::record_copy(&app, &window, window_origin, generation, seconds)
                .or(requested_token);
        Ok(Some(ClipboardWriteReceipt {
            clear_seconds: seconds,
            window_token,
        }))
    }
    #[cfg(not(all(desktop, target_os = "windows")))]
    {
        let _ = (app, window, config, text, window_origin);
        Ok(None)
    }
}

#[cfg(desktop)]
pub(crate) fn with_current_wipe_generation(generation: u64, action: impl FnOnce() -> bool) -> bool {
    wipe_scheduler().with_current(generation, action)
}

#[cfg(desktop)]
pub(crate) fn is_current_wipe_generation(generation: u64) -> bool {
    wipe_scheduler().is_current(generation)
}
// ---------------------------------------------------------------------------
// Clipboard commands
// ---------------------------------------------------------------------------

/// Current clipboard text (or `null` when it holds non-text content).
/// Used by the scheduled wipe to avoid destroying text the user copied in
/// another app after ours.
#[tauri::command]
pub(crate) fn clipboard_read_text() -> Result<Option<String>, String> {
    clipboard::read_clipboard_text()
}

/// Explicit clear on lock. False means no native bridge and requires the
/// renderer Clipboard API; never report a non-Windows no-op as success.
#[tauri::command]
pub(crate) fn clipboard_clear() -> Result<bool, String> {
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    wipe_scheduler().cancel()?;
    publication.native = None;
    publication.owned = None;
    #[cfg(desktop)]
    super::window_copy::actions().clear();
    if !cfg!(target_os = "windows") {
        return Ok(false);
    }
    clipboard::clear_clipboard().map(|()| true)
}

/// Windows comparison and clearing use one clipboard lock. None tells other
/// platforms to use the renderer's clipboard API rather than claiming a clear.
#[tauri::command]
pub(crate) fn clipboard_clear_if_matches(fingerprint: [u8; 32]) -> Result<Option<bool>, String> {
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    // A renderer timer predating a native menu copy cannot wipe it, even when
    // both copies contain the same value. The native worker owns this sequence.
    if publication.native_is_current() {
        return Ok(Some(false));
    }
    #[cfg(desktop)]
    let generation = super::window_copy::conditional_clear_generation();
    let fingerprint = WipeFingerprint(Zeroizing::new(fingerprint));
    if !cfg!(target_os = "windows") {
        return Ok(None);
    }
    let result = clipboard::clear_clipboard_text_if(|current| {
        fingerprint.matches(current.map(str::as_bytes))
    });
    if matches!(result, Ok(true)) {
        wipe_scheduler().cancel()?;
        publication.owned = None;
    }
    #[cfg(desktop)]
    super::window_copy::conditional_cleared(generation);
    result.map(Some)
}

#[derive(Clone, Copy)]
enum ClipboardFormat {
    Text,
    Entry,
    Entries,
}

impl ClipboardFormat {
    fn from_exchange_name(format: &str) -> Result<Self, String> {
        match format {
            crate::vault::exchange::CLIP_FORMAT_ENTRY => Ok(Self::Entry),
            crate::vault::exchange::CLIP_FORMAT_ENTRIES => Ok(Self::Entries),
            _ => Err("CLIPBOARD_EXCHANGE_FORMAT_INVALID".into()),
        }
    }
}

#[derive(Clone)]
struct WipeTask {
    format: ClipboardFormat,
    fingerprint: WipeFingerprint,
    sequence: Option<u32>,
}

static WIPE_SCHEDULER: OnceLock<Arc<LatestDeadline<WipeTask>>> = OnceLock::new();
static WIPE_WORKER: OnceLock<Result<(), String>> = OnceLock::new();
// Serializes native publication with all production reservations. Never retain
// this guard while acquiring vault locks or executing a window action; clipboard
// I/O also never holds the scheduler mutex.
struct NativePublication {
    sequence: u32,
    generation: u64,
}
struct Publication {
    native: Option<NativePublication>,
    // One zeroizing fingerprint survives a disabled timer for approved-exit
    // clearing. It never contains the text or binary entry payload.
    owned: Option<(u64, WipeTask)>,
}
impl Publication {
    fn native_is_current(&self) -> bool {
        self.native.as_ref().is_some_and(|native| {
            native.sequence != 0
                && native.sequence == clipboard_sequence()
                && wipe_scheduler().is_current(native.generation)
        })
    }
}
static PUBLICATION: Mutex<Publication> = Mutex::new(Publication {
    native: None,
    owned: None,
});

fn clipboard_sequence() -> u32 {
    #[cfg(target_os = "windows")]
    {
        // SAFETY: Read-only window-station counter; no clipboard data is read.
        unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() }
    }
    #[cfg(not(target_os = "windows"))]
    {
        0
    }
}

#[cfg(desktop)]
pub(crate) fn is_current_native_copy(generation: u64) -> bool {
    PUBLICATION.lock().is_ok_and(|publication| {
        publication
            .native
            .as_ref()
            .is_some_and(|native| native.generation == generation)
            && publication.native_is_current()
    })
}

/// Bounded window actions only. Caller already holds its vault admission lock;
/// no callback may acquire a vault lock or perform clipboard I/O.
#[cfg(desktop)]
pub(crate) fn with_current_native_copy(generation: u64, action: impl FnOnce() -> bool) -> bool {
    let Ok(publication) = PUBLICATION.lock() else {
        return false;
    };
    let Some(native) = publication
        .native
        .as_ref()
        .filter(|native| native.generation == generation)
    else {
        return false;
    };
    wipe_scheduler().with_current(generation, || {
        native.sequence != 0 && clipboard_sequence() == native.sequence && action()
    })
}

fn wipe_scheduler() -> &'static Arc<LatestDeadline<WipeTask>> {
    WIPE_SCHEDULER.get_or_init(LatestDeadline::new)
}

fn ensure_wipe_worker() -> Result<(), String> {
    WIPE_WORKER
        .get_or_init(|| {
            wipe_scheduler()
                .start_worker(perform_wipe)
                .map(|_worker| ())
        })
        .as_ref()
        .copied()
        .map_err(Clone::clone)
}

fn perform_wipe(scheduler: &LatestDeadline<WipeTask>, generation: u64, task: WipeTask) {
    let Ok(mut publication) = PUBLICATION.lock() else {
        return;
    };
    if !scheduler.is_current(generation) {
        return;
    }
    #[cfg(desktop)]
    super::window_copy::clear_generation(generation);
    let cleared = clear_task(scheduler, generation, &task).unwrap_or(false);
    if cleared
        && publication
            .owned
            .as_ref()
            .is_some_and(|(current, _)| *current == generation)
    {
        publication.owned = None;
        publication.native = None;
    }
}

fn clear_task(
    scheduler: &LatestDeadline<WipeTask>,
    generation: u64,
    task: &WipeTask,
) -> Result<bool, String> {
    match task.format {
        ClipboardFormat::Text => clipboard::clear_clipboard_text_if(|current| {
            task.sequence
                .is_none_or(|sequence| sequence == clipboard_sequence())
                && should_wipe(
                    scheduler.is_current(generation),
                    &task.fingerprint,
                    current.map(str::as_bytes),
                )
        }),
        ClipboardFormat::Entry | ClipboardFormat::Entries => clipboard::clear_clipboard_bytes_if(
            if matches!(task.format, ClipboardFormat::Entry) {
                crate::vault::exchange::CLIP_FORMAT_ENTRY
            } else {
                crate::vault::exchange::CLIP_FORMAT_ENTRIES
            },
            |current| {
                task.sequence
                    .is_none_or(|sequence| sequence == clipboard_sequence())
                    && should_wipe(scheduler.is_current(generation), &task.fingerprint, current)
            },
        ),
    }
}

/// Called only after the native exit gate has approved an empty workspace.
/// Foreign/changed content is preserved and unsupported platforms do no I/O.
#[cfg(desktop)]
pub(crate) fn clear_our_copy_on_exit(app: &tauri::AppHandle) -> Result<bool, String> {
    use tauri::Manager;
    if !cfg!(target_os = "windows")
        || !app
            .state::<crate::config::ConfigStore>()
            .clipboard_exit_enabled()
            .unwrap_or(true)
    {
        return Ok(false);
    }
    clear_owned_copy()
}

/// Native timeout cleanup uses the same ownership record as approved exits,
/// after successful workspace close. A foreign or superseding copy survives.
#[cfg(desktop)]
pub(crate) fn clear_our_copy_on_lock(app: &tauri::AppHandle) -> Result<bool, String> {
    use tauri::Manager;
    if !cfg!(target_os = "windows")
        || !app
            .state::<crate::config::ConfigStore>()
            .clipboard_lock_enabled()
            .unwrap_or(false)
    {
        return Ok(false);
    }
    clear_owned_copy()
}

#[cfg(desktop)]
fn clear_owned_copy() -> Result<bool, String> {
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE".to_owned())?;
    let Some((generation, task)) = publication.owned.take() else {
        return Ok(false);
    };
    let scheduler = wipe_scheduler();
    if !scheduler.is_current(generation) {
        return Ok(false);
    }
    let result = clear_task(scheduler, generation, &task);
    if matches!(result, Ok(true)) {
        scheduler.cancel()?;
        publication.native = None;
        super::window_copy::actions().clear();
    } else if result.is_err() {
        // Preserve the in-memory fingerprint while an existing timer may retry.
        publication.owned = Some((generation, task));
    }
    result
}

#[cfg(desktop)]
#[tauri::command]
pub(crate) fn clipboard_exit_clear_supported() -> bool {
    cfg!(target_os = "windows")
}

/// A scheduled task must never retain the copied plaintext or entry payload.
/// The short-lived source buffer is zeroized before the task is started.
#[derive(Clone)]
struct WipeFingerprint(Zeroizing<[u8; 32]>);

impl WipeFingerprint {
    fn from_bytes(bytes: &[u8]) -> Self {
        Self(Zeroizing::new(crate::crypto::sha256_bytes(bytes)))
    }

    fn matches(&self, current: Option<&[u8]>) -> bool {
        current.is_some_and(|bytes| crate::crypto::sha256_bytes(bytes) == *self.0)
    }
}

/// Generation and content must both match inside the clipboard lock.
fn should_wipe(is_current: bool, fingerprint: &WipeFingerprint, current: Option<&[u8]>) -> bool {
    is_current && fingerprint.matches(current)
}

/// Native menu copies share the existing worker and retain only a fingerprint.
/// The caller owns and zeroizes the temporary secret; no renderer payload is
/// created. Start the worker before publishing so a worker failure cannot leave
/// an unscheduled sensitive copy.
#[cfg(desktop)]
#[allow(dead_code)]
pub(crate) fn copy_native_text(text: &str, seconds: u64) -> Result<u64, String> {
    copy_native_text_with_privacy(text, seconds, clipboard::ClipboardPrivacy::default())
}

#[cfg(desktop)]
pub(crate) fn copy_native_text_with_privacy(
    text: &str,
    seconds: u64,
    privacy: clipboard::ClipboardPrivacy,
) -> Result<u64, String> {
    if seconds > 0 {
        ensure_wipe_worker()?;
    }
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    super::window_copy::actions().clear();
    let scheduler = wipe_scheduler();
    let native = clipboard::write_clipboard_text_committed_with_privacy(text, privacy, || {
        let sequence = clipboard_sequence();
        if sequence == 0 {
            return Err("CLIPBOARD_SEQUENCE_UNAVAILABLE".into());
        }
        let generation = scheduler.reserve()?;
        if seconds > 0
            && !scheduler.schedule_reserved(
                generation,
                WipeTask {
                    format: ClipboardFormat::Text,
                    fingerprint: WipeFingerprint::from_bytes(text.as_bytes()),
                    sequence: Some(sequence),
                },
                Duration::from_secs(seconds),
            )?
        {
            return Err("CLIPBOARD_SCHEDULE_UNAVAILABLE".into());
        }
        Ok(NativePublication {
            sequence,
            generation,
        })
    })?;
    let generation = native.generation;
    publication.owned = Some((
        generation,
        WipeTask {
            format: ClipboardFormat::Text,
            fingerprint: WipeFingerprint::from_bytes(text.as_bytes()),
            sequence: Some(native.sequence),
        },
    ));
    publication.native = Some(native);
    Ok(generation)
}

/// Entry exchange commits native ownership before returning to its renderer.
/// The caller owns a zeroizing payload; the worker retains only its digest.
#[allow(dead_code)]
pub(crate) fn copy_native_entries(
    bytes: &[u8],
    seconds: u64,
    privacy: clipboard::ClipboardPrivacy,
) -> Result<(), String> {
    copy_native_entries_with_format(
        crate::vault::exchange::CLIP_FORMAT_ENTRIES,
        bytes,
        seconds,
        privacy,
    )
}

/// The selected official format is part of native wipe and exit ownership.
pub(crate) fn copy_native_entries_with_format(
    format: &str,
    bytes: &[u8],
    seconds: u64,
    privacy: clipboard::ClipboardPrivacy,
) -> Result<(), String> {
    let wipe_format = ClipboardFormat::from_exchange_name(format)?;
    if !cfg!(target_os = "windows") {
        return Err("当前平台不支持条目数据交换".to_owned());
    }
    if seconds > 0 {
        ensure_wipe_worker()?;
    }
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    #[cfg(desktop)]
    super::window_copy::actions().clear();
    let scheduler = wipe_scheduler();
    let fingerprint = WipeFingerprint::from_bytes(bytes);
    let native =
        clipboard::write_clipboard_bytes_committed_with_privacy(format, bytes, privacy, || {
            let sequence = clipboard_sequence();
            if sequence == 0 {
                return Err("CLIPBOARD_SEQUENCE_UNAVAILABLE".into());
            }
            let generation = scheduler.reserve()?;
            if seconds > 0
                && !scheduler.schedule_reserved(
                    generation,
                    WipeTask {
                        format: wipe_format,
                        fingerprint: fingerprint.clone(),
                        sequence: Some(sequence),
                    },
                    Duration::from_secs(seconds),
                )?
            {
                return Err("CLIPBOARD_SCHEDULE_UNAVAILABLE".into());
            }
            Ok(NativePublication {
                sequence,
                generation,
            })
        })?;
    publication.owned = Some((
        native.generation,
        WipeTask {
            format: wipe_format,
            fingerprint,
            sequence: Some(native.sequence),
        },
    ));
    publication.native = Some(native);
    Ok(())
}

/// Cancel without creating a worker when no wipe has ever been scheduled.
#[tauri::command]
pub(crate) fn clipboard_cancel_scheduled_wipe() -> Result<(), String> {
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    publication.native = None;
    publication.owned = None;
    #[cfg(desktop)]
    super::window_copy::actions().clear();
    wipe_scheduler().cancel()
}

/// One shared worker survives renderer death. Zero seconds cancels an older
/// schedule; unsupported platforms rely on their renderer's clipboard API.
#[tauri::command]
pub(crate) fn clipboard_schedule_wipe(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    text: String,
    seconds: u64,
    window_origin: Option<CopyWindowOrigin>,
) -> Result<Option<String>, String> {
    let text = Zeroizing::new(text);
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    if publication.native_is_current() {
        return Err("CLIPBOARD_COPY_REPLACED".into());
    }
    let scheduler = wipe_scheduler();
    let generation = scheduler.reserve()?;
    let task = WipeTask {
        format: ClipboardFormat::Text,
        fingerprint: WipeFingerprint::from_bytes(text.as_bytes()),
        sequence: None,
    };
    publication.owned = Some((generation, task.clone()));
    drop(text);
    if seconds > 0 && cfg!(target_os = "windows") {
        ensure_wipe_worker()?;
        scheduler.schedule_reserved(generation, task, Duration::from_secs(seconds))?;
    }
    // record_copy acquires the active-session mutex. Release publication first
    // to preserve native copy's active -> registry -> publication lock order.
    drop(publication);
    #[cfg(desktop)]
    let token = super::window_copy::record_copy(&app, &window, window_origin, generation, seconds);
    #[cfg(not(desktop))]
    let token = {
        let _ = (app, window, window_origin);
        None
    };
    Ok(token)
}

/// Binary entry exchange uses the same latest-task slot as text. Its
/// short-lived read is zeroized before retaining only a fingerprint.
#[tauri::command]
pub(crate) fn clipboard_schedule_exchange_wipe(seconds: u64) -> Result<(), String> {
    let mut publication = PUBLICATION
        .lock()
        .map_err(|_| "CLIPBOARD_PUBLICATION_UNAVAILABLE")?;
    if publication.native_is_current() {
        return Err("CLIPBOARD_COPY_REPLACED".into());
    }
    #[cfg(desktop)]
    super::window_copy::actions().clear();
    let scheduler = wipe_scheduler();
    let generation = scheduler.reserve()?;
    publication.owned = None;
    if !cfg!(target_os = "windows") {
        return Ok(());
    }
    let Some(ours) = clipboard::read_clipboard_bytes_preferred(
        crate::vault::exchange::CLIP_FORMAT_ENTRIES,
        crate::vault::exchange::CLIP_FORMAT_ENTRY,
    )?
    else {
        return Ok(());
    };
    let task = WipeTask {
        format: ClipboardFormat::from_exchange_name(ours.format)?,
        fingerprint: WipeFingerprint::from_bytes(ours.bytes.as_slice()),
        sequence: Some(ours.sequence),
    };
    publication.owned = Some((generation, task.clone()));
    drop(ours);
    if seconds == 0 {
        return Ok(());
    }
    ensure_wipe_worker()?;
    scheduler
        .schedule_reserved(generation, task, Duration::from_secs(seconds))
        .map(|_installed| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::clipboard::tests::{
        clipboard_is_usable, lock_clipboard, restore_clipboard,
    };
    use crate::platform::clipboard::{read_clipboard_text, write_clipboard_text};

    #[test]
    fn scheduled_wipe_clears_our_own_text() {
        if std::env::var("SECPIVOT_CLIPBOARD_LIVE").as_deref() != Ok("1") {
            eprintln!("skip: live clipboard requires SECPIVOT_CLIPBOARD_LIVE=1");
            return;
        }
        let _guard = lock_clipboard();
        let saved = read_clipboard_text().ok().flatten();
        if !clipboard_is_usable("secpivot-wipe-probe") {
            eprintln!("no interactive clipboard on this station; skipping wipe assertion");
            restore_clipboard(saved);
            return;
        }
        write_clipboard_text("secpivot-scheduled-wipe").unwrap();
        let scheduler = wipe_scheduler();
        let generation = scheduler.reserve().unwrap();
        ensure_wipe_worker().unwrap();
        scheduler
            .schedule_reserved(
                generation,
                WipeTask {
                    format: ClipboardFormat::Text,
                    fingerprint: WipeFingerprint::from_bytes(b"secpivot-scheduled-wipe"),
                    sequence: None,
                },
                Duration::from_secs(1),
            )
            .unwrap();
        // The worker waits a full second against the *shared* Windows
        // clipboard. Re-check ownership just before sleeping so a foreign
        // clipboard change is reported as "cannot conclude" instead of being
        // misattributed to the wipe.
        if read_clipboard_text().ok().flatten().as_deref() != Some("secpivot-scheduled-wipe") {
            eprintln!("clipboard was replaced by another process; skipping wipe assertion");
            restore_clipboard(saved);
            return;
        }
        std::thread::sleep(Duration::from_millis(1800));
        let after = read_clipboard_text().ok().flatten();
        if after.as_deref() == Some("secpivot-scheduled-wipe") {
            panic!("the scheduled wipe must clear the exact text it owns");
        }
        if after.is_none() && read_clipboard_text().ok().flatten().is_none() {
            // Empty could be our wipe or another process emptying the
            // clipboard; only a still-present foreign value proves the wipe
            // did not fire. Treat the ambiguous case as inconclusive.
            eprintln!("clipboard emptied during the wipe window; outcome inconclusive");
        }
        restore_clipboard(saved);
    }

    /// Content/generation gate used by the actual worker callback; scheduler
    /// tests additionally exercise replacement and in-flight invalidation.
    #[test]
    fn superseded_generation_never_wipes() {
        let victim = WipeFingerprint::from_bytes(b"victim");
        let other = WipeFingerprint::from_bytes(b"other");
        // A superseded task cannot clear even if its fingerprint still matches.
        assert!(!should_wipe(false, &victim, Some(b"victim")));
        // The surviving generation only wipes for its own exact secret.
        assert!(!should_wipe(true, &other, Some(b"victim")));
        assert!(should_wipe(true, &victim, Some(b"victim")));
        // Empty, non-text, or foreign content is never ours to clear.
        assert!(!should_wipe(true, &victim, None));
        assert!(!should_wipe(true, &victim, Some(b"someone-else")));
        // An explicit cancel bumps the generation just like a new schedule.
        assert!(!should_wipe(false, &victim, Some(b"victim")));
    }

    #[test]
    fn binary_fingerprint_preserves_exact_content_ownership() {
        let ours = WipeFingerprint::from_bytes(&[0, 255, 0, 42]);
        assert!(should_wipe(true, &ours, Some(&[0, 255, 0, 42])));
        assert!(!should_wipe(true, &ours, Some(&[0, 255, 0, 43])));
        assert!(!should_wipe(true, &ours, Some(&[0, 255, 0, 42, 0])));
        assert!(!should_wipe(false, &ours, Some(&[0, 255, 0, 42])));
        assert!(!should_wipe(true, &ours, None));
        let empty = WipeFingerprint::from_bytes(b"");
        assert!(empty.matches(Some(b"")));
        assert!(!empty.matches(None));
    }

    #[test]
    fn zero_seconds_does_not_start_a_wipe() {
        if std::env::var("SECPIVOT_CLIPBOARD_LIVE").as_deref() != Ok("1") {
            eprintln!("skip: live clipboard requires SECPIVOT_CLIPBOARD_LIVE=1");
            return;
        }
        let _guard = lock_clipboard();
        assert!(wipe_scheduler().cancel().is_ok());
        assert!(clipboard_schedule_exchange_wipe(0).is_ok());
    }
}
