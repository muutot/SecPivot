//! Official sender-thread keyboard layout adjustment, independent of Enigo's
//! target-layout key mapping. No process-wide or target-language changes.
use super::AutotypeError;
use crate::platform::focus::EntryMenuFocus;

#[cfg(target_os = "windows")]
fn unavailable() -> AutotypeError {
    AutotypeError::Input("AUTOTYPE_LAYOUT_UNAVAILABLE".into())
}

pub(crate) fn supported() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
        // SAFETY: Read-only layout query for this calling thread.
        unsafe { !GetKeyboardLayout(0).is_null() }
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Create, use and drop this guard on the same replay worker. Opaque HKLs are
/// metadata only, never dereferenced or transmitted to the renderer.
pub(super) struct LayoutGuard {
    // A thread layout must never be restored from a different worker.
    _thread_bound: std::marker::PhantomData<std::rc::Rc<()>>,
    #[cfg(target_os = "windows")]
    original: usize,
    #[cfg(target_os = "windows")]
    current: usize,
    #[cfg(target_os = "windows")]
    target: Option<usize>,
}
impl LayoutGuard {
    pub(super) fn new() -> Result<Self, AutotypeError> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
            // SAFETY: Read-only query of the replay worker's own current HKL.
            let original = unsafe { GetKeyboardLayout(0) as usize };
            if original == 0 {
                return Err(unavailable());
            }
            Ok(Self {
                original,
                current: original,
                target: None,
                _thread_bound: std::marker::PhantomData,
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(Self {
                _thread_bound: std::marker::PhantomData,
            })
        }
    }

    /// Return true only after an actual thread-local switch, requiring the
    /// caller's cancellable1ms settle and a final exact layout/focus recheck.
    pub(super) fn prepare(
        &mut self,
        adjust: bool,
        focus: Option<&EntryMenuFocus>,
    ) -> Result<bool, AutotypeError> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                ActivateKeyboardLayout, GetKeyboardLayout,
            };
            self.target = None;
            if !adjust {
                return Ok(false);
            }
            let target = focus
                .and_then(EntryMenuFocus::keyboard_layout)
                .ok_or_else(unavailable)?;
            // SAFETY: Query/change only this worker's layout. flags0 excludes
            // KLF_SETFORPROCESS, and no message is sent to a target window.
            if unsafe { GetKeyboardLayout(0) as usize } != self.current {
                return Err(unavailable());
            }
            let changed = target != self.current;
            if changed {
                let before = self.current;
                let previous = unsafe { ActivateKeyboardLayout(target as _, 0) as usize };
                let actual = unsafe { GetKeyboardLayout(0) as usize };
                if actual == target {
                    self.current = target;
                }
                if previous != before || actual != target {
                    return Err(unavailable());
                }
            }
            self.target = Some(target);
            if !self.current(focus) {
                return Err(unavailable());
            }
            Ok(changed)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (adjust, focus);
            Ok(false)
        }
    }

    pub(super) fn current(&self, focus: Option<&EntryMenuFocus>) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
            self.target.is_none_or(|target| {
                // SAFETY: Query only; exact captured destination is checked by
                // keyboard_layout both before and after its target-thread read.
                let worker_current = unsafe { GetKeyboardLayout(0) as usize == self.current };
                worker_current && focus.and_then(EntryMenuFocus::keyboard_layout) == Some(target)
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = focus;
            true
        }
    }
}
impl Drop for LayoutGuard {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                ActivateKeyboardLayout, GetKeyboardLayout,
            };
            // SAFETY: Restore only this worker's own original HKL if no later
            // thread-local change superseded the layout owned by this guard.
            unsafe {
                if self.current != self.original && GetKeyboardLayout(0) as usize == self.current {
                    let _ = ActivateKeyboardLayout(self.original as _, 0);
                }
            }
        }
    }
}
