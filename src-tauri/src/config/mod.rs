//! App configuration: serde shape mirrors the frontend `AppSettings`
//! (`src/lib/types/settings.ts`), plus normalization and atomic persistence
//! to `<project_dir>/conf/config.json`.

#[cfg(test)]
mod clipboard_privacy_tests;
#[cfg(test)]
mod data_editor_font_style_tests;
#[cfg(test)]
mod display_font_style_tests;
#[cfg(test)]
mod entry_detail_visibility_tests;
#[cfg(test)]
mod entry_list_sorting_tests;
#[cfg(test)]
mod entry_list_system_lock_tests;
#[cfg(test)]
mod entry_menu_tests;
#[cfg(test)]
mod font_size_tests;
#[cfg(test)]
mod idle_exit_tests;
#[cfg(test)]
mod local_font_family_tests;
#[cfg(test)]
mod options_batch_43_60_tests;
#[cfg(test)]
mod options_batch_61_84_tests;
pub mod settings;
pub mod store;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod toolbar_visibility_tests;
#[cfg(test)]
mod view_language_tests;

#[cfg(test)]
mod autotype_safety_tests;

#[cfg(test)]
mod options_integration_tests;
#[cfg(test)]
mod proxy_settings_tests;
#[cfg(test)]
mod window_search_tests;

/// Recent-files cap; aligned with KeePass's `AceMru::DefaultMaxItemCount` (12).
pub(crate) const RECENT_FILES_MAX: usize = 12;

pub(crate) use self::settings::DEFAULT_BACKUP_TEMPLATE;
pub use self::settings::*;
pub use self::store::{resolve_data_dir, ConfigStore};
