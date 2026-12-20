//! App settings serde shapes (mirrors `src/lib/types/settings.ts`) plus
//! defaults and normalization.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use super::RECENT_FILES_MAX;

/// Same UTF-16 limit, control rejection and whitespace trim as the renderer.
pub(crate) fn normalize_local_font_family(source: &str) -> String {
    if source.encode_utf16().count() > 128
        || source
            .chars()
            .any(|c| matches!(c as u32, 0..=0x1f | 0x7f..=0x9f | 0x2028 | 0x2029))
    {
        return String::new();
    }
    source
        .trim_matches(|c: char| {
            matches!(
                c as u32,
                0x20 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x202f | 0x205f | 0x3000 | 0xfeff
            )
        })
        .to_owned()
}

fn normalize_font_size(size: &mut f64, unit: &mut String, max_pixels: f64) {
    if !matches!(unit.as_str(), "px" | "pt") {
        *unit = "px".into();
    }
    let valid = size.is_finite()
        && (*size == 0.0
            || if unit.as_str() == "pt" {
                *size >= 6.0 && *size <= max_pixels * 0.75
            } else {
                size.fract() == 0.0 && *size >= 8.0 && *size <= max_pixels
            });
    if !valid {
        *size = 0.0;
    }
}

/// Default backup file name template. `{name}` = file stem, `{timestamp}` =
/// `YYYYMMDDHHmmssSSS`, `{ext}` = original extension.
pub(crate) const DEFAULT_BACKUP_TEMPLATE: &str = "{name}.{timestamp}.{ext}.bak";
// ---------------------------------------------------------------------------
// Serde shapes (camelCase on the wire)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeColors {
    pub bg: String,
    pub settings_bg: String,
    pub accent: String,
    pub text_primary: String,
    pub text_muted: String,
    pub border: String,
    pub card_bg: String,
    pub surface_bg: String,
    pub status_bar_bg: String,
    pub hover_bg: String,
    pub input_bg: String,
    pub text_secondary: String,
    pub text_faint: String,
    pub placeholder_color: String,
    pub border_subtle: String,
    pub selection_color: String,
    pub link_color: String,
    pub success_color: String,
    pub danger_color: String,
    pub warning_color: String,
    pub scrollbar_color: String,
}

