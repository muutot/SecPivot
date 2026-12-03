//! Owned modifier input, with complete character mapping before native input.
use super::modifiers::ModifierState;
use super::{AutotypeError, AutotypeToken};
use crate::platform::focus::EntryMenuFocus;
use enigo::{Direction, Enigo, Key, Keyboard};

fn failed() -> AutotypeError {
    AutotypeError::Input("AUTOTYPE_INPUT_FAILED".into())
}
fn unsupported() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_MODIFIED_CHARACTER_UNSUPPORTED".into())
}

const MODIFIERS: [(ModifierState, Key); 3] = [
    (ModifierState::SHIFT, Key::Shift),
    (ModifierState::CONTROL, Key::Control),
    (ModifierState::ALT, Key::Alt),
];

/// A synthetic device can exercise ownership failures without OS input.
pub(super) trait InputDevice {
    fn text(&mut self, text: &str) -> Result<(), AutotypeError>;
    fn key(&mut self, key: Key, direction: Direction) -> Result<(), AutotypeError>;
}
impl InputDevice for Enigo {
    fn text(&mut self, text: &str) -> Result<(), AutotypeError> {
        Keyboard::text(self, text).map_err(|_| failed())
    }
    fn key(&mut self, key: Key, direction: Direction) -> Result<(), AutotypeError> {
        Keyboard::key(self, key, direction).map_err(|_| failed())
    }
}

pub(super) struct TargetLayout {
    expected: Option<usize>,
}
impl TargetLayout {
    /// Direct token callers receive the same bounded preflight as parsed input.
    pub(super) fn preflight(
        tokens: &[AutotypeToken],
        focus: Option<&EntryMenuFocus>,
    ) -> Result<Self, AutotypeError> {
        if tokens.len() > super::syntax::MAX_TOKEN_EVENTS {
            return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
        }
        let has_modifiers = tokens
            .iter()
            .any(|token| matches!(token, AutotypeToken::Modifiers(state) if !state.is_empty()));
        #[cfg(target_os = "windows")]
        let expected = if has_modifiers {
            Some(
                focus
                    .and_then(EntryMenuFocus::keyboard_layout)
                    .ok_or_else(unsupported)?,
            )
        } else {
            None
        };
        #[cfg(not(target_os = "windows"))]
        let expected = {
            let _ = focus;
            None
        };
        let layout = Self { expected };
        let mut desired = ModifierState::NONE;
        let mut bytes = 0usize;
        for token in tokens {
            match token {
                AutotypeToken::Modifiers(state) => desired = *state,
                AutotypeToken::Text(text) => {
                    bytes = bytes
                        .checked_add(text.len())
                        .filter(|bytes| *bytes <= 256 * 1024)
                        .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()))?;
                    if text.contains('\0') {
                        return Err(unsupported());
                    }
                    if !desired.is_empty() {
                        for scalar in text.chars() {
                            layout.map(scalar)?;
                        }
                    }
                }
                _ => {}
            }
        }
        if has_modifiers {
            for (flag, _) in MODIFIERS {
                if physically_pressed(flag) {
                    return Err(unsupported());
                }
            }
        }
        Ok(layout)
    }

    pub(super) fn current(&self, focus: Option<&EntryMenuFocus>) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.expected.is_none_or(|expected| {
                focus.and_then(EntryMenuFocus::keyboard_layout) == Some(expected)
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = focus;
            true
        }
    }

    fn map(&self, scalar: char) -> Result<(Key, ModifierState), AutotypeError> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::VkKeyScanExW;
            let unit = u16::try_from(u32::from(scalar)).map_err(|_| unsupported())?;
            let layout = self.expected.ok_or_else(unsupported)?;
            // SAFETY: Pure mapping using the captured destination's opaque HKL.
            let mapped = unsafe { VkKeyScanExW(unit, layout as _) };
            if mapped == -1 {
                return Err(unsupported());
            }
            let mapped = mapped as u16;
            let required = ModifierState::from_bits((mapped >> 8) as u8)?;
            let virtual_key = u32::from(mapped & 0xff);
            if virtual_key == 0 {
                return Err(unsupported());
            }
            // Enigo's Unicode path uses the whole VkKeyScanExW result as a VK.
            // An explicit low-byte key prevents its silent text fallback.
            Ok((Key::Other(virtual_key), required))
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (self.expected, scalar);
            Err(unsupported())
        }
    }
}

fn physically_pressed(flag: ModifierState) -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
        };
        let key = if flag == ModifierState::SHIFT {
            VK_SHIFT
        } else if flag == ModifierState::CONTROL {
            VK_CONTROL
        } else {
            VK_MENU
        };
        // SAFETY: Read-only key state. No system input is generated here.
        unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = flag;
        false
    }
}

pub(super) struct OwnedInput<D: InputDevice> {
    device: D,
    layout: TargetLayout,
    desired: ModifierState,
    owned: ModifierState,
}
impl<D: InputDevice> OwnedInput<D> {
    pub(super) fn new(device: D, layout: TargetLayout) -> Self {
        Self {
            device,
            layout,
            desired: ModifierState::NONE,
            owned: ModifierState::NONE,
        }
    }
    pub(super) fn current_layout(&self, focus: Option<&EntryMenuFocus>) -> bool {
        self.layout.current(focus)
    }
    pub(super) fn set_modifiers(&mut self, state: ModifierState) -> Result<(), AutotypeError> {
        self.desired = state;
        self.release_except(state)
    }
    fn release_except(&mut self, required: ModifierState) -> Result<(), AutotypeError> {
        for (flag, key) in MODIFIERS.into_iter().rev() {
            if self.owned.contains(flag) && !required.contains(flag) {
                self.device.key(key, Direction::Release)?;
                self.owned = self.owned.without(flag);
            }
        }
        Ok(())
    }
    fn synchronize(&mut self, required: ModifierState) -> Result<(), AutotypeError> {
        self.release_except(required)?;
        for (flag, key) in MODIFIERS {
            if required.contains(flag) && !self.owned.contains(flag) {
                if physically_pressed(flag) {
                    return Err(unsupported());
                }
                // A failed sender may already have injected the press. Own the
                // release attempt before calling it, including unwinding paths.
                self.owned = self.owned.combine(flag);
                self.device.key(key, Direction::Press)?;
            }
        }
        Ok(())
    }
    pub(super) fn text(&mut self, scalar: char, text: &str) -> Result<(), AutotypeError> {
        if self.desired.is_empty() {
            self.synchronize(ModifierState::NONE)?;
            return self.device.text(text);
        }
        let (key, required) = self.layout.map(scalar)?;
        self.synchronize(self.desired.combine(required))?;
        self.device.key(key, Direction::Click)
    }
    pub(super) fn key(&mut self, key: Key) -> Result<(), AutotypeError> {
        self.synchronize(self.desired)?;
        self.device.key(key, Direction::Click)
    }
}
impl<D: InputDevice> Drop for OwnedInput<D> {
    fn drop(&mut self) {
        // Cleanup must still run after cancellation, focus loss or a bad layout.
        // Try each owned modifier independently if an earlier release fails.
        for (flag, key) in MODIFIERS.into_iter().rev() {
            if self.owned.contains(flag) {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    self.device.key(key, Direction::Release)
                }));
            }
        }
    }
}
