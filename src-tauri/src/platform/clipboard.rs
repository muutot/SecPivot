//! Windows clipboard helpers. The scheduled clipboard wipe must only clear
//! the text *we* copied: blindly emptying the clipboard could destroy
//! something the user copied in another app while the timer was pending.
//! Conditional clears hold one Win32 clipboard lock across read/compare/clear.

#[cfg(target_os = "windows")]
use windows_sys::{
    Win32::Foundation::{GlobalFree, HGLOBAL, HWND},
    Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
    },
    Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE, GMEM_ZEROINIT,
    },
    Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE},
};

#[cfg(target_os = "windows")]
const CF_UNICODETEXT: u32 = 13;

/// Nonsecret publication policy; both KeePass privacy requests default on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClipboardPrivacy {
    pub no_persist: bool,
    pub viewer_ignore: bool,
}

impl Default for ClipboardPrivacy {
    fn default() -> Self {
        Self {
            no_persist: true,
            viewer_ignore: true,
        }
    }
}

#[cfg(target_os = "windows")]
fn prepare_privacy_formats(
    privacy: ClipboardPrivacy,
) -> Result<Vec<(u32, ClipboardWriteBuffer)>, String> {
    let mut formats = Vec::with_capacity(4);
    if privacy.viewer_ignore {
        let marker: Vec<u8> = "SecPivot"
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        formats.push((
            register_format("Clipboard Viewer Ignore")?,
            ClipboardWriteBuffer::new(&marker)?,
        ));
    }
    if privacy.no_persist {
        for (name, value) in [
            ("ExcludeClipboardContentFromMonitorProcessing", 1u32),
            ("CanUploadToCloudClipboard", 0u32),
            ("CanIncludeInClipboardHistory", 0u32),
        ] {
            formats.push((
                register_format(name)?,
                ClipboardWriteBuffer::new(&value.to_le_bytes())?,
            ));
        }
    }
    Ok(formats)
}

#[cfg(target_os = "windows")]
const MAX_TEXT_FORMAT_BYTES: usize = 4 * 1024 * 1024;

#[cfg(target_os = "windows")]
struct OpenClipboardGuard;

#[cfg(target_os = "windows")]
impl Drop for OpenClipboardGuard {
    fn drop(&mut self) {
        // SAFETY: this guard exists only after this thread opened the clipboard.
        unsafe { CloseClipboard() };
    }
}

#[cfg(target_os = "windows")]
fn open_clipboard() -> Result<OpenClipboardGuard, String> {
    open_clipboard_for(std::ptr::null_mut())
}

#[cfg(target_os = "windows")]
fn open_clipboard_for(owner: HWND) -> Result<OpenClipboardGuard, String> {
    // SAFETY: null is valid for read/clear; writes pass a live same-thread owner.
    if unsafe { OpenClipboard(owner) } == 0 {
        return Err("打开剪贴板失败".to_owned());
    }
    Ok(OpenClipboardGuard)
}

#[cfg(target_os = "windows")]
struct ClipboardWriterOwner(HWND);