impl ThemeColors {
    pub fn dark() -> Self {
        Self {
            bg: "#111111".into(),
            settings_bg: "#1b1b1b".into(),
            accent: "#8bc34a".into(),
            text_primary: "#f5f5f5".into(),
            text_muted: "#999999".into(),
            border: "#3a3a3a".into(),
            card_bg: "#1e1e1e".into(),
            surface_bg: "#1e1e1e".into(),
            status_bar_bg: "#181818".into(),
            hover_bg: "#2c2c2c".into(),
            input_bg: "#1a1a1a".into(),
            text_secondary: "#b2b2b2".into(),
            text_faint: "#6e6e6e".into(),
            placeholder_color: "#6e6e6e".into(),
            border_subtle: "#292929".into(),
            selection_color: "#808080".into(),
            link_color: "#1e90ff".into(),
            success_color: "#51b96b".into(),
            danger_color: "#e85d5d".into(),
            warning_color: "#e2c05d".into(),
            scrollbar_color: "#858585".into(),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: "#f3f3f3".into(),
            settings_bg: "#fafafa".into(),
            accent: "#646464".into(),
            text_primary: "#303030".into(),
            text_muted: "#656565".into(),
            border: "#d2d2d2".into(),
            card_bg: "#ffffff".into(),
            surface_bg: "#ffffff".into(),
            status_bar_bg: "#eeeeee".into(),
            hover_bg: "#ededed".into(),
            input_bg: "#f7f7f7".into(),
            text_secondary: "#505050".into(),
            text_faint: "#6b6b6b".into(),
            placeholder_color: "#6b6b6b".into(),
            border_subtle: "#e2e2e2".into(),
            selection_color: "#6b6b6b".into(),
            link_color: "#376c9e".into(),
            success_color: "#238041".into(),
            danger_color: "#c83a42".into(),
            warning_color: "#807500".into(),
            scrollbar_color: "#b0b0b0".into(),
        }
    }
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::dark()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomTheme {
    pub name: String,
    pub colors: ThemeColors,
}

impl Default for CustomTheme {
    fn default() -> Self {
        Self {
            name: "自定义 1".into(),
            colors: ThemeColors::dark(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FontSizes {
    pub base: i32,
    pub secondary: i32,
    pub card_title: i32,
    pub card_preview: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DisplayFont {
    pub enabled: bool,
    pub family: String,
    pub custom_family: String,
    /// Zero follows UI size; pixel integers or fractional points remain compact.
    pub size: f64,
    pub size_unit: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
}

impl Default for DisplayFont {
    fn default() -> Self {
        Self {
            enabled: false,
            family: "default".into(),
            custom_family: String::new(),
            size: 0.0,
            size_unit: "px".into(),
            bold: false,
            italic: false,
            underline: false,
            strikeout: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DataEditorFont {
    pub family: String,
    pub custom_family: String,
    /// Zero follows the shared secondary UI text size; units are px or pt.
    pub size: f64,
    pub size_unit: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
}

impl Default for DataEditorFont {
    fn default() -> Self {
        Self {
            family: "default".into(),
            custom_family: String::new(),
            size: 0.0,
            size_unit: "px".into(),
            bold: false,
            italic: false,
            underline: false,
            strikeout: false,
        }
    }
}

impl Default for FontSizes {
    fn default() -> Self {
        Self {
            base: 14,
            secondary: 11,
            card_title: 13,
            card_preview: 11,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DensitySettings {
    /// Entry-table row height in px, applied via `--entry-row-height` so the
    /// CSS renders exactly what the setting says (narrow rows floor at 36px).
    pub entry_row_height: i32,
    pub group_gap: i32,
    pub group_padding_y: i32,
    pub group_indent: i32,
    pub group_radius: i32,
    #[serde(default = "default_true")]
    pub show_group_icon: bool,
    #[serde(default = "default_true")]
    pub show_group_chevron: bool,
}

impl Default for DensitySettings {
    fn default() -> Self {
        Self {
            entry_row_height: 30,
            group_gap: 2,
            group_padding_y: 3,
            group_indent: 12,
            group_radius: 6,
            show_group_icon: true,
            show_group_chevron: true,
        }
    }
}

/// One entry-table column's persisted state (KeePass-style list). `id` is
/// the built-in column id ("title", "username", "password", "url", "totp",
/// "notes", "tags", "created", "modified", "expires", "size") or
/// `custom:<field name>` for entry custom fields. `width` is px; the "title"
/// column uses `0` as an auto sentinel (the frontend resolves it to the
/// default column width).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EntryColumnState {
    pub id: String,
    #[serde(default = "default_true")]
    pub visible: bool,
    pub width: i32,
}

impl Default for EntryColumnState {
    fn default() -> Self {
        Self {
            id: String::new(),
            visible: true,
            width: 120,
        }
    }
}

pub(crate) fn col(id: &str, visible: bool, width: i32) -> EntryColumnState {
    EntryColumnState {
        id: id.into(),
        visible,
        width,
    }
}

/// Default entry-table columns, mirroring the frontend
/// `DEFAULT_ENTRY_COLUMNS` in `src/lib/services/settings.ts`.
pub fn default_entry_columns() -> Vec<EntryColumnState> {
    vec![
        col("title", true, 0),
        col("username", true, 120),
        col("password", true, 100),
        col("url", true, 180),
        col("totp", true, 96),
        col("notes", false, 160),
        col("tags", false, 120),
        col("created", false, 140),
        col("modified", false, 140),
        col("expires", false, 140),
        col("size", false, 80),
        col("historyCount", false, 70),
        col("attachmentCount", false, 90),
        col("autoTypeEnabled", false, 90),
        col("overrideUrl", false, 140),
        col("uuid", false, 280),
    ]
}

pub fn default_toolbar_order() -> Vec<String> {
    vec![
        "toggleDetail".into(),
        "securityReport".into(),
        "similarPasswords".into(),
        "hibpCheck".into(),
        "expiredEntries".into(),
        "clearHistory".into(),
        "importMenu".into(),
        "exportMenu".into(),
        "dbSettings".into(),
        "appSettings".into(),
    ]
}
pub fn default_toolbar_separators() -> Vec<String> {
    vec![
        "toggleDetail".into(),
        "expiredEntries".into(),
        "clearHistory".into(),
        "exportMenu".into(),
    ]
}
pub fn default_toolbar_full_order() -> Vec<String> {
    vec![
        "newEntry".into(),
        "save".into(),
        "saveAs".into(),
        "lock".into(),
        "toggleDetail".into(),
        "securityReport".into(),
        "similarPasswords".into(),
        "hibpCheck".into(),
        "expiredEntries".into(),
        "importMenu".into(),
        "exportMenu".into(),
        "clearHistory".into(),
        "dbSettings".into(),
        "appSettings".into(),
        "moreMenu".into(),
        "windowMinimize".into(),
        "windowMaximize".into(),
        "windowClose".into(),
    ]
}
pub fn default_toolbar_full_separators() -> Vec<String> {
    vec![
        "saveAs".into(),
        "toggleDetail".into(),
        "expiredEntries".into(),
        "exportMenu".into(),
        "dbSettings".into(),
        "appSettings".into(),
        "moreMenu".into(),
    ]
}
pub(crate) fn legacy_default_toolbar_full_order() -> Vec<String> {
    vec![
        "newEntry".into(),
        "save".into(),
        "saveAs".into(),
        "lock".into(),
        "toggleDetail".into(),
        "securityReport".into(),
        "similarPasswords".into(),
        "hibpCheck".into(),
        "expiredEntries".into(),
        "clearHistory".into(),
        "importMenu".into(),
        "exportMenu".into(),
        "dbSettings".into(),
        "appSettings".into(),
        "moreMenu".into(),
        "windowMinimize".into(),
        "windowMaximize".into(),
        "windowClose".into(),
    ]
}
pub fn default_toolbar_sides() -> HashMap<String, String> {
    let mut m = HashMap::new();
    for id in ["newEntry", "save", "saveAs", "lock"] {
        m.insert(id.into(), "left".into());
    }
    for id in [
        "toggleDetail",
        "securityReport",
        "similarPasswords",
        "hibpCheck",
        "expiredEntries",
        "clearHistory",
        "importMenu",
        "exportMenu",
        "dbSettings",
        "appSettings",
        "moreMenu",
        "windowMinimize",
        "windowMaximize",
        "windowClose",
    ] {
        m.insert(id.into(), "right".into());
    }
    m
}

/// One named advanced-search query (mirrors `AdvancedSearchQuery` in
/// `src/lib/utils/entry-search.ts`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AdvancedSearchQuery {
    pub text: String,
    pub field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    pub regex: bool,
    pub match_all_terms: bool,
    pub case_sensitive: bool,
    pub exclude: bool,
    pub only_expired: bool,
    pub exclude_expired: bool,
    pub ignore_group_searching: bool,
    pub search_in_history: bool,
    pub deref_data: bool,
    pub only_favorites: bool,
    pub tags: String,
    pub require_quality_check: bool,
}

impl Default for AdvancedSearchQuery {
    fn default() -> Self {
        Self {
            text: String::new(),
            field: "all".into(),
            fields: None,
            regex: false,
            match_all_terms: false,
            case_sensitive: false,
            exclude: false,
            only_expired: false,
            exclude_expired: false,
            ignore_group_searching: false,
            search_in_history: false,
            deref_data: false,
            only_favorites: false,
            tags: String::new(),
            require_quality_check: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedSearch {
    pub name: String,
    pub query: AdvancedSearchQuery,
}

/// Last applied advanced-search switches; no keyword or tag condition is stored.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LastUsedSearchOptions {
    pub field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    pub regex: bool,
    pub match_all_terms: bool,
    pub case_sensitive: bool,
    pub exclude: bool,
    pub only_expired: bool,
    pub exclude_expired: bool,
    pub ignore_group_searching: bool,
    pub search_in_history: bool,
    pub deref_data: bool,
    pub only_favorites: bool,
    pub require_quality_check: bool,
}

impl Default for LastUsedSearchOptions {
    fn default() -> Self {
        Self {
            field: "all".into(),
            fields: None,
            regex: false,
            match_all_terms: false,
            case_sensitive: false,
            exclude: false,
            only_expired: false,
            exclude_expired: false,
            ignore_group_searching: false,
            search_in_history: false,
            deref_data: false,
            only_favorites: false,
            require_quality_check: false,
        }
    }
}

/// Per-item visibility for secondary toolbar/window actions.
/// `true` = show directly on the main toolbar (or window chrome);
/// `false` = inside the More menu (or hidden for window buttons).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolbarItemVisibility {
    #[serde(default = "default_true")]
    pub new_entry: bool,
    #[serde(default = "default_true")]
    pub save: bool,
    #[serde(default = "default_toolbar_base")]
    pub save_as: bool,
    #[serde(default = "default_true")]
    pub lock: bool,
    #[serde(default = "default_toolbar_base")]
    pub toggle_detail: bool,
    #[serde(default = "default_toolbar_base")]
    pub security_report: bool,
    pub similar_passwords: bool,
    pub hibp_check: bool,
    pub import_menu: bool,
    #[serde(default = "default_toolbar_base")]
    pub export_menu: bool,
    pub expired_entries: bool,
    pub clear_history: bool,
    pub db_settings: bool,
    #[serde(default = "default_toolbar_base")]
    pub app_settings: bool,
    #[serde(default = "default_true")]
    pub window_minimize: bool,
    #[serde(default = "default_true")]
    pub window_maximize: bool,
    #[serde(default = "default_true")]
    pub window_close: bool,
}

impl Default for ToolbarItemVisibility {
    fn default() -> Self {
        let base = !cfg!(any(target_os = "android", target_os = "ios"));
        Self {
            new_entry: true,
            save: true,
            save_as: base,
            lock: true,
            toggle_detail: base,
            security_report: base,
            similar_passwords: false,
            hibp_check: false,
            import_menu: false,
            export_menu: base,
            expired_entries: false,
            clear_history: false,
            db_settings: false,
            app_settings: base,
            window_minimize: true,
            window_maximize: true,
            window_close: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ListGroupingMode {
    #[default]
    Auto,
    On,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EntryListSorting {
    pub column: String,
    pub direction: String,
    pub database_order: bool,
}

impl Default for EntryListSorting {
    fn default() -> Self {
        Self {
            column: "title".into(),
            direction: "asc".into(),
            database_order: false,
        }
    }
}

fn sortable_column_id(id: &str) -> bool {
    id.encode_utf16().count() <= 2 * 1024 * 1024
        && (id.starts_with("custom:")
            || matches!(
                id,
                "title"
                    | "username"
                    | "url"
                    | "notes"
                    | "tags"
                    | "created"
                    | "modified"
                    | "lastAccessTime"
                    | "lastPasswordModTime"
                    | "expires"
                    | "size"
                    | "overrideUrl"
                    | "uuid"
            ))
}

fn normalize_entry_list_sorting(mut value: EntryListSorting) -> EntryListSorting {
    if !sortable_column_id(&value.column) {
        value.column = "title".into();
    }
    if !matches!(value.direction.as_str(), "asc" | "desc") {
        value.direction = "asc".into();
    }
    value
}

fn deserialize_entry_list_sorting<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<EntryListSorting, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(normalize_entry_list_sorting(EntryListSorting {
        column: value
            .get("column")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("title")
            .into(),
        direction: value
            .get("direction")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("asc")
            .into(),
        database_order: value
            .get("databaseOrder")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
    }))
}

fn deserialize_tray_bool<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<bool, D::Error> {
    Ok(serde_json::Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or(false))
}

fn deserialize_detail_pane_position<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value.as_str() {
        Some("bottom") => "bottom",
        _ => "right",
    }
    .into())
}

fn deserialize_detail_pane_height<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<i32, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_f64()
        .filter(|v| v.fract() == 0.0 && (120.0..=480.0).contains(v))
        .map(|v| v as i32)
        .unwrap_or(220))
}

fn deserialize_entry_list_deref_false<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<bool, D::Error> {
    Ok(serde_json::Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or(false))
}
fn deserialize_entry_list_deref_true<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<bool, D::Error> {
    Ok(serde_json::Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or(true))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GeneralSettings {
    /// KeePass MainWindow.EntryListShowDerefData/Async/AndRefs.
    #[serde(deserialize_with = "deserialize_entry_list_deref_false")]
    pub entry_list_show_deref_data: bool,
    #[serde(deserialize_with = "deserialize_entry_list_deref_false")]
    pub entry_list_show_deref_data_async: bool,
    #[serde(deserialize_with = "deserialize_entry_list_deref_true")]
    pub entry_list_show_deref_data_and_refs: bool,
    pub language: String,
    pub theme: String,
    pub theme_colors: ThemeColors,
    pub custom_presets: Vec<ThemeColors>,
    pub custom_themes: Vec<CustomTheme>,
    pub density: DensitySettings,
    #[serde(default = "default_true")]
    pub show_descriptions: bool,
    /// KeePass UI.OptimizeForScreenReader; manual false does not disable detected readers.
    pub optimize_for_screen_reader: bool,
    pub show_db_open_unk_ver_dialog: bool,
    /// KeePass UI.ShowCmdUriConfirmDialog; only explicit overrides can launch commands.
    pub show_cmd_uri_confirm_dialog: bool,
    pub show_ref_p_plh_confirm_dialog: bool,
    pub font_sizes: FontSizes,
    pub data_editor_word_wrap: bool,
    pub data_editor_font: DataEditorFont,
    pub standard_font: DisplayFont,
    pub password_font: DisplayFont,
    pub window_effect: String,
    pub window_opacity: i32,
    /// Keep the main window above other windows (KeePass Interface option).
    #[serde(default)]
    pub always_on_top: bool,
    /// KeePass MainWindow.MinimizeAfterAutoType; completed Windows replay only.
    pub minimize_after_auto_type: bool,
    /// KeePass MainWindow.EscAction; default lock, normalized to five actions.
    pub escape_action: String,
    /// KeePass MainWindow.DropToBackAfterClipboardCopy, Windows only.
    pub drop_to_back_after_clipboard_copy: bool,
    /// KeePass MainWindow.MinimizeAfterClipboardCopy; Windows, default off.
    pub minimize_after_clipboard_copy: bool,
    /// KeePass AceTrayIcon preferences; Windows runtime capability required.
    #[serde(deserialize_with = "deserialize_tray_bool")]
    pub tray_single_click_default: bool,
    #[serde(deserialize_with = "deserialize_tray_bool")]
    pub tray_gray_icon: bool,
    #[serde(deserialize_with = "deserialize_tray_bool")]
    pub tray_show_only_if_trayed: bool,
    #[serde(default = "default_true")]
    pub remember_last_database: bool,
    pub auto_reload_changed_files: bool,
    /// KeePass UI.ShowDbMntncResultsDialog; status feedback is independent.
    pub show_db_maintenance_results_dialog: bool,
    /// KeePass UI.ShowImportStatusDialog; status during import, not a result preference.
    #[serde(deserialize_with = "deserialize_import_status_preference")]
    pub show_import_status_dialog: bool,
    /// KeePass UI.ShowAdvAutoTypeCommands; fixed credential recipe menu.
    #[serde(deserialize_with = "deserialize_advanced_autotype_preference")]
    pub show_adv_auto_type_commands: bool,
    /// Supported AceAutoTypeCtxFlags; the password column is excluded.
    #[serde(deserialize_with = "deserialize_autotype_ctx_flags")]
    pub auto_type_ctx_flags: u32,
    /// KeePass AceMru.MaxItemCount; zero disables recent database recording.
    pub recent_files_max: i32,
    pub recent_files: Vec<String>,
    /// Display names for recent entries whose path has no readable file name
    /// (Android `content://` document URIs). Keyed by the recent-file path.
    pub recent_file_names: std::collections::HashMap<String, String>,
    /// Main-window size remembered from the user's resize; the welcome screen
    /// uses a smaller fixed size instead.
    pub window_width: i32,
    pub window_height: i32,
    /// User-resizable pane widths in the main view, remembered across restarts.
    pub panel_widths: PanelWidths,
    /// KeePass SideBySide/Default placement; SecPivot defaults to the right.
    #[serde(deserialize_with = "deserialize_detail_pane_position")]
    pub detail_pane_position: String,
    /// Bottom-pane height is independent of the existing right-pane width.
    #[serde(deserialize_with = "deserialize_detail_pane_height")]
    pub detail_pane_height: i32,
    /// Toolbar control buttons show icons only (labels on hover tooltips).
    pub icon_only_buttons: bool,
    /// KeePass DisableSaveIfNotModified: a clean manual save remains available by default.
    pub disable_save_if_not_modified: bool,
    /// KeePass HideCloseDatabaseButton: hides only the single-database toolbar action.
    pub hide_close_database_button: bool,
    /// Collect lower-frequency toolbar actions in a shared More menu (legacy, kept for migration).
    pub toolbar_overflow_menu: bool,
    /// Per-item visibility for secondary actions (toolbar + window controls).
    /// `None` on old configs that predate the field — `normalize_config`
    /// derives the initial values from `toolbar_overflow_menu`.
    #[serde(default)]
    pub toolbar_items: Option<ToolbarItemVisibility>,
    /// Ordered ids for the right toolbar group; controls sort order.
    #[serde(default)]
    pub toolbar_order: Vec<String>,
    /// Ids after which a vertical divider is rendered on the toolbar.
    #[serde(default)]
    pub toolbar_separators: Vec<String>,
    /// Global ordered ids for all toolbar buttons (including left group and moreMenu).
    #[serde(default)]
    pub toolbar_full_order: Vec<String>,
    /// Per-button side assignment: "left" or "right".
    #[serde(default)]
    pub toolbar_sides: HashMap<String, String>,
    /// Global separators: ids after which a vertical divider is rendered.
    #[serde(default)]
    pub toolbar_full_separators: Vec<String>,
    /// Persisted one-shot marker; omitted by legacy configs and written after normalization.
    #[serde(default)]
    pub toolbar_divider_migration_done: bool,
    /// KeePass MainWindow.ToolBar.Show; fold business actions, retaining window/navigation chrome.
    #[serde(deserialize_with = "deserialize_toolbar_visibility")]
    pub show_toolbar: bool,
    /// Whether clicking an entry automatically shows the detail panel.
    #[serde(default = "default_true")]
    pub show_detail_on_select: bool,
    /// Type-to-search: typing a printable character that matches no shortcut
    /// focuses the main-window search box and seeds the character. Default on.
    #[serde(default = "default_true")]
    pub focus_search_on_type: bool,
    /// KeePass MainWindow.QuickFindExcludeExpired; default off.
    pub quick_find_exclude_expired: bool,
    /// KeePass quick-find focus preferences, all off by default.
    pub focus_results_after_quick_find: bool,
    pub minimize_after_opening_database: bool,
    pub start_minimized_and_locked: bool,
    pub focus_quick_find_on_restore: bool,
    pub focus_quick_find_on_untray: bool,
    pub quick_find_search_in_passwords: bool,
    pub quick_find_deref_data: bool,
    /// KeePass MainWindow.ShowEntriesOfSubGroups; ordinary browsing, default off.
    pub show_entries_of_sub_groups: bool,
    /// KeepPass-style subgroup separator line above each group's entries (default on).
    #[serde(default = "default_true")]
    pub show_group_separators: bool,
    /// Missing on old configs: migrate the previous separator flag once.
    #[serde(default)]
    pub list_grouping: Option<ListGroupingMode>,
    /// Stable-column counterpart of KeePass MainWindow.ListSorting.
    #[serde(default, deserialize_with = "deserialize_entry_list_sorting")]
    pub entry_list_sorting: EntryListSorting,
    /// Select an entry's parent in the tree without replacing the list view.
    pub entry_sel_group_sel: bool,
    /// Font color for the subgroup separator line (hex, empty = --text-muted).
    #[serde(default)]
    pub group_separator_color: String,
    /// Alternating row background in the entry table (KeePass
    /// `EntryListAlternatingBgColors`). Default off.
    #[serde(default)]
    pub alternating_row_colors: bool,
    /// Empty uses the theme; optional #RRGGBB / #RRGGBBAA custom zebra color.
    pub alternating_row_color: String,
    /// KeePass MainWindow.EntryListAutoResizeColumns; default off.
    pub entry_list_auto_resize_columns: bool,
    /// Draw connector lines in the group tree (KeePass `TreeViewShowLines`).
    #[serde(default)]
    pub group_tree_lines: bool,
    /// Show the full vault file path in the window title (KeePass
    /// `ShowFullPathInTitle`). Default off.
    #[serde(default)]
    pub show_full_path_in_title: bool,
    /// Clicking an entry URL copies it instead of opening the browser (KeePass
    /// `CopyUrlsInsteadOfOpening`). Default off.
    #[serde(default)]
    pub copy_urls_instead_of_opening: bool,
    /// Render the full entry-table column grid on narrow screens too.
    pub mobile_columns: bool,
    /// Legacy global auto-type hotkey from configs written before the
    /// `keyboard` section existed; migrated into `keyboard.auto_type_global`
    /// on load, never re-serialized.
    #[serde(default, skip_serializing)]
    pub global_auto_type_shortcut: String,
    /// Entry-table column layout (visible + px width per column id).
    pub entry_columns: Vec<EntryColumnState>,
    /// Named advanced-search queries.
    pub saved_searches: Vec<SavedSearch>,
    /// Mirrors KeePass LastUsedProfile without retaining search text/tags.
    pub last_used_search_options: LastUsedSearchOptions,
}

/// Resizable pane widths of the main view: group tree, detail panel, and the
/// URL column of the entry table.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanelWidths {
    pub group: i32,
    pub detail: i32,
    /// URL column; the floor is derived from the header text ("网址"
    /// 2 chars × 10px font + 10px) — keep in sync with the frontend clamp.
    pub url_col: i32,
}

impl Default for PanelWidths {
    fn default() -> Self {
        Self {
            group: 200,
            detail: 300,
            url_col: 200,
        }
    }
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            entry_list_show_deref_data: false,
            entry_list_show_deref_data_async: false,
            entry_list_show_deref_data_and_refs: true,
            language: "zh-CN".into(),
            theme: "dark".into(),
            theme_colors: ThemeColors::dark(),
            custom_presets: Vec::new(),
            custom_themes: Vec::new(),
            density: DensitySettings::default(),
            show_descriptions: true,
            optimize_for_screen_reader: false,
            show_db_open_unk_ver_dialog: true,
            show_cmd_uri_confirm_dialog: true,
            show_ref_p_plh_confirm_dialog: true,
            font_sizes: FontSizes::default(),
            data_editor_word_wrap: true,
            data_editor_font: DataEditorFont::default(),
            standard_font: DisplayFont::default(),
            password_font: DisplayFont::default(),
            window_effect: "off".into(),
            window_opacity: 100,
            always_on_top: false,
            minimize_after_auto_type: false,
            escape_action: "lock".into(),
            drop_to_back_after_clipboard_copy: false,
            minimize_after_clipboard_copy: false,
            tray_single_click_default: false,
            tray_gray_icon: false,
            tray_show_only_if_trayed: false,
            remember_last_database: true,
            auto_reload_changed_files: false,
            show_db_maintenance_results_dialog: true,
            show_import_status_dialog: false,
            show_adv_auto_type_commands: false,
            auto_type_ctx_flags: DEFAULT_AUTOTYPE_CTX_FLAGS,
            recent_files_max: RECENT_FILES_MAX as i32,
            recent_files: Vec::new(),
            recent_file_names: std::collections::HashMap::new(),
            window_width: 1100,
            window_height: 720,
            panel_widths: PanelWidths::default(),
            detail_pane_position: "right".into(),
            detail_pane_height: 220,
            icon_only_buttons: false,
            disable_save_if_not_modified: false,
            hide_close_database_button: true,
            mobile_columns: false,
            toolbar_overflow_menu: cfg!(any(target_os = "android", target_os = "ios")),
            toolbar_items: Some(ToolbarItemVisibility::default()),
            toolbar_order: default_toolbar_order(),
            toolbar_separators: default_toolbar_separators(),
            toolbar_full_order: default_toolbar_full_order(),
            toolbar_sides: default_toolbar_sides(),
            toolbar_full_separators: default_toolbar_full_separators(),
            toolbar_divider_migration_done: true,
            show_toolbar: true,
            show_detail_on_select: true,
            focus_search_on_type: true,
            quick_find_exclude_expired: false,
            focus_results_after_quick_find: false,
            minimize_after_opening_database: false,
            start_minimized_and_locked: false,
            focus_quick_find_on_restore: false,
            focus_quick_find_on_untray: false,
            quick_find_search_in_passwords: false,
            quick_find_deref_data: false,
            show_entries_of_sub_groups: false,
            show_group_separators: true,
            list_grouping: Some(ListGroupingMode::Auto),
            entry_list_sorting: EntryListSorting::default(),
            entry_sel_group_sel: true,
            group_separator_color: String::new(),
            alternating_row_colors: false,
            alternating_row_color: String::new(),
            entry_list_auto_resize_columns: false,
            group_tree_lines: false,
            show_full_path_in_title: false,
            copy_urls_instead_of_opening: false,
            global_auto_type_shortcut: String::new(),
            entry_columns: default_entry_columns(),
            saved_searches: Vec::new(),
            last_used_search_options: LastUsedSearchOptions::default(),
        }
    }
}

/// Keyboard section: the global auto-type hotkey plus app-window shortcuts
/// for common actions (save, lock, edit, …). Mirrors the frontend
/// `KeyboardSettings` in `src/lib/types/settings.ts`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyboardSettings {
    /// Global auto-type hotkey (accelerator syntax, e.g. "Ctrl+Shift+A").
    /// Empty means the hotkey is disabled.
    pub auto_type_global: String,
    /// Global password-only matching hotkey. Empty disables it.
    pub auto_type_password_global: String,
    /// Global hotkey for the entry currently selected in the main window.
    /// Empty disables it; it does not select by window-title heuristics.
    pub auto_type_selected_global: String,
    /// Global TCATO summon hotkey: opens the overlay for the entry uniquely
    /// matching the foreground window. Empty means the hotkey is disabled.
    pub tcato_summon_global: String,
    /// Global show-window hotkey: brings the main window to front (KeePass
    /// `HotKeyShowWindow`). Empty means the hotkey is disabled.
    #[serde(default)]
    pub show_window_global: String,
    /// KeePass HotKeyEntryMenu; empty disables the native workspace popup.
    pub entry_menu_global: String,
    /// App-window shortcuts: action id → accelerator. An absent key or empty
    /// value means the action is unbound.
    pub shortcuts: HashMap<String, String>,
}

fn deserialize_idle_seconds<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<u32, D::Error> {
    // JSON has one numeric domain in the renderer. Treat integral decimal /
    // exponent forms like Number.isInteger, including values beyond u64.
    Ok(serde_json::Value::deserialize(deserializer)?
        .as_f64()
        .filter(|value| value.is_finite() && value.fract() == 0.0 && *value >= 0.0)
        .map(|value| value.min(86_400.0) as u32)
        .unwrap_or(0))
}

fn deserialize_system_lock_bool<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<bool, D::Error> {
    Ok(serde_json::Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or(false))
}

fn deserialize_hiding_true<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<bool, D::Error> {
    Ok(serde_json::Value::deserialize(deserializer)?
        .as_bool()
        .unwrap_or(true))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SecuritySettings {
    pub auto_lock_minutes: i32,
    #[serde(deserialize_with = "deserialize_idle_seconds")]
    pub lock_after_global_seconds: u32,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub exit_instead_of_locking_after_time: bool,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub always_exit_instead_of_locking: bool,
    pub clipboard_clear_seconds: i32,
    /// KeePass ClipboardNoPersist: Windows history/cloud exclusion, default on.
    #[serde(default = "default_true", deserialize_with = "deserialize_hiding_true")]
    pub clipboard_no_persist: bool,
    /// KeePass viewer-ignore metadata for cooperating monitors, default on.
    #[serde(default = "default_true", deserialize_with = "deserialize_hiding_true")]
    pub use_clipboard_viewer_ignore_format: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    /// Lock the vault when the main window is hidden to the tray (KeePass
    /// Security option). Only meaningful while `minimize_to_tray` is on.
    #[serde(default)]
    pub lock_on_minimize_to_tray: bool,
    #[serde(default = "default_true")]
    pub clear_on_lock: bool,
    /// KeePass AceSecurity.ClipboardClearOnExit; independent of lock clearing.
    pub clipboard_clear_on_exit: bool,
    pub lock_after_action: bool,
    pub lock_on_focus_loss: bool,
    /// KeePass AceSecurity.LockOnWindowMinimize, distinct from tray hiding.
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub lock_on_window_minimize: bool,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub lock_on_session_switch: bool,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub lock_on_suspend: bool,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub lock_on_remote_control_change: bool,
    /// Default expiry for newly created entries, in days (0 = never expire).
    /// Mirrors the frontend `SecuritySettings.defaultExpireDays` and KeePass's
    /// "By default, new entries expire in the following number of days".
    #[serde(default)]
    pub default_expire_days: i32,
    /// Persist the database immediately after an entry edit/create is saved
    /// (KeePass Options → Advanced → Start and Exit). Default off.
    #[serde(default)]
    pub auto_save_after_edit: bool,
    /// KeePass AceCloseDb.AutoSave: save dirty databases before close, lock or
    /// exit. Default off; otherwise offer Save / Discard / Cancel.
    pub auto_save_on_close: bool,
    /// KeePass AceUI.RepeatPasswordOnlyWhenHidden. The renderer owns repetition;
    /// only this nonsecret preference is persisted. Default on.
    #[serde(default = "default_true")]
    pub repeat_password_only_when_hidden: bool,
    /// KeePass AceHiding; these booleans never contain credential values.
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub remember_hiding_passwords_main: bool,
    #[serde(deserialize_with = "deserialize_hiding_true")]
    pub hide_passwords_main: bool,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub separate_hiding_settings: bool,
    #[serde(deserialize_with = "deserialize_hiding_true")]
    pub hide_in_entry_window: bool,
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub unhide_empty_data: bool,
    /// KeePass AceHiding.UnhideButtonAlsoUnhidesSource, character picker only.
    #[serde(deserialize_with = "deserialize_system_lock_bool")]
    pub unhide_button_also_unhides_source: bool,
    /// KeePass AceSecurity.KeyTransformWeakWarning. Default on; the renderer
    /// warns before explicitly changing KDF costs or the master key.
    #[serde(default = "default_true")]
    pub key_transform_weak_warning: bool,
    /// KeePass AceSecurity.MasterKeyTries: submitted opens per credential prompt.
    /// No persistent lockout or counter is stored; the renderer owns the prompt.
    pub master_key_tries: i32,
    /// KeePass AceSecurity XML duration or UTC cutoff; empty disables the rule.
    pub master_key_expiry_rec: String,
    pub master_key_expiry_force: String,
    /// Minimize the main window after the workspace locks (KeePass
    /// `MinimizeAfterLocking`). Default on.
    #[serde(default = "default_true")]
    pub minimize_after_locking: bool,
    /// Flash the expired-entries reminder after opening a vault (KeePass
    /// `AceOpenDb.ShowExpiredEntries`). Default on.
    #[serde(default = "default_true")]
    pub show_expired_on_open: bool,
    /// Entries expiring within this many days count as "soon" in the
    /// open-reminder (KeePass `ExpirySoonDays`). Default 7; 0 disables the
    /// soon-part.
    #[serde(default)]
    pub expiry_soon_days: i32,
    pub remember_password: bool,
    /// Exclude the main window from screenshots/recordings while a vault is
    /// open (Windows `WDA_EXCLUDEFROMCAPTURE`). Default off — opt-in from the
    /// welcome page; see `shield.rs` for why `WDA_MONITOR` must not be used.
    pub screen_capture_guard: bool,
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            auto_lock_minutes: 5,
            lock_after_global_seconds: 0,
            exit_instead_of_locking_after_time: false,
            always_exit_instead_of_locking: false,
            clipboard_clear_seconds: 20,
            clipboard_no_persist: true,
            use_clipboard_viewer_ignore_format: true,
            minimize_to_tray: true,
            lock_on_minimize_to_tray: false,
            clear_on_lock: true,
            clipboard_clear_on_exit: true,
            lock_after_action: false,
            lock_on_focus_loss: false,
            lock_on_window_minimize: false,
            lock_on_session_switch: false,
            lock_on_suspend: false,
            lock_on_remote_control_change: false,
            default_expire_days: 0,
            auto_save_after_edit: false,
            auto_save_on_close: false,
            repeat_password_only_when_hidden: true,
            remember_hiding_passwords_main: false,
            hide_passwords_main: true,
            separate_hiding_settings: false,
            hide_in_entry_window: true,
            unhide_empty_data: false,
            unhide_button_also_unhides_source: false,
            key_transform_weak_warning: true,
            master_key_tries: 3,
            master_key_expiry_rec: String::new(),
            master_key_expiry_force: String::new(),
            minimize_after_locking: true,
            show_expired_on_open: true,
            expiry_soon_days: 7,
            remember_password: false,
            screen_capture_guard: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PasswordGeneratorSettings {
    /// Profile name; absent on the built-in default.
    pub name: Option<String>,
    pub length: i32,
    #[serde(default = "default_true")]
    pub include_upper: bool,
    #[serde(default = "default_true")]
    pub include_lower: bool,
    #[serde(default = "default_true")]
    pub include_digits: bool,
    #[serde(default = "default_true")]
    pub include_symbols: bool,
    pub exclude_similar: bool,
    pub exclude_ambiguous: bool,
    /// Replaces the built-in character classes entirely when non-empty.
    pub custom_charset: Option<String>,
    /// Characters removed from every pool.
    pub exclude_chars: Option<String>,
    /// Each character must appear at least once in the result.
    pub required_chars: Option<String>,
    /// KeePass-style pattern (`u`/`l`/`d`/`s`/`a`, other chars literal).
    pub pattern: Option<String>,
}

impl Default for PasswordGeneratorSettings {
    fn default() -> Self {
        Self {
            name: None,
            length: 20,
            include_upper: true,
            include_lower: true,
            include_digits: true,
            include_symbols: true,
            exclude_similar: false,
            exclude_ambiguous: false,
            custom_charset: None,
            exclude_chars: None,
            required_chars: None,
            pattern: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DatabaseDefaults {
    pub duplication: EntryDuplicationSettings,
    /// KeePass Defaults.RecycleBinCollapse; only applied when a bin is created.
    pub recycle_bin_collapse: bool,
    pub kdf: String,
    pub cipher: String,
    pub compression: String,
    pub generator: PasswordGeneratorSettings,
    /// Named generator profiles selectable for new entries.
    pub generator_profiles: Vec<PasswordGeneratorSettings>,
    /// File extension used as the default in "另存为" and as the fallback
    /// extension when a backup target has none. Stored without the leading dot.
    pub file_extension: String,
    /// KeePass Defaults.FileSaveAsDirectory; database picker hint only.
    #[serde(deserialize_with = "deserialize_database_save_directory")]
    pub file_save_as_directory: String,
    /// KeePass Defaults.ExportPostOpen; never inferred from export format.
    pub export_post_open: bool,
    /// KeePass Defaults.ExportPostShow; local desktop paths only.
    pub export_post_show: bool,
    /// KeePass Defaults.ExportParentGroups; scoped XML hierarchy only.
    pub export_parent_groups: bool,
    /// KeePass Defaults.ExportMasterKeySpec; choose a separate encrypted output key.
    pub export_master_key_spec: bool,
}

impl Default for DatabaseDefaults {
    fn default() -> Self {
        Self {
            recycle_bin_collapse: false,
            duplication: EntryDuplicationSettings::default(),
            kdf: "Argon2id".into(),
            cipher: "Aes256".into(),
            compression: "Gzip".into(),
            generator: PasswordGeneratorSettings::default(),
            generator_profiles: Vec::new(),
            file_extension: "kdbx".into(),
            file_save_as_directory: String::new(),
            export_post_open: false,
            export_post_show: false,
            export_parent_groups: false,
            export_master_key_spec: false,
        }
    }
}

/// KeePass Defaults.Duplication, including defaults for old configurations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct EntryDuplicationSettings {
    pub extend_title: bool,
    pub create_field_references: bool,
    pub copy_history: bool,
}

impl Default for EntryDuplicationSettings {
    fn default() -> Self {
        Self {
            extend_title: true,
            create_field_references: false,
            copy_history: true,
        }
    }
}

/// Favicon download behavior ("Download Favicons"). Mirrors the frontend
/// `FaviconSettings` in `src/lib/types/settings.ts`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaviconSettings {
    /// How many distinct hosts may be fetched at once. 8 is a safe default:
    /// parallel enough to be fast, low enough not to overwhelm the system
    /// proxy (clash-verge & co.) with hundreds of simultaneous tunnels.
    pub concurrency: i32,
    /// Persist the database immediately after applying downloaded icons.
    /// Off by default: icons are applied to the open session and the vault
    /// is left dirty for a manual save, so downloads never write the disk
    /// behind the user's back.
    pub auto_save: bool,
}

impl Default for FaviconSettings {
    fn default() -> Self {
        Self {
            concurrency: 8,
            auto_save: false,
        }
    }
}

/// KeePass `AceIntegration` proxy settings (`ProxyType`, `ProxyAddress`,
/// `ProxyPort`, `ProxyAuthType`, `ProxyUserName`, `ProxyPassword`).
/// `mode` is `none`, `system` (default) or `manual`; `auth_type` is `none`,
/// `default`, `manual` or `auto` (default, resolved like KeePass's upgrade
/// state). `password` is protected at rest and never crosses IPC.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProxySettings {
    pub mode: String,
    pub address: String,
    pub port: String,
    pub auth_type: String,
    pub user_name: String,
    pub password: String,
}

impl Default for ProxySettings {
    fn default() -> Self {
        Self {
            mode: "system".into(),
            address: String::new(),
            port: String::new(),
            auth_type: "auto".into(),
            user_name: String::new(),
            password: String::new(),
        }
    }
}

/// One remote configuration. `kind` discriminates the only valid shape:
/// S3 uses region/bucket, while WebDAV uses endpoint + Basic-auth credentials.
/// WebDAV normalization clears region/bucket so one profile never carries two
/// transports' effective configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemoteSettings {
    pub kind: String,
    pub endpoint: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub region: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
    /// Optional key prefix (folder) used by the remote file browser.
    pub prefix: String,
    /// Number of timestamped `.bak` backups kept beside the local copy;
    /// 0 disables backups.
    pub backup_count: i32,
    /// Backup file name template. Placeholders: `{name}` (file stem),
    /// `{timestamp}` (`YYYYMMDDHHmmssSSS`), `{ext}` (original extension).
    pub backup_template: String,
}

impl Default for RemoteSettings {
    fn default() -> Self {
        Self {
            kind: "s3".into(),
            endpoint: "https://s3.amazonaws.com".into(),
            region: "us-east-1".into(),
            bucket: String::new(),
            access_key: String::new(),
            secret_key: String::new(),
            prefix: String::new(),
            backup_count: 3,
            backup_template: DEFAULT_BACKUP_TEMPLATE.into(),
        }
    }
}

impl RemoteSettings {
    pub fn webdav_default() -> Self {
        Self {
            kind: "webdav".into(),
            endpoint: String::new(),
            region: String::new(),
            bucket: String::new(),
            access_key: String::new(),
            secret_key: String::new(),
            prefix: String::new(),
            backup_count: 3,
            backup_template: DEFAULT_BACKUP_TEMPLATE.into(),
        }
    }
}

/// One named remote configuration. Names are unique within a transport, so
/// `s3/config_1` and `webdav/config_1` are distinct canonical paths. The same
/// path is used for command resolution and local mirror directory hierarchy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemoteProfile {
    pub name: String,
    pub settings: RemoteSettings,
}

impl Default for RemoteProfile {
    fn default() -> Self {
        Self {
            name: "config_1".into(),
            settings: RemoteSettings::default(),
        }
    }
}

impl RemoteProfile {
    pub fn webdav_default() -> Self {
        Self {
            name: "config_1".into(),
            settings: RemoteSettings::webdav_default(),
        }
    }

    pub fn path(&self) -> String {
        format!("{}/{}", self.settings.kind, self.name)
    }
}

/// KeePassHttp browser bridge. The loopback server only runs while `enabled`
/// is true; association keys are session-held (never persisted) and wiped on
/// vault lock, so the bridge serves nothing while locked.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BridgeSettings {
    pub enabled: bool,
}

/// KeePassRPC (Kee 4.x) bridge. The loopback server only runs while
/// `enabled`; SRP keys are session-held (never persisted). When
/// `keep_session_after_lock` is set (default), locking the vault keeps the
/// SRP session keys in memory so a freshly unlocked vault is reused by the
/// Kee extension without a new side-channel password — matching the official
/// KeePassRPC behavior. The loopback server serves nothing sensitive while
/// locked regardless (data requests still answer "locked").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RpcSettings {
    pub enabled: bool,
    /// Keep SRP session keys across a vault lock so the extension reconnects
    /// without re-authorizing (official KeePassRPC behavior).
    #[serde(default = "default_true")]
    pub keep_session_after_lock: bool,
    /// Match the Domain tier by registrable domain (PSL) instead of strict
    /// host/subdomain. `false` (default) keeps SecPivot's strict behavior;
    /// `true` mirrors KeePassRPC, so `account.aliyun.com` and
    /// `passport.aliyun.com` both match an entry filed under `aliyun.com`.
    #[serde(default)]
    pub match_by_registrable_domain: bool,
    /// Lifetime of the SRP session keys in seconds, counted from the most
    /// recent vault unlock (every unlock resets the countdown). `0` (default)
    /// keeps them until the app exits or the user closes the database. When
    /// the timeout lapses the keys are wiped and the Kee extension must
    /// re-authorize with a fresh side-channel password.
    #[serde(default)]
    pub session_timeout_secs: u64,
}

impl Default for RpcSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            keep_session_after_lock: true,
            match_by_registrable_domain: false,
            session_timeout_secs: 0,
        }
    }
}

fn default_true() -> bool {
    true
}

/// Default for toolbar items that are shown on desktop but hidden on mobile.
/// Mirrors `ToolbarItemVisibility::default`'s `base` flag.
fn default_toolbar_base() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios"))
}

/// One KeePass `AceUrlSchemeOverride`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UrlSchemeOverride {
    pub enabled: bool,
    /// URI scheme without the trailing `:` (e.g. `http`, `ssh`, `kdbx`).
    pub scheme: String,
    /// Target URL or `cmd://` command line; supports KeePass placeholders.
    pub url_override: String,
}

