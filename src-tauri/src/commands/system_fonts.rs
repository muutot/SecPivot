//! Explicit, names-only installed-font selection. No font bytes or vault data.

#[cfg(any(windows, test))]
use std::collections::BTreeSet;

#[cfg(any(windows, test))]
const FAMILY_LIMIT: usize = 4096;
#[cfg(any(windows, test))]
const CALLBACK_LIMIT: usize = 65536;

#[cfg(any(windows, test))]
#[derive(Default)]
struct FontCatalog {
    names: BTreeSet<String>,
    callbacks: usize,
}

#[cfg(any(windows, test))]
impl FontCatalog {
    fn admit(&mut self, face: &[u16]) -> Result<(), String> {
        self.callbacks += 1;
        if self.callbacks > CALLBACK_LIMIT {
            return Err("Installed font enumeration exceeded its limit".into());
        }
        let end = face
            .iter()
            .position(|&unit| unit == 0)
            .ok_or("Invalid installed font name")?;
        let source = String::from_utf16(&face[..end]).map_err(|_| "Invalid installed font name")?;
        // GDI reports vertical faces prefixed by @ in addition to their family.
        if source.starts_with('@') {
            return Ok(());
        }
        let name = crate::config::settings::normalize_local_font_family(&source);
        if name.is_empty() {
            return Err("Invalid installed font name".into());
        }
        self.names.insert(name);
        if self.names.len() > FAMILY_LIMIT {
            return Err("Installed font enumeration exceeded its limit".into());
        }
        Ok(())
    }
}

#[cfg(windows)]
fn enumerate_windows_fonts() -> Result<Vec<String>, String> {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::LPARAM;
    use windows_sys::Win32::Graphics::Gdi::{
        EnumFontFamiliesExW, GetDC, ReleaseDC, DEFAULT_CHARSET, HDC, LOGFONTW, TEXTMETRICW,
    };

    struct DeviceContext(HDC);
    impl Drop for DeviceContext {
        fn drop(&mut self) {
            // The screen DC is released on the same worker that acquired it.
            unsafe {
                ReleaseDC(std::ptr::null_mut(), self.0);
            }
        }
    }
    struct Enumeration {
        catalog: FontCatalog,
        started: Instant,
        error: Option<String>,
    }
    unsafe extern "system" fn collect(
        font: *const LOGFONTW,
        _metrics: *const TEXTMETRICW,
        _font_type: u32,
        parameter: LPARAM,
    ) -> i32 {
        // EnumFontFamiliesExW invokes this synchronously; the context remains
        // exclusively borrowed on this worker until the enumeration returns.
        let context = unsafe { &mut *(parameter as *mut Enumeration) };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if font.is_null() {
                return Err("Invalid installed font enumeration".into());
            }
            if context.started.elapsed() > Duration::from_secs(5) {
                return Err("Installed font enumeration exceeded its time limit".into());
            }
            context.catalog.admit(unsafe { &(*font).lfFaceName })
        }));
        match result {
            Ok(Ok(())) => 1,
            Ok(Err(error)) => {
                context.error = Some(error);
                0
            }
            Err(_) => {
                context.error = Some("Installed font enumeration failed".into());
                0
            }
        }
    }

    let handle = unsafe { GetDC(std::ptr::null_mut()) };
    if handle.is_null() {
        return Err("Installed font enumeration is unavailable".into());
    }
    let dc = DeviceContext(handle);
    // A blank face name with DEFAULT_CHARSET enumerates every installed family,
    // across scripts; exact duplicate families collapse in the names-only set.
    let query = LOGFONTW {
        lfCharSet: DEFAULT_CHARSET,
        ..unsafe { std::mem::zeroed() }
    };
    let mut context = Enumeration {
        catalog: FontCatalog::default(),
        started: Instant::now(),
        error: None,
    };
    let completed = unsafe {
        EnumFontFamiliesExW(
            dc.0,
            &query,
            Some(collect),
            (&mut context as *mut Enumeration) as LPARAM,
            0,
        )
    };
    if let Some(error) = context.error {
        return Err(error);
    }
    if completed == 0 {
        return Err("Installed font enumeration failed".into());
    }
    Ok(context.catalog.names.into_iter().collect())
}

/// Unsupported platforms return null; manual local names remain available.
#[tauri::command]
pub(crate) async fn list_system_font_families() -> Result<Option<Vec<String>>, String> {
    #[cfg(windows)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static ENUMERATING: AtomicBool = AtomicBool::new(false);
        struct EnumerationLease;
        impl Drop for EnumerationLease {
            fn drop(&mut self) {
                ENUMERATING.store(false, Ordering::Release);
            }
        }
        if ENUMERATING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err("Installed font enumeration is already running".into());
        }
        let lease = EnumerationLease;
        tauri::async_runtime::spawn_blocking(move || {
            let _lease = lease;
            enumerate_windows_fonts().map(Some)
        })
        .await
        .map_err(|_| "Installed font enumeration failed".to_string())?
    }
    #[cfg(not(windows))]
    {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(name: &str) -> Vec<u16> {
        name.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[test]
    fn catalog_keeps_complete_unicode_families_and_exact_duplicates_without_vertical_aliases() {
        let mut catalog = FontCatalog::default();
        for name in [
            "Segoe UI",
            "思源宋体",
            "@思源宋体",
            "Segoe UI",
            "Arial",
            "Arial Unicode MS",
        ] {
            catalog.admit(&face(name)).unwrap();
        }
        assert_eq!(
            catalog.names.into_iter().collect::<Vec<_>>(),
            ["Arial", "Arial Unicode MS", "Segoe UI", "思源宋体"]
        );
    }

    #[test]
    fn catalog_refuses_malformed_names_and_never_returns_a_truncated_over_budget_result() {
        for invalid in [
            vec![65],
            vec![0],
            vec![0xd800, 0],
            face("bad\nfont"),
            face(&"x".repeat(129)),
        ] {
            let mut catalog = FontCatalog::default();
            assert!(catalog.admit(&invalid).is_err());
        }
        let mut catalog = FontCatalog::default();
        for index in 0..FAMILY_LIMIT {
            catalog.admit(&face(&format!("Font {index}"))).unwrap();
        }
        assert_eq!(catalog.names.len(), FAMILY_LIMIT);
        assert!(catalog.admit(&face("One more font")).is_err());
        let mut catalog = FontCatalog {
            callbacks: CALLBACK_LIMIT,
            ..FontCatalog::default()
        };
        assert!(catalog.admit(&face("Arial")).is_err());
        assert!(catalog.names.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn installed_font_enumerator_returns_current_admitted_names_without_font_bytes() {
        let fonts = enumerate_windows_fonts().unwrap();
        assert!(!fonts.is_empty());
        assert!(fonts.len() <= FAMILY_LIMIT);
        assert!(fonts.windows(2).all(|pair| pair[0] < pair[1]));
        for family in fonts {
            assert!(!family.starts_with('@'));
            assert_eq!(
                crate::config::settings::normalize_local_font_family(&family),
                family
            );
        }
    }
}