#[cfg(target_os = "windows")]
impl ClipboardWriterOwner {
    fn new() -> Result<Self, String> {
        const STATIC_CLASS: &[u16] = &[83, 84, 65, 84, 73, 67, 0];
        // SAFETY: STATIC is a built-in window class. This message-only window
        // stays invisible, owns no user data, and is destroyed on this thread.
        let owner = unsafe {
            CreateWindowExW(
                0,
                STATIC_CLASS.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        if owner.is_null() {
            return Err("创建剪贴板窗口失败".to_owned());
        }
        Ok(Self(owner))
    }
}

#[cfg(target_os = "windows")]
impl Drop for ClipboardWriterOwner {
    fn drop(&mut self) {
        // SAFETY: this guard uniquely owns the same-thread window. The
        // clipboard lock has already closed; published memory belongs to OS.
        unsafe { DestroyWindow(self.0) };
    }
}

#[cfg(target_os = "windows")]
struct ClipboardWriteBuffer {
    handle: HGLOBAL,
    locked: *mut u8,
    len: usize,
}

#[cfg(target_os = "windows")]
impl ClipboardWriteBuffer {
    fn new(bytes: &[u8]) -> Result<Self, String> {
        // SAFETY: the guard owns this allocation until successful publication.
        let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes.len()) };
        if handle.is_null() {
            return Err("分配剪贴板内存失败".to_owned());
        }
        let mut buffer = Self {
            handle,
            locked: std::ptr::null_mut(),
            len: bytes.len(),
        };
        buffer.locked = unsafe { GlobalLock(handle) }.cast();
        if buffer.locked.is_null() {
            return Err("锁定剪贴板内存失败".to_owned());
        }
        // SAFETY: GlobalLock pins this uniquely owned bytes.len() allocation.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.locked, bytes.len()) };
        Ok(buffer)
    }

    fn publish(mut self, format: u32) -> Result<(), String> {
        // SAFETY: caller holds the clipboard lock with a live owner. Win32
        // permits the allocation to remain locked until CloseClipboard.
        if unsafe { SetClipboardData(format, self.handle) }.is_null() {
            return Err("写入剪贴板失败".to_owned());
        }
        unsafe { GlobalUnlock(self.handle) };
        // SetClipboardData transferred ownership. Never wipe/free OS memory.
        self.handle = std::ptr::null_mut();
        Ok(())
    }
}

#[cfg(target_os = "windows")]
impl Drop for ClipboardWriteBuffer {
    fn drop(&mut self) {
        if self.handle.is_null() {
            return;
        }
        if !self.locked.is_null() {
            // SAFETY: unpublished bytes remain uniquely owned and locked.
            let bytes = unsafe { std::slice::from_raw_parts_mut(self.locked, self.len) };
            zeroize::Zeroize::zeroize(bytes);
            unsafe {
                GlobalUnlock(self.handle);
            }
        }
        unsafe { GlobalFree(self.handle) };
    }
}

#[cfg(target_os = "windows")]
fn write_clipboard_data_committed<T>(
    format: u32,
    bytes: &[u8],
    privacy: ClipboardPrivacy,
    commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let owner = ClipboardWriterOwner::new()?;
    let buffer = ClipboardWriteBuffer::new(bytes)?;
    // Complete registration/allocation before changing anyone else's copy.
    let metadata = prepare_privacy_formats(privacy)?;
    let _open = open_clipboard_for(owner.0)?;
    empty_open()?;
    let result = (|| {
        // Publish every requested marker before any secret-bearing payload.
        for (id, marker) in metadata {
            marker.publish(id)?;
        }
        buffer.publish(format)?;
        commit()
    })();
    match result {
        Ok(value) => Ok(value),
        Err(error) => {
            // Erase partial metadata, or a failed ownership commit, while the
            // same OS lock is held. No unprotected secret was published.
            let _ = empty_open();
            Err(error)
        }
    }
}

#[cfg(target_os = "windows")]
fn decode_clipboard_text(units: &[u16]) -> Result<String, String> {
    let end = units
        .iter()
        .position(|unit| *unit == 0)
        .ok_or_else(|| "剪贴板文本缺少终止符".to_owned())?;
    String::from_utf16(&units[..end]).map_err(|_| "剪贴板文本编码无效".to_owned())
}

/// Current clipboard text, if the clipboard holds Unicode text. Returns
/// `None` for empty or non-text content.
#[cfg(target_os = "windows")]
pub fn read_clipboard_text() -> Result<Option<String>, String> {
    let _open = open_clipboard()?;
    read_text_open()
}