impl Default for UrlSchemeOverride {
    fn default() -> Self {
        Self {
            enabled: true,
            scheme: String::new(),
            url_override: String::new(),
        }
    }
}

/// One built-in override: a unique bit flag, scheme, and command template.
/// Mirrors KeePass `AceUrlSchemeOverrides` (27 entries; all disabled by
/// default since KeePass 2.54, with `ssh`→PuTTY being the historical default
/// that is now opt-in).
#[derive(Debug, Clone, Copy)]
pub struct BuiltInOverride {
    pub flag: u64,
    pub scheme: &'static str,
    pub url_override: &'static str,
}

/// The official KeePass built-in override table, in source order. Bit flags
/// are stable (persisted in `builtInOverridesEnabled`), so entries are never
/// reordered or renumbered. Source: KeePass 2.x `AceIntegration.cs`.
pub const BUILT_IN_URL_OVERRIDES: &[BuiltInOverride] = &[
    BuiltInOverride {
        flag: 0x4000,
        scheme: "http",
        url_override: "cmd://{EDGE} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x8000,
        scheme: "https",
        url_override: "cmd://{EDGE} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x2000000,
        scheme: "http",
        url_override: "cmd://{EDGE} --inprivate \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x4000000,
        scheme: "https",
        url_override: "cmd://{EDGE} --inprivate \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x8,
        scheme: "http",
        url_override: "cmd://{FIREFOX} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x10,
        scheme: "https",
        url_override: "cmd://{FIREFOX} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x100000,
        scheme: "http",
        url_override: "cmd://{FIREFOX} -private-window \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x200000,
        scheme: "https",
        url_override: "cmd://{FIREFOX} -private-window \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x20,
        scheme: "chrome",
        url_override: "cmd://{FIREFOX} -chrome \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x100,
        scheme: "http",
        url_override: "cmd://{GOOGLECHROME} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x200,
        scheme: "https",
        url_override: "cmd://{GOOGLECHROME} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x40000,
        scheme: "http",
        url_override: "cmd://{GOOGLECHROME} --incognito \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x80000,
        scheme: "https",
        url_override: "cmd://{GOOGLECHROME} --incognito \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x2,
        scheme: "http",
        url_override: "cmd://{INTERNETEXPLORER} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x4,
        scheme: "https",
        url_override: "cmd://{INTERNETEXPLORER} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x10000,
        scheme: "http",
        url_override: "cmd://{INTERNETEXPLORER} -private \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x20000,
        scheme: "https",
        url_override: "cmd://{INTERNETEXPLORER} -private \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x40,
        scheme: "http",
        url_override: "cmd://{OPERA} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x80,
        scheme: "https",
        url_override: "cmd://{OPERA} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x400000,
        scheme: "http",
        url_override: "cmd://{OPERA} --private \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x800000,
        scheme: "https",
        url_override: "cmd://{OPERA} --private \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x400,
        scheme: "http",
        url_override: "cmd://{SAFARI} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x800,
        scheme: "https",
        url_override: "cmd://{SAFARI} \"{BASE}\"",
    },
    BuiltInOverride {
        flag: 0x1000,
        scheme: "kdbx",
        url_override:
            "cmd://\"{APPDIR}\\SecPivot.exe\" \"{BASE:RMVSCM}\" -pw-enc:\"{PASSWORD_ENC}\"",
    },
    BuiltInOverride {
        flag: 0x2000,
        scheme: "kdbx",
        url_override:
            "cmd://mono \"{APPDIR}/SecPivot.exe\" \"{BASE:RMVSCM}\" -pw-enc:\"{PASSWORD_ENC}\"",
    },
    BuiltInOverride {
        flag: 0x1000000,
        scheme: "ssh",
        url_override: "cmd://SSH.exe -l \"{USERNAME}\" {BASE:RMVSCM}",
    },
    BuiltInOverride {
        flag: 0x1,
        scheme: "ssh",
        url_override: "cmd://PuTTY.exe -ssh {USERNAME}@{BASE:RMVSCM}",
    },
];

