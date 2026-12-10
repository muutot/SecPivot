//! Modifier state and owned replay keys; no field values enter errors or logs.
use super::AutotypeError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierState(u8);

impl ModifierState {
    pub const NONE: Self = Self(0);
    pub const SHIFT: Self = Self(1);
    pub const CONTROL: Self = Self(2);
    pub const ALT: Self = Self(4);

    pub fn combine(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
    pub(crate) fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub(crate) fn from_bits(bits: u8) -> Result<Self, AutotypeError> {
        if bits > 7 {
            return Err(AutotypeError::Policy("AUTOTYPE_MODIFIER_INVALID".into()));
        }
        Ok(Self(bits))
    }
}