/// Caller holds OpenClipboardGuard throughout every access to the OS handle.
#[cfg(target_os = "windows")]
fn read_text_open() -> Result<Option<String>, String> {
    let handle = unsafe { GetClipboardData(CF_UNICODETEXT) };
    if handle.is_null() {
        return Ok(None);
    }
    let byte_len = unsafe { GlobalSize(handle) };
    if !(2..=MAX_TEXT_FORMAT_BYTES).contains(&byte_len) || !byte_len.is_multiple_of(2) {
        return Err("剪贴板文本大小无效".to_owned());
    }
    let ptr = unsafe { GlobalLock(handle) } as *const u16;
    if ptr.is_null() {
        return Err("锁定剪贴板内存失败".to_owned());
    }
    // SAFETY: GlobalSize bounds this locked allocation; the length is even,
    // capped before allocation, and the clipboard remains open on this thread.
    let slice = unsafe { std::slice::from_raw_parts(ptr, byte_len / 2) };
    let text = decode_clipboard_text(slice);
    unsafe { GlobalUnlock(handle) };
    text.map(Some)
}

/// Compare and clear text while the clipboard is exclusively open, so a
/// foreign copy cannot arrive between the comparison and EmptyClipboard.
#[cfg(target_os = "windows")]
pub fn clear_clipboard_text_if(
    predicate: impl FnOnce(Option<&str>) -> bool,
) -> Result<bool, String> {
    let _open = open_clipboard()?;
    let text = read_text_open()?.map(zeroize::Zeroizing::new);
    if !predicate(text.as_ref().map(|text| text.as_str())) {
        return Ok(false);
    }
    empty_open()?;
    Ok(true)
}

#[cfg(not(target_os = "windows"))]
pub fn clear_clipboard_text_if(
    _predicate: impl FnOnce(Option<&str>) -> bool,
) -> Result<bool, String> {
    Ok(false)
}

#[cfg(target_os = "windows")]
fn empty_open() -> Result<(), String> {
    if unsafe { EmptyClipboard() } == 0 {
        return Err("清空剪贴板失败".to_owned());
    }
    Ok(())
}

/// Non-Windows stub: clipboard is handled by the webview (`navigator.clipboard`).
#[cfg(not(target_os = "windows"))]
pub fn read_clipboard_text() -> Result<Option<String>, String> {
    Ok(None)
}

/// Empty the clipboard (used when the frontend confirmed the clipboard still
/// holds our own text, or on lock with `clearOnLock`).
#[cfg(target_os = "windows")]
pub fn clear_clipboard() -> Result<(), String> {
    let _open = open_clipboard()?;
    empty_open()
}

/// Non-Windows stub: webview clipboard is cleared by the renderer.
#[cfg(not(target_os = "windows"))]
pub fn clear_clipboard() -> Result<(), String> {
    Ok(())
}

/// Write text with both privacy requests enabled. Production renderer copies
/// use the committed native IPC to bind their wipe sequence and window ticket.
#[allow(dead_code)]
#[cfg(target_os = "windows")]
pub fn write_clipboard_text(text: &str) -> Result<(), String> {
    write_clipboard_text_committed(text, || Ok(()))
}

/// Commit native wipe ownership while still holding the OS clipboard lock.
/// The callback performs metadata work only, never recursive clipboard I/O.
#[cfg(target_os = "windows")]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn write_clipboard_text_committed<T>(
    text: &str,
    commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    write_clipboard_text_committed_with_privacy(text, ClipboardPrivacy::default(), commit)
}