fn default_autotype_inter_key_delay() -> i32 {
    -1
}

fn deserialize_autotype_inter_key_delay<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<i32, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(if let Some(value) = value.as_i64() {
        value.clamp(-1, i64::from(i32::MAX)) as i32
    } else if let Some(value) = value.as_u64() {
        value.min(i32::MAX as u64) as i32
    } else if let Some(value) = value
        .as_f64()
        .filter(|value| value.is_finite() && value.fract() == 0.0)
    {
        value.clamp(-1.0, f64::from(i32::MAX)) as i32
    } else {
        -1
    })
}

/// KeePass `AceIntegration` global template and scheme overrides.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IntegrationSettings {
    /// KeePass CheckCtrlAltA: the Polish AltGr+A warning, not registration probing.
    pub check_hot_keys: bool,
    pub auto_type_matching: AutoTypeMatchingSettings,
    pub auto_type_safety: AutoTypeSafetySettings,
    /// Global -1 selects the official 35ms default; zero selects 1ms.
    #[serde(
        default = "default_autotype_inter_key_delay",
        deserialize_with = "deserialize_autotype_inter_key_delay"
    )]
    pub auto_type_inter_key_delay: i32,
    /// KeePass sender-thread adjustment; target key mapping stays independent.
    #[serde(default = "default_true")]
    pub auto_type_adjust_keyboard_layout: bool,
    /// KeePass drive-root keyfile suggestions, without reading key contents.
    #[serde(default = "default_true")]
    pub search_key_files: bool,
    /// Removable roots are opt-in; ignored when search_key_files is false.
    pub search_key_files_on_removable_media: bool,
    /// KeePass `UrlOverrideEnabled` (default on): enables only the global template.
    #[serde(default = "default_true")]
    pub url_override_enabled: bool,
    /// Single global template; preserve command spacing exactly on save/load.
    pub url_override: String,
    /// Bitmask over [`BUILT_IN_URL_OVERRIDES`] flags; `0` = none enabled.
    pub built_in_overrides_enabled: u64,
    /// User overrides, evaluated after enabled built-ins; first match wins.
    pub custom_overrides: Vec<UrlSchemeOverride>,
    /// KeePass `AceIntegration` proxy configuration shared by outbound HTTP.
    pub proxy: ProxySettings,
}

