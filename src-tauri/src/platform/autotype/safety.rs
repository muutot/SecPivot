//! Live replay policy; titles remain in memory and errors are static categories.
use crate::config::{AutoTypeSafetySettings, ConfigStore};
use crate::vault::autotype_matching::{normalize, window_matches};

#[derive(Clone, PartialEq, Eq)]
pub(super) struct WindowIdentity {
    pub handle: usize,
    pub process: u32,
    pub thread: u32,
}

pub(super) struct WindowSnapshot {
    pub identity: WindowIdentity,
    pub title: String,
}

enum Filter {
    Simple(String),
    Regex(regex::Regex),
}

pub(super) struct SafetyGuard {
    expected: Option<WindowSnapshot>,
    revision: Option<u64>,
    settings: AutoTypeSafetySettings,
    dashes: bool,
    filters: Vec<Filter>,
    cancelled: bool,
}

impl SafetyGuard {
    pub(super) fn new(expected: Option<WindowSnapshot>) -> Self {
        Self {
            expected,
            revision: None,
            settings: Default::default(),
            dashes: true,
            filters: Vec::new(),
            cancelled: false,
        }
    }

    pub(super) fn refresh(&mut self, config: &ConfigStore) -> Result<(), String> {
        if let Some((revision, settings, dashes)) = config.autotype_policy_after(self.revision)? {
            self.configure(revision, settings, dashes)?;
        }
        Ok(())
    }

    fn configure(
        &mut self,
        revision: u64,
        settings: AutoTypeSafetySettings,
        dashes: bool,
    ) -> Result<(), String> {
        let patterns = settings.validate_abort_windows()?;
        let mut filters = Vec::new();
        for pattern in patterns {
            let pattern = normalize(&pattern, dashes);
            let filter =
                if pattern.len() > 4 && pattern.starts_with("//") && pattern.ends_with("//") {
                    Filter::Regex(
                        regex::RegexBuilder::new(&pattern[2..pattern.len() - 2])
                            .case_insensitive(true)
                            .size_limit(100_000)
                            .build()
                            .map_err(|_| "AUTOTYPE_POLICY_INVALID")?,
                    )
                } else {
                    Filter::Simple(pattern)
                };
            filters.push(filter);
        }
        self.filters = filters;
        self.settings = settings;
        self.dashes = dashes;
        self.revision = Some(revision);
        Ok(())
    }

    pub(super) fn check(&mut self, config: &ConfigStore) -> Result<bool, String> {
        self.check_destination(config, None)
    }

    /// TCATO may have a legacy overlay fallback destination. Enabled policies
    /// require that actual receiver to be foreground; its title must not evade
    /// a deny filter by being hidden behind the overlay.
    pub(super) fn check_destination(
        &mut self,
        config: &ConfigStore,
        destination: Option<usize>,
    ) -> Result<bool, String> {
        if self.cancelled {
            return Ok(false);
        }
        if let Err(error) = self.refresh(config) {
            self.cancelled = true;
            return Err(error);
        }
        let needs_window = self.settings.cancel_on_window_change
            || self.settings.cancel_on_title_change
            || !self.filters.is_empty();
        if !needs_window {
            return Ok(true);
        }
        let current = foreground_snapshot();
        if destination.is_some_and(|handle| {
            current
                .as_ref()
                .is_none_or(|window| window.identity.handle != handle)
        }) {
            self.cancelled = true;
            return Ok(false);
        }
        Ok(self.validate(current.as_ref()))
    }

    fn validate(&mut self, current: Option<&WindowSnapshot>) -> bool {
        if self.cancelled {
            return false;
        }
        let Some(current) = current else {
            self.cancelled = true;
            return false;
        };
        let window_changed = self.settings.cancel_on_window_change
            && self
                .expected
                .as_ref()
                .is_none_or(|expected| expected.identity != current.identity);
        let title_changed = self.settings.cancel_on_title_change
            && self
                .expected
                .as_ref()
                .is_none_or(|expected| expected.title != current.title);
        let title = normalize(&current.title, self.dashes);
        let forbidden = self.filters.iter().any(|filter| match filter {
            Filter::Simple(pattern) => window_matches(pattern, &title, self.dashes),
            Filter::Regex(regex) => regex.is_match(&title),
        });
        self.cancelled = window_changed || title_changed || forbidden;
        !self.cancelled
    }
}

/// Bounded, stable Win32 snapshot. Unknown/truncated titles fail closed when a
/// window policy is enabled; empty titles are valid. No value is logged.
pub(super) fn foreground_snapshot() -> Option<WindowSnapshot> {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
            IsWindow,
        };
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() || IsWindow(hwnd) == 0 {
                return None;
            }
            let mut process = 0;
            let thread = GetWindowThreadProcessId(hwnd, &mut process);
            if thread == 0 || process == 0 {
                return None;
            }
            let len = GetWindowTextLengthW(hwnd);
            if !(0..=4096).contains(&len) {
                return None;
            }
            // Fixed upper bound also permits title growth between the two queries.
            let mut buffer = vec![0u16; 4098];
            let read = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
            if !(0..=4096).contains(&read)
                || (read == 0 && len != 0)
                || GetForegroundWindow() != hwnd
            {
                return None;
            }
            let mut final_process = 0;
            if GetWindowThreadProcessId(hwnd, &mut final_process) != thread
                || final_process != process
            {
                return None;
            }
            let title = String::from_utf16_lossy(&buffer[..read as usize]);
            // Matching helper bounds use UTF-8 bytes too; never silently drop a filter.
            if title.len() > 4096 {
                return None;
            }
            Some(WindowSnapshot {
                identity: WindowIdentity {
                    handle: hwnd as usize,
                    process,
                    thread,
                },
                title,
            })
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

#[cfg(test)]
#[path = "safety_tests.rs"]
mod tests;