#[cfg(target_os = "windows")]
pub(crate) fn write_clipboard_text_committed_with_privacy<T>(
    text: &str,
    privacy: ClipboardPrivacy,
    commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let encoded = zeroize::Zeroizing::new(
        text.encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<u16>>(),
    );
    // SAFETY: view only our live-owned UTF-16 allocation as native-endian bytes.
    let bytes = unsafe { std::slice::from_raw_parts(encoded.as_ptr().cast(), encoded.len() * 2) };
    write_clipboard_data_committed(CF_UNICODETEXT, bytes, privacy, commit)
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
pub(crate) fn write_clipboard_text_committed_with_privacy<T>(
    _text: &str,
    _privacy: ClipboardPrivacy,
    _commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    Err("CLIPBOARD_NATIVE_UNAVAILABLE".into())
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
pub(crate) fn write_clipboard_text_committed<T>(
    _text: &str,
    _commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    Err("CLIPBOARD_NATIVE_UNAVAILABLE".into())
}

/// Non-Windows stub: webview clipboard writes are done by the renderer.
#[allow(dead_code)]
#[cfg(not(target_os = "windows"))]
pub fn write_clipboard_text(_text: &str) -> Result<(), String> {
    Ok(())
}

// ---------------------------------------------------------------------------
// Custom clipboard formats (KeePass entry exchange)
// ---------------------------------------------------------------------------

/// Cap for a single custom-format read. The clipboard is writable by any local
/// app, so the size is checked before the allocation, not after.
#[cfg(target_os = "windows")]
const MAX_CUSTOM_FORMAT_BYTES: usize = 64 * 1024 * 1024;

#[cfg(target_os = "windows")]
fn register_format(name: &str) -> Result<u32, String> {
    use windows_sys::Win32::System::DataExchange::RegisterClipboardFormatW;
    // SAFETY: `name` is a NUL-terminated UTF-16 buffer that outlives the call.
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let id = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
    if id == 0 {
        return Err("注册剪贴板格式失败".to_owned());
    }
    Ok(id)
}

/// Read a raw byte payload previously stored under a custom clipboard format.
/// `Ok(None)` means the clipboard simply does not hold that format.
#[cfg(target_os = "windows")]
pub fn read_clipboard_bytes(format: &str) -> Result<Option<Vec<u8>>, String> {
    let id = register_format(format)?;
    let _open = open_clipboard()?;
    read_bytes_open(id)
}

/// One selected format and sequence captured under the same clipboard lock.
/// The owned frame is zeroized when its paste/scheduling caller releases it.
pub(crate) struct ClipboardBytes {
    pub format: &'static str,
    pub bytes: zeroize::Zeroizing<Vec<u8>>,
    pub sequence: u32,
}

/// Fall back only when the preferred format is absent. An advertised format
/// with unreadable or invalid data refuses the whole read, without guessing.
#[cfg(target_os = "windows")]
pub(crate) fn read_clipboard_bytes_preferred(
    preferred: &'static str,
    fallback: &'static str,
) -> Result<Option<ClipboardBytes>, String> {
    use windows_sys::Win32::System::DataExchange::{
        GetClipboardSequenceNumber, IsClipboardFormatAvailable,
    };
    let formats = [
        (preferred, register_format(preferred)?),
        (fallback, register_format(fallback)?),
    ];
    let _open = open_clipboard()?;
    for (format, id) in formats {
        // SAFETY: Both format IDs were registered and the clipboard is open.
        if unsafe { IsClipboardFormatAvailable(id) } == 0 {
            continue;
        }
        let bytes = zeroize::Zeroizing::new(
            read_bytes_open(id)?.ok_or_else(|| "CLIPBOARD_FORMAT_UNREADABLE".to_owned())?,
        );
        // SAFETY: Read-only counter while the same clipboard lock is held.
        let sequence = unsafe { GetClipboardSequenceNumber() };
        if sequence == 0 {
            return Err("CLIPBOARD_SEQUENCE_UNAVAILABLE".into());
        }
        return Ok(Some(ClipboardBytes {
            format,
            bytes,
            sequence,
        }));
    }
    Ok(None)
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn read_clipboard_bytes_preferred(
    _preferred: &'static str,
    _fallback: &'static str,
) -> Result<Option<ClipboardBytes>, String> {
    Ok(None)
}

#[cfg(target_os = "windows")]
fn read_bytes_open(id: u32) -> Result<Option<Vec<u8>>, String> {
    let handle = unsafe { GetClipboardData(id) };
    if handle.is_null() {
        return Ok(None);
    }
    let len = unsafe { GlobalSize(handle) };
    if len == 0 || len > MAX_CUSTOM_FORMAT_BYTES {
        return Err("剪贴板数据大小无效".to_owned());
    }
    let ptr = unsafe { GlobalLock(handle) } as *const u8;
    if ptr.is_null() {
        return Err("锁定剪贴板内存失败".to_owned());
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
    unsafe {
        GlobalUnlock(handle);
    }
    Ok(Some(bytes))
}

#[cfg(target_os = "windows")]
pub fn clear_clipboard_bytes_if(
    format: &str,
    predicate: impl FnOnce(Option<&[u8]>) -> bool,
) -> Result<bool, String> {
    let id = register_format(format)?;
    let _open = open_clipboard()?;
    let bytes = read_bytes_open(id)?.map(zeroize::Zeroizing::new);
    if !predicate(bytes.as_ref().map(|bytes| bytes.as_slice())) {
        return Ok(false);
    }
    empty_open()?;
    Ok(true)
}

#[cfg(not(target_os = "windows"))]
pub fn clear_clipboard_bytes_if(
    _format: &str,
    _predicate: impl FnOnce(Option<&[u8]>) -> bool,
) -> Result<bool, String> {
    Ok(false)
}

/// Non-Windows stub: no OS clipboard bridge, so the exchange format is absent.
#[cfg(not(target_os = "windows"))]
pub fn read_clipboard_bytes(_format: &str) -> Result<Option<Vec<u8>>, String> {
    Ok(None)
}

/// Store a raw byte payload under a custom clipboard format, replacing whatever
/// the clipboard held. The clipboard takes ownership of the global memory.
#[cfg(target_os = "windows")]
pub fn write_clipboard_bytes(format: &str, bytes: &[u8]) -> Result<(), String> {
    write_clipboard_bytes_with_privacy(format, bytes, ClipboardPrivacy::default())
}

#[cfg(target_os = "windows")]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn write_clipboard_bytes_with_privacy(
    format: &str,
    bytes: &[u8],
    privacy: ClipboardPrivacy,
) -> Result<(), String> {
    write_clipboard_bytes_committed_with_privacy(format, bytes, privacy, || Ok(()))
}

#[cfg(target_os = "windows")]
pub(crate) fn write_clipboard_bytes_committed_with_privacy<T>(
    format: &str,
    bytes: &[u8],
    privacy: ClipboardPrivacy,
    commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let id = register_format(format)?;
    write_clipboard_data_committed(id, bytes, privacy, commit)
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn write_clipboard_bytes_committed_with_privacy<T>(
    _format: &str,
    _bytes: &[u8],
    _privacy: ClipboardPrivacy,
    _commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    Err("当前平台不支持条目数据交换".to_owned())
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
pub(crate) fn write_clipboard_bytes_with_privacy(
    _format: &str,
    _bytes: &[u8],
    _privacy: ClipboardPrivacy,
) -> Result<(), String> {
    Err("当前平台不支持条目数据交换".to_owned())
}

/// Non-Windows stub: the renderer has no binary clipboard bridge.
#[cfg(not(target_os = "windows"))]
pub fn write_clipboard_bytes(_format: &str, _bytes: &[u8]) -> Result<(), String> {
    Err("当前平台不支持条目数据交换".to_owned())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::Mutex;

    #[cfg(target_os = "windows")]
    #[test]
    fn clipboard_writer_owner_is_invisible_and_released_without_clipboard_access() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindow, IsWindowVisible};
        let owner = ClipboardWriterOwner::new().unwrap();
        let handle = owner.0;
        assert_ne!(unsafe { IsWindow(handle) }, 0);
        assert_eq!(unsafe { IsWindowVisible(handle) }, 0);
        drop(owner);
        assert_eq!(unsafe { IsWindow(handle) }, 0);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn text_read_stops_at_nul_before_allocation_padding() {
        let units = [b'A' as u16, 0, 0, b'X' as u16, 0];
        assert_eq!(decode_clipboard_text(&units).unwrap(), "A");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn malformed_text_is_rejected_without_lossy_replacement() {
        assert!(decode_clipboard_text(&[b'A' as u16]).is_err());
        assert!(decode_clipboard_text(&[0xD800, 0]).is_err());
        assert_eq!(decode_clipboard_text(&[0]).unwrap(), "");
        let emoji: Vec<u16> = "密码🔑".encode_utf16().chain([0, 0]).collect();
        assert_eq!(decode_clipboard_text(&emoji).unwrap(), "密码🔑");
    }

    /// The Windows clipboard is a process-wide resource. One shared guard for
    /// every clipboard test in the crate — a per-module lock left the platform
    /// and command tests free to interleave, so `OpenClipboard` contention made
    /// them read back each other's (or the developer's) text. Process-wide only:
    /// `cargo nextest` gives every test its own process, so the tests below
    /// also probe for a usable clipboard and skip instead of asserting on
    /// foreign content.
    pub(crate) static CLIPBOARD_LOCK: Mutex<()> = Mutex::new(());

    /// Lock the shared clipboard guard, tolerating a poisoned mutex left by an
    /// earlier failing test.
    pub(crate) fn lock_clipboard() -> std::sync::MutexGuard<'static, ()> {
        CLIPBOARD_LOCK
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    /// Whether this station has an interactive clipboard at all. A successful
    /// write followed by `Ok(None)`/`Err` means there is no window station to
    /// test against (CI, service session, locked desktop) — the caller must
    /// skip rather than assert against whatever else holds the clipboard.
    pub(crate) fn clipboard_is_usable(probe: &str) -> bool {
        matches!(write_clipboard_text(probe), Ok(()))
            && matches!(read_clipboard_text(), Ok(Some(ref text)) if text == probe)
    }

    /// Put back whatever the clipboard held before the test ran, so a test
    /// never destroys the developer's real clipboard contents.
    pub(crate) fn restore_clipboard(saved: Option<String>) {
        match saved {
            Some(text) => {
                let _ = write_clipboard_text(&text);
            }
            None => {
                let _ = clear_clipboard();
            }
        }
    }

    #[test]
    fn clipboard_read_write_round_trip() {
        if std::env::var("SECPIVOT_CLIPBOARD_LIVE").as_deref() != Ok("1") {
            eprintln!("skip: live clipboard requires SECPIVOT_CLIPBOARD_LIVE=1");
            return;
        }
        let _guard = lock_clipboard();
        let saved = read_clipboard_text().ok().flatten();
        if !clipboard_is_usable("secpivot-clipboard-probe") {
            eprintln!("no interactive clipboard on this station; skipping round-trip assertions");
            restore_clipboard(saved);
            return;
        }
        write_clipboard_text("secpivot-clipboard-test").unwrap();
        assert!(
            read_clipboard_text().ok().flatten().as_deref() == Some("secpivot-clipboard-test"),
            "a successful write must read back byte-for-byte"
        );
        restore_clipboard(saved);
    }

    #[test]
    fn clear_clipboard_empties_text() {
        if std::env::var("SECPIVOT_CLIPBOARD_LIVE").as_deref() != Ok("1") {
            eprintln!("skip: live clipboard requires SECPIVOT_CLIPBOARD_LIVE=1");
            return;
        }
        let _guard = lock_clipboard();
        let saved = read_clipboard_text().ok().flatten();
        if !clipboard_is_usable("secpivot-clear-probe") {
            eprintln!("no interactive clipboard on this station; skipping clear assertions");
            restore_clipboard(saved);
            return;
        }
        write_clipboard_text("to-be-emptied").unwrap();
        clear_clipboard().unwrap();
        assert_ne!(
            read_clipboard_text().unwrap().as_deref(),
            Some("to-be-emptied"),
            "clear_clipboard must remove the text it just wrote"
        );
        restore_clipboard(saved);
    }
}