impl Default for IntegrationSettings {
    fn default() -> Self {
        Self {
            auto_type_matching: AutoTypeMatchingSettings::default(),
            auto_type_safety: AutoTypeSafetySettings::default(),
            auto_type_inter_key_delay: -1,
            auto_type_adjust_keyboard_layout: true,
            check_hot_keys: true,
            search_key_files: true,
            search_key_files_on_removable_media: false,
            url_override_enabled: true,
            url_override: String::new(),
            built_in_overrides_enabled: 0,
            custom_overrides: Vec::new(),
            proxy: ProxySettings::default(),
        }
    }
}

/// KeePass AceIntegration automatic window matching preferences.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoTypeMatchingSettings {
    pub match_title: bool,
    pub match_url: bool,
    pub match_host: bool,
    pub match_tags: bool,
    pub normalize_dashes: bool,
    pub allow_expired: bool,
    pub always_show_selection: bool,
}

impl Default for AutoTypeMatchingSettings {
    fn default() -> Self {
        Self {
            match_title: true,
            match_url: false,
            match_host: false,
            match_tags: false,
            normalize_dashes: true,
            allow_expired: false,
            always_show_selection: false,
        }
    }
}

/// KeePass input execution controls; official defaults are false/empty.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoTypeSafetySettings {
    pub allow_interleaved: bool,
    pub cancel_on_window_change: bool,
    pub cancel_on_title_change: bool,
    pub abort_on_windows: Vec<String>,
}

impl AutoTypeSafetySettings {
    pub fn validate_abort_windows(&self) -> Result<Vec<String>, String> {
        if self.abort_on_windows.len() > 128 {
            return Err("AUTOTYPE_FILTER_LIMIT".into());
        }
        let mut filters = Vec::new();
        for (index, pattern) in self.abort_on_windows.iter().enumerate() {
            let pattern = pattern.trim();
            if pattern.is_empty() {
                continue;
            }
            let invalid = pattern.len() > 4096 || pattern.contains(['\r', '\n', '\0']);
            let regex_invalid =
                if pattern.len() > 4 && pattern.starts_with("//") && pattern.ends_with("//") {
                    let regex = &pattern[2..pattern.len() - 2];
                    regex.len() > 256
                        || regex::RegexBuilder::new(regex)
                            .case_insensitive(true)
                            .size_limit(100_000)
                            .build()
                            .is_err()
                } else {
                    false
                };
            if invalid || regex_invalid {
                return Err(format!("AUTOTYPE_FILTER_INVALID:{}", index + 1));
            }
            if !filters.iter().any(|existing| existing == pattern) {
                filters.push(pattern.to_owned());
            }
        }
        Ok(filters)
    }
}

/// KeePass AceLogging.Enabled, off in normal configurations.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LoggingSettings {
    pub enabled: bool,
}

/// Optional encrypted backups of the previous local file before an overwrite.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LocalBackupSettings {
    pub enabled: bool,
    pub count: i32,
    pub template: String,
}

impl Default for LocalBackupSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            count: 3,
            template: DEFAULT_BACKUP_TEMPLATE.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default)]
    pub local_backup: LocalBackupSettings,
    #[serde(default)]
    pub logging: LoggingSettings,
    #[serde(default)]
    pub general: GeneralSettings,
    #[serde(default)]
    pub security: SecuritySettings,
    #[serde(default)]
    pub database: DatabaseDefaults,
    #[serde(default)]
    pub integration: IntegrationSettings,
    /// S3 and WebDAV profiles. Each profile path is `<kind>/<name>`.
    #[serde(default)]
    pub remote_profiles: Vec<RemoteProfile>,
    #[serde(default)]
    pub active_remote: String,
    #[serde(default)]
    pub bridge: BridgeSettings,
    #[serde(default)]
    pub rpc: RpcSettings,
    #[serde(default)]
    pub keyboard: KeyboardSettings,
    #[serde(default)]
    pub favicon: FaviconSettings,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            logging: LoggingSettings::default(),
            local_backup: LocalBackupSettings::default(),
            general: GeneralSettings::default(),
            security: SecuritySettings::default(),
            database: DatabaseDefaults::default(),
            integration: IntegrationSettings::default(),
            remote_profiles: vec![RemoteProfile::default(), RemoteProfile::webdav_default()],
            active_remote: "s3/config_1".into(),
            bridge: BridgeSettings::default(),
            rpc: RpcSettings::default(),
            keyboard: KeyboardSettings::default(),
            favicon: FaviconSettings::default(),
        }
    }
}

fn clamp_i32(value: i32, min: i32, max: i32, fallback: i32) -> i32 {
    if value < min || value > max {
        fallback
    } else {
        value
    }
}

/// Clamp every column's width to 30..=400 px ("title" keeps its `0` auto
/// sentinel) and dedup by id (first occurrence wins, mirroring the frontend
/// `normalizeEntryColumns`), so a duplicated array cannot persist a file that
/// disagrees with what the UI renders. Boundary-clamps (not fallback) to stay
/// idempotent with the frontend `clampInt` in `normalizeEntryColumns`.
fn normalize_entry_columns(columns: Vec<EntryColumnState>) -> Vec<EntryColumnState> {
    let mut seen = std::collections::HashSet::new();
    columns
        .into_iter()
        .filter(|c| seen.insert(c.id.clone()))
        .map(|mut c| {
            if c.id == "title" && c.width == 0 {
                return c;
            }
            c.width = c.width.clamp(30, 400);
            c
        })
        .collect()
}

/// Normalize user URL overrides: drop entries with no scheme or empty target,
/// trim/collapse the scheme, dedup by (scheme, target), and cap the list so a
/// hand-edited config cannot grow the table unbounded.
fn normalize_url_overrides(overrides: Vec<UrlSchemeOverride>) -> Vec<UrlSchemeOverride> {
    let mut seen: HashSet<(String, String)> = HashSet::new();
    overrides
        .into_iter()
        .filter_map(|mut o| {
            o.scheme = o.scheme.trim().trim_end_matches(':').to_ascii_lowercase();
            o.url_override = o.url_override.trim().to_owned();
            if o.scheme.is_empty()
                || o.url_override.is_empty()
                || !o
                    .scheme
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.')
            {
                return None;
            }
            let key = (o.scheme.clone(), o.url_override.clone());
            seen.insert(key).then_some(o)
        })
        .take(256)
        .collect()
}

fn normalize_toolbar_order(order: Vec<String>) -> Vec<String> {
    let defaults = default_toolbar_order();
    let allowed: HashSet<String> = defaults.iter().cloned().collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in order {
        if !allowed.contains(&id) {
            continue;
        }
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    if out.is_empty() {
        return defaults;
    }
    for id in defaults {
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    out
}
fn normalize_toolbar_separators(separators: Vec<String>, order: &[String]) -> Vec<String> {
    let order_set: HashSet<String> = order.iter().cloned().collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in separators {
        if !order_set.contains(&id) {
            continue;
        }
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    out
}
fn normalize_toolbar_full_order(order: Vec<String>) -> Vec<String> {
    let defaults = default_toolbar_full_order();
    let allowed: HashSet<String> = defaults.iter().cloned().collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in order {
        if !allowed.contains(&id) {
            continue;
        }
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    if out.is_empty() {
        return defaults;
    }
    for id in defaults {
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    out
}
fn normalize_toolbar_full_separators(separators: Vec<String>, order: &[String]) -> Vec<String> {
    let order_set: HashSet<String> = order.iter().cloned().collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in separators {
        if !order_set.contains(&id) {
            continue;
        }
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    out
}
fn normalize_toolbar_sides(
    mut sides: HashMap<String, String>,
    order: &[String],
) -> HashMap<String, String> {
    let defaults = default_toolbar_sides();
    for id in order {
        let v = sides.get(id).map(|s| s.as_str());
        if v != Some("left") && v != Some("right") {
            if let Some(def) = defaults.get(id) {
                sides.insert(id.clone(), def.clone());
            }
        } else if let Some(val) = v {
            if val != "left" && val != "right" {
                if let Some(def) = defaults.get(id) {
                    sides.insert(id.clone(), def.clone());
                }
            }
        }
    }
    for (k, v) in defaults {
        sides.entry(k).or_insert(v);
    }
    // sanitize values
    for (_, val) in sides.iter_mut() {
        if val.as_str() != "left" && val.as_str() != "right" {
            *val = "right".into();
        }
    }
    sides
}

fn normalize_custom_themes(
    themes: Vec<CustomTheme>,
    presets: Vec<ThemeColors>,
) -> Vec<CustomTheme> {
    if !themes.is_empty() {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for mut t in themes {
            let base = t.name.trim().to_string();
            let base = if base.is_empty() {
                format!("自定义 {}", out.len() + 1)
            } else {
                base
            };
            let mut name = base.clone();
            let mut n = 2;
            while !seen.insert(name.clone()) {
                name = format!("{} {}", base, n);
                n += 1;
            }
            t.name = name;
            t.colors = normalize_colors(t.colors);
            out.push(t);
        }
        return out;
    }
    if !presets.is_empty() {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for (idx, preset) in presets.into_iter().enumerate() {
            let colors = normalize_colors(preset);
            let base = format!("自定义 {}", idx + 1);
            let mut name = base.clone();
            let mut n = 2;
            while !seen.insert(name.clone()) {
                name = format!("{} {}", base, n);
                n += 1;
            }
            out.push(CustomTheme { name, colors });
        }
        return out;
    }
    Vec::new()
}

fn valid_hex(value: &str, fallback: &str) -> String {
    // An empty string is kept as-is so cleared custom-color inputs stay clear
    // while the user types a replacement (mirrors `validHex` in settings.ts);
    // only non-empty invalid values fall back.
    if value.is_empty() {
        return value.to_owned();
    }
    let bytes = value.as_bytes();
    let valid_len = bytes.len() == 7 || bytes.len() == 9;
    if valid_len && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
        value.to_owned()
    } else {
        fallback.to_owned()
    }
}

fn normalize_colors(mut colors: ThemeColors) -> ThemeColors {
    let defaults = ThemeColors::dark();
    colors.bg = valid_hex(&colors.bg, &defaults.bg);
    colors.settings_bg = valid_hex(&colors.settings_bg, &defaults.settings_bg);
    colors.accent = valid_hex(&colors.accent, &defaults.accent);
    colors.text_primary = valid_hex(&colors.text_primary, &defaults.text_primary);
    colors.text_muted = valid_hex(&colors.text_muted, &defaults.text_muted);
    colors.border = valid_hex(&colors.border, &defaults.border);
    colors.card_bg = valid_hex(&colors.card_bg, &defaults.card_bg);
    colors.surface_bg = valid_hex(&colors.surface_bg, &defaults.surface_bg);
    colors.status_bar_bg = valid_hex(&colors.status_bar_bg, &defaults.status_bar_bg);
    colors.hover_bg = valid_hex(&colors.hover_bg, &defaults.hover_bg);
    colors.input_bg = valid_hex(&colors.input_bg, &defaults.input_bg);
    colors.text_secondary = valid_hex(&colors.text_secondary, &defaults.text_secondary);
    colors.text_faint = valid_hex(&colors.text_faint, &defaults.text_faint);
    colors.placeholder_color = valid_hex(&colors.placeholder_color, &defaults.placeholder_color);
    colors.border_subtle = valid_hex(&colors.border_subtle, &defaults.border_subtle);
    colors.selection_color = valid_hex(&colors.selection_color, &defaults.selection_color);
    colors.link_color = valid_hex(&colors.link_color, &defaults.link_color);
    colors.success_color = valid_hex(&colors.success_color, &defaults.success_color);
    colors.danger_color = valid_hex(&colors.danger_color, &defaults.danger_color);
    colors.warning_color = valid_hex(&colors.warning_color, &defaults.warning_color);
    colors.scrollbar_color = valid_hex(&colors.scrollbar_color, &defaults.scrollbar_color);
    colors
}

fn valid_search_field(field: &str) -> bool {
    matches!(
        field,
        "all"
            | "title"
            | "username"
            | "url"
            | "notes"
            | "tags"
            | "custom"
            | "uuid"
            | "groupName"
            | "groupPath"
            | "fieldNames"
            | "password"
    )
}

fn normalize_search_fields(fields: &mut Option<Vec<String>>) {
    if let Some(fields) = fields {
        let mut seen = HashSet::new();
        fields.retain(|field| {
            field != "all" && valid_search_field(field) && seen.insert(field.clone())
        });
    }
}

/// Keeps saved-search names non-empty and unique (mirrors
/// `normalizeSavedSearches` in `src/lib/services/settings.ts`).
fn normalize_saved_searches(searches: Vec<SavedSearch>) -> Vec<SavedSearch> {
    let mut seen = HashSet::new();
    searches
        .into_iter()
        .map(|mut saved| {
            let base = saved.name.trim();
            let base = if base.is_empty() {
                "未命名搜索"
            } else {
                base
            };
            let mut name = base.to_owned();
            let mut suffix = 2;
            while !seen.insert(name.clone()) {
                name = format!("{base} {suffix}");
                suffix += 1;
            }
            saved.name = name;
            if !valid_search_field(&saved.query.field) {
                saved.query.field = "all".into();
            }
            normalize_search_fields(&mut saved.query.fields);
            saved
        })
        .collect()
}

/// Keep generator-profile names non-empty and unique, and clamp lengths to
/// the same 8..=128 boundary used by the frontend normalizer.
fn normalize_generator_profiles(
    profiles: Vec<PasswordGeneratorSettings>,
) -> Vec<PasswordGeneratorSettings> {
    let mut seen = HashSet::new();
    profiles
        .into_iter()
        .enumerate()
        .map(|(index, mut profile)| {
            let fallback = format!("配置 {}", index + 1);
            let base = profile
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or(&fallback)
                .to_owned();
            let mut name = base.clone();
            let mut suffix = 2;
            while !seen.insert(name.clone()) {
                name = format!("{base} {suffix}");
                suffix += 1;
            }
            profile.name = Some(name);
            profile.length = profile.length.clamp(8, 128);
            profile
        })
        .collect()
}

/// Apply the same range/default rules as the frontend normalizer.
pub fn normalize_config(mut config: AppConfig) -> AppConfig {
    config.general.entry_list_sorting =
        normalize_entry_list_sorting(config.general.entry_list_sorting);
    config.integration.auto_type_inter_key_delay =
        config.integration.auto_type_inter_key_delay.max(-1);
    let grouping =
        config
            .general
            .list_grouping
            .unwrap_or(if config.general.show_group_separators {
                ListGroupingMode::Auto
            } else {
                ListGroupingMode::Off
            });
    config.general.list_grouping = Some(grouping);
    config.general.show_group_separators = grouping != ListGroupingMode::Off;
    config.general.auto_type_ctx_flags =
        normalize_autotype_ctx_flags(config.general.auto_type_ctx_flags);
    config.local_backup.count = config.local_backup.count.clamp(1, 50);
    config.local_backup.template = config.local_backup.template.trim().to_owned();
    if config.local_backup.template.is_empty() {
        config.local_backup.template = DEFAULT_BACKUP_TEMPLATE.into();
    }
    config.general.language =
        if config.general.language == "en" || config.general.language == "zh-CN" {
            config.general.language
        } else {
            "zh-CN".into()
        };
    config.general.theme = match config.general.theme.as_str() {
        "dark" | "light" | "liquid-dark" | "liquid-light" | "custom" => config.general.theme,
        _ => "dark".into(),
    };
    config.general.window_effect = match config.general.window_effect.as_str() {
        "off" | "acrylic" | "mica" => config.general.window_effect,
        _ => "off".into(),
    };
    config.general.escape_action = match config.general.escape_action.as_str() {
        "none" | "lock" | "minimize" | "minimizeToTray" | "exit" => config.general.escape_action,
        _ => "lock".into(),
    };
    config.general.theme_colors = normalize_colors(config.general.theme_colors);
    for preset in &mut config.general.custom_presets {
        *preset = normalize_colors(std::mem::take(preset));
    }
    config.general.font_sizes.base = clamp_i32(config.general.font_sizes.base, 11, 20, 14);
    for font in [
        &mut config.general.standard_font,
        &mut config.general.password_font,
    ] {
        if !matches!(
            font.family.as_str(),
            "default" | "mono" | "sans" | "serif" | "custom"
        ) {
            font.family = "default".into();
        }
        font.custom_family = normalize_local_font_family(&font.custom_family);
        normalize_font_size(&mut font.size, &mut font.size_unit, 20.0);
    }
    config.general.data_editor_font.family = match config.general.data_editor_font.family.as_str() {
        "default" | "mono" | "sans" | "serif" | "custom" => config.general.data_editor_font.family,
        _ => "default".into(),
    };
    config.general.data_editor_font.custom_family =
        normalize_local_font_family(&config.general.data_editor_font.custom_family);
    normalize_font_size(
        &mut config.general.data_editor_font.size,
        &mut config.general.data_editor_font.size_unit,
        32.0,
    );
    config.general.font_sizes.secondary = clamp_i32(config.general.font_sizes.secondary, 9, 16, 11);
    config.general.font_sizes.card_title =
        clamp_i32(config.general.font_sizes.card_title, 11, 18, 13);
    config.general.font_sizes.card_preview =
        clamp_i32(config.general.font_sizes.card_preview, 9, 16, 11);
    config.general.window_opacity = clamp_i32(config.general.window_opacity, 40, 100, 100);
    config.general.window_width = clamp_i32(config.general.window_width, 560, 2560, 1100);
    config.general.window_height = clamp_i32(config.general.window_height, 420, 1600, 720);
    config.general.panel_widths.group = clamp_i32(config.general.panel_widths.group, 140, 320, 200);
    config.general.panel_widths.detail =
        clamp_i32(config.general.panel_widths.detail, 260, 640, 300);
    config.general.panel_widths.url_col =
        clamp_i32(config.general.panel_widths.url_col, 30, 400, 200);
    if !matches!(
        config.general.detail_pane_position.as_str(),
        "right" | "bottom"
    ) {
        config.general.detail_pane_position = "right".into();
    }
    config.general.detail_pane_height = clamp_i32(config.general.detail_pane_height, 120, 480, 220);
    config.general.density.entry_row_height =
        clamp_i32(config.general.density.entry_row_height, 24, 72, 30);
    config.general.density.group_gap = clamp_i32(config.general.density.group_gap, 0, 16, 2);
    config.general.density.group_padding_y =
        clamp_i32(config.general.density.group_padding_y, 0, 16, 3);
    config.general.density.group_indent = clamp_i32(config.general.density.group_indent, 4, 32, 12);
    config.general.density.group_radius = clamp_i32(config.general.density.group_radius, 0, 12, 6);

    config.general.entry_columns = normalize_entry_columns(config.general.entry_columns);
    config.general.saved_searches = normalize_saved_searches(config.general.saved_searches);
    if !valid_search_field(&config.general.last_used_search_options.field) {
        config.general.last_used_search_options.field = "all".into();
    }
    normalize_search_fields(&mut config.general.last_used_search_options.fields);
    config.general.group_separator_color = valid_hex(&config.general.group_separator_color, "");
    config.general.alternating_row_color = valid_hex(&config.general.alternating_row_color, "");

    let all_builtin_flags: u64 = BUILT_IN_URL_OVERRIDES.iter().map(|o| o.flag).sum();
    config.integration.built_in_overrides_enabled &= all_builtin_flags;
    config.integration.custom_overrides =
        normalize_url_overrides(std::mem::take(&mut config.integration.custom_overrides));
    normalize_proxy_settings(&mut config.integration.proxy);

    let recent = std::mem::take(&mut config.general.recent_files);
    config.general.recent_files_max = clamp_i32(
        config.general.recent_files_max,
        0,
        100,
        RECENT_FILES_MAX as i32,
    );
    let mut seen = std::collections::HashSet::new();
    config.general.recent_files = recent
        .into_iter()
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty() && seen.insert(p.clone()))
        .take(config.general.recent_files_max as usize)
        .collect();

    let recent_set: std::collections::HashSet<String> =
        config.general.recent_files.iter().cloned().collect();
    config.general.recent_file_names = std::mem::take(&mut config.general.recent_file_names)
        .into_iter()
        .filter_map(|(path, name)| {
            let name = name.trim();
            if !recent_set.contains(&path) || name.is_empty() {
                return None;
            }
            Some((path, name.chars().take(120).collect()))
        })
        .collect();

    config.security.auto_lock_minutes = clamp_i32(config.security.auto_lock_minutes, 0, 240, 5);
    config.security.lock_after_global_seconds =
        config.security.lock_after_global_seconds.min(86_400);
    config.security.clipboard_clear_seconds =
        clamp_i32(config.security.clipboard_clear_seconds, 0, 600, 20);
    // Boundary-clamp (not clamp_i32's fallback) to match the frontend's
    // clampInt in normalizeSettings: an out-of-range value takes the nearest
    // boundary rather than silently reverting to "never".
    config.security.default_expire_days = config.security.default_expire_days.clamp(0, 3650);
    config.security.expiry_soon_days = config.security.expiry_soon_days.clamp(0, 365);
    config.security.master_key_tries = config.security.master_key_tries.max(1);

    config.favicon.concurrency = clamp_i32(config.favicon.concurrency, 1, 16, 8);

    config.database.kdf = match config.database.kdf.as_str() {
        "Argon2id" | "Argon2" | "Aes" => config.database.kdf,
        _ => "Argon2id".into(),
    };
    config.database.cipher = match config.database.cipher.as_str() {
        "Aes256" | "ChaCha20" => config.database.cipher,
        _ => "Aes256".into(),
    };
    config.database.compression = match config.database.compression.as_str() {
        "None" | "Gzip" => config.database.compression,
        _ => "Gzip".into(),
    };
    config.database.generator.length = clamp_i32(config.database.generator.length, 8, 128, 20);
    config.database.generator_profiles =
        normalize_generator_profiles(config.database.generator_profiles);
    config.database.file_extension = normalize_file_extension(&config.database.file_extension);
    config.database.file_save_as_directory =
        normalize_database_save_directory(&config.database.file_save_as_directory);

    // Mirror the frontend clamp (0..=30 days) so a hand-edited config.json
    // cannot apply an absurd SRP session lifetime until the next save.
    config.rpc.session_timeout_secs = config.rpc.session_timeout_secs.min(2_592_000);

    if config.remote_profiles.is_empty() {
        config.remote_profiles = vec![RemoteProfile::default(), RemoteProfile::webdav_default()];
    }
    let mut kind_counts: HashMap<String, usize> = HashMap::new();
    for profile in &mut config.remote_profiles {
        normalize_remote_settings(&mut profile.settings);
        let count = kind_counts
            .entry(profile.settings.kind.clone())
            .and_modify(|value| *value += 1)
            .or_insert(1);
        profile.name = normalize_remote_profile_name(&profile.name, &format!("config_{}", *count));
    }
    if !kind_counts.contains_key("s3") {
        config.remote_profiles.push(RemoteProfile::default());
    }
    if !kind_counts.contains_key("webdav") {
        config.remote_profiles.push(RemoteProfile::webdav_default());
    }

    // Names only need to be unique within a transport namespace. This permits
    // both `s3/config_1` and `webdav/config_1` while keeping every canonical
    // path and local mirror directory unambiguous.
    let mut seen_names: HashMap<String, HashSet<String>> = HashMap::new();
    for profile in &mut config.remote_profiles {
        let base = profile.name.clone();
        let mut candidate = base.clone();
        let mut n = 2;
        let kind_seen = seen_names.entry(profile.settings.kind.clone()).or_default();
        while !kind_seen.insert(candidate.clone()) {
            candidate = format!("{base}_{n}");
            n += 1;
        }
        profile.name = candidate;
    }
    let requested_path = normalize_remote_profile_path(&config.active_remote);
    config.active_remote = requested_path
        .filter(|path| {
            config
                .remote_profiles
                .iter()
                .any(|profile| profile.path() == *path)
        })
        .unwrap_or_else(|| {
            config
                .remote_profiles
                .iter()
                .find(|profile| profile.settings.kind == "s3")
                .unwrap_or(&config.remote_profiles[0])
                .path()
        });

    // Legacy `general.global_auto_type_shortcut` → `keyboard.auto_type_global`.
    if config.keyboard.auto_type_global.is_empty()
        && !config.general.global_auto_type_shortcut.is_empty()
    {
        config.keyboard.auto_type_global =
            std::mem::take(&mut config.general.global_auto_type_shortcut);
    }
    config.general.global_auto_type_shortcut.clear();

    // Migrate old configs without `toolbarItems`: derive initial per-item
    // visibility from the legacy `toolbarOverflowMenu` flag.
    if config.general.toolbar_items.is_none() {
        let base = !config.general.toolbar_overflow_menu;
        config.general.toolbar_items = Some(ToolbarItemVisibility {
            new_entry: true,
            save: true,
            save_as: base,
            lock: true,
            toggle_detail: base,
            security_report: base,
            similar_passwords: false,
            hibp_check: false,
            import_menu: false,
            export_menu: base,
            expired_entries: false,
            clear_history: false,
            db_settings: false,
            app_settings: base,
            window_minimize: true,
            window_maximize: true,
            window_close: true,
        });
    }

    config.general.toolbar_order =
        normalize_toolbar_order(std::mem::take(&mut config.general.toolbar_order));
    config.general.toolbar_separators = normalize_toolbar_separators(
        std::mem::take(&mut config.general.toolbar_separators),
        &config.general.toolbar_order,
    );
    let legacy_full_order_missing = config.general.toolbar_full_order.is_empty();
    let legacy_toolbar_defaults = !config.general.toolbar_divider_migration_done
        && (legacy_full_order_missing
            || config.general.toolbar_full_order == legacy_default_toolbar_full_order())
        && config.general.toolbar_full_separators.len() == 1
        && config.general.toolbar_full_separators[0] == "saveAs";
    let mut toolbar_full_order =
        normalize_toolbar_full_order(std::mem::take(&mut config.general.toolbar_full_order));
    let mut toolbar_full_separators = normalize_toolbar_full_separators(
        std::mem::take(&mut config.general.toolbar_full_separators),
        &toolbar_full_order,
    );
    if legacy_toolbar_defaults {
        toolbar_full_order = default_toolbar_full_order();
        toolbar_full_separators = default_toolbar_full_separators();
    }
    config.general.toolbar_sides = normalize_toolbar_sides(
        std::mem::take(&mut config.general.toolbar_sides),
        &toolbar_full_order,
    );
    config.general.toolbar_full_order = toolbar_full_order;
    config.general.toolbar_full_separators = toolbar_full_separators;
    config.general.toolbar_divider_migration_done = true;
    for preset in &mut config.general.custom_presets {
        *preset = normalize_colors(std::mem::take(preset));
    }
    let themes = std::mem::take(&mut config.general.custom_themes);
    let presets_clone = config.general.custom_presets.clone();
    config.general.custom_themes = normalize_custom_themes(themes, presets_clone);

    config
}

/// Lowercase the transport kind and fall back to `"s3"` on anything unknown.
/// The fallback is loud: a typo'd kind would otherwise connect with S3
/// semantics to a WebDAV endpoint and fail with a misleading error.
fn normalize_remote_kind(kind: &str) -> String {
    match kind.trim().to_ascii_lowercase().as_str() {
        "webdav" => "webdav".into(),
        "s3" => "s3".into(),
        unknown => {
            eprintln!("config: unknown remote kind '{unknown}', falling back to s3");
            "s3".into()
        }
    }
}

fn normalize_proxy_settings(proxy: &mut ProxySettings) {
    proxy.mode = match proxy.mode.trim().to_ascii_lowercase().as_str() {
        "none" => "none".into(),
        "manual" => "manual".into(),
        "system" => "system".into(),
        _ => "system".into(),
    };
    proxy.auth_type = match proxy.auth_type.trim().to_ascii_lowercase().as_str() {
        "none" => "none".into(),
        "default" => "default".into(),
        "manual" => "manual".into(),
        "auto" => "auto".into(),
        _ => "auto".into(),
    };
    proxy.address = proxy.address.trim().to_owned();
    proxy.port = proxy.port.trim().to_owned();
    proxy.user_name = proxy.user_name.trim().to_owned();
    // ProxyPassword content (including surrounding whitespace) is preserved;
    // only the exact empty string acts as the renderer placeholder/keep marker.
}

fn normalize_remote_settings(settings: &mut RemoteSettings) {
    settings.kind = normalize_remote_kind(&settings.kind);
    settings.endpoint = settings.endpoint.trim().to_owned();
    settings.region = settings.region.trim().to_owned();
    settings.bucket = settings.bucket.trim().to_owned();
    settings.access_key = settings.access_key.trim().to_owned();
    // Password/signing-key whitespace is part of the credential. Only the
    // exact empty string is a renderer placeholder that keeps a stored value.
    settings.prefix = settings.prefix.trim().to_owned();
    settings.backup_count = clamp_i32(settings.backup_count, 0, 10, 3);
    settings.backup_template = settings.backup_template.trim().to_owned();
    if settings.backup_template.is_empty() {
        settings.backup_template = DEFAULT_BACKUP_TEMPLATE.into();
    }
    if settings.kind == "webdav" {
        settings.region.clear();
        settings.bucket.clear();
    }
}

fn normalize_remote_profile_name(name: &str, fallback: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return fallback.to_owned();
    }
    let normalized: String = trimmed
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if normalized.is_empty() {
        fallback.to_owned()
    } else {
        normalized
    }
}

fn normalize_remote_profile_path(path: &str) -> Option<String> {
    let (kind, name) = path.trim().split_once('/')?;
    let kind = match kind.trim().to_ascii_lowercase().as_str() {
        "s3" => "s3",
        "webdav" => "webdav",
        _ => return None,
    };
    let name = normalize_remote_profile_name(name, "");
    if name.is_empty() {
        None
    } else {
        Some(format!("{kind}/{name}"))
    }
}

fn deserialize_import_status_preference<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
}

fn deserialize_database_save_directory<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(normalize_database_save_directory(
        value.as_str().unwrap_or(""),
    ))
}

/// Portable absolute local paths; keep legitimate spaces and never probe the filesystem.
pub(crate) fn normalize_database_save_directory(value: &str) -> String {
    if value.encode_utf16().count() > 4096 || value.chars().any(|c| c <= '\u{1f}' || c == '\u{7f}')
    {
        return String::new();
    }
    let bytes = value.as_bytes();
    let invalid_windows = |part: &str| part.chars().any(|c| "<>:\"|?*".contains(c));
    let valid = if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
    {
        !invalid_windows(&value[2..])
    } else if let Some(path) = value
        .strip_prefix("\\\\")
        .or_else(|| value.strip_prefix("//"))
    {
        let mut parts = path.splitn(3, ['\\', '/']);
        let valid_component = |part: &str| !part.is_empty() && !matches!(part, "." | "..");
        parts.next().is_some_and(valid_component)
            && parts.next().is_some_and(valid_component)
            && !invalid_windows(value)
    } else {
        value.starts_with('/')
    };
    if valid {
        value.to_owned()
    } else {
        String::new()
    }
}

/// Official title/username/URL/sequence defaults; optional comments are supported.
pub(crate) const DEFAULT_AUTOTYPE_CTX_FLAGS: u32 = 0x2b;

pub(crate) fn normalize_autotype_ctx_flags(value: u32) -> u32 {
    if value <= 0x7f {
        (value & 0x7b) | 0x1
    } else {
        DEFAULT_AUTOTYPE_CTX_FLAGS
    }
}

fn deserialize_autotype_ctx_flags<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_u64()
        .filter(|value| *value <= 0x7f)
        .map(|value| normalize_autotype_ctx_flags(value as u32))
        .unwrap_or(DEFAULT_AUTOTYPE_CTX_FLAGS))
}

fn deserialize_advanced_autotype_preference<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(false))
}

/// Drop the leading dot, keep alphanumeric characters, default to `kdbx`.
pub(crate) fn normalize_file_extension(ext: &str) -> String {
    let cleaned: String = ext
        .trim()
        .trim_start_matches('.')
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if cleaned.is_empty() {
        "kdbx".into()
    } else {
        cleaned
    }
}

// ---------------------------------------------------------------------------

fn deserialize_toolbar_visibility<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool().unwrap_or(true))
}
