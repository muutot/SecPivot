// Native eprintln sites record only their static templates. Formatting payloads
// are type-checked but never formatted or sent to stderr/log files. Keep this
// lexical macro before every module so existing native diagnostics share the gate.
macro_rules! diagnostic_event {
    ($sink:expr, $template:literal $($arguments:tt)*) => {{
        if ($sink).is_enabled() {
            let _ = format_args!($template $($arguments)*);
            ($sink).record_template($template);
        }
    }};
}
macro_rules! eprintln {
    ($template:literal $($arguments:tt)*) => {
        diagnostic_event!(crate::diagnostics::global(), $template $($arguments)*)
    };
}

#[cfg(desktop)]
pub mod bridge;
pub mod commands;
pub mod config;
pub mod crypto;
mod diagnostics;
#[cfg(desktop)]
mod entry_menu;
#[cfg(desktop)]
mod exit;
#[cfg(desktop)]
mod hotkey_check;
mod idle_lock;
mod keyfile_search;
#[cfg(desktop)]
mod loopback;
mod mobile_background_lock;
mod net;
pub mod platform;
pub mod remote;
#[cfg(desktop)]
pub mod rpc;
mod system_lock;
#[cfg(desktop)]
mod tray_preferences;
#[cfg(desktop)]
mod tray_settings;
pub mod util;
pub mod vault;
#[cfg(desktop)]
mod window_search;

use crate::config::ConfigStore;
use crate::vault::{VaultSession, VaultSessions};

use std::sync::Mutex;
#[cfg(desktop)]
use tauri::menu::{Menu, MenuItem};
#[cfg(desktop)]
use tauri::tray::TrayIconBuilder;
#[cfg(desktop)]
use tauri::Emitter;
use tauri::Manager;
#[cfg(desktop)]
use tauri::WindowEvent;
#[cfg(desktop)]
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Tray icon identifiers.
#[cfg(desktop)]
const TRAY_ID: &str = "main";
#[cfg(desktop)]
const TRAY_MENU_SHOW: &str = "tray-show";
#[cfg(desktop)]
const TRAY_MENU_LOCK: &str = "tray-lock";
#[cfg(desktop)]
const TRAY_MENU_QUIT: &str = "tray-quit";
/// Emitted to the frontend when the user picks "锁定" from the tray.
#[cfg(desktop)]
const TRAY_LOCK_EVENT: &str = "tray-lock";

// ---------------------------------------------------------------------------
// Global hotkeys (auto-type / TCATO summon / show-window)
// ---------------------------------------------------------------------------

/// Kind of a registered global hotkey; selects the press handler.
#[cfg(desktop)]
#[derive(Clone, Copy)]
pub(crate) enum HotkeyKind {
    AutoType,
    AutoTypePassword,
    AutoTypeSelected,

    EntryMenu,
    Tcato,
    ShowWindow,
}

/// Register the configured global hotkeys (auto-type, TCATO summon,
/// show-window); empty string disables an entry. `unregister_all` runs first
/// so re-registration on every config write is idempotent. Failures are
/// logged, never fatal: the app stays usable.
#[cfg(desktop)]
pub(crate) fn register_global_hotkeys(app: &tauri::AppHandle, hotkeys: &[(&str, HotkeyKind)]) {
    let global = app.global_shortcut();
    if let Err(e) = global.unregister_all() {
        eprintln!("failed to unregister global shortcuts: {e}");
        return;
    }
    for (shortcut, kind) in hotkeys {
        let shortcut = shortcut.trim();
        if shortcut.is_empty() {
            continue;
        }
        let kind = *kind;
        let label = match kind {
            HotkeyKind::AutoType => "auto-type",
            HotkeyKind::AutoTypePassword => "auto-type-password",
            HotkeyKind::AutoTypeSelected => "auto-type-selected",

            HotkeyKind::EntryMenu => "entry-menu",
            HotkeyKind::Tcato => "tcato-summon",
            HotkeyKind::ShowWindow => "show-window",
        };
        let handler: fn(&tauri::AppHandle) = match kind {
            HotkeyKind::AutoType => handle_global_hotkey,
            HotkeyKind::AutoTypePassword => handle_password_hotkey,
            HotkeyKind::AutoTypeSelected => handle_selected_autotype_hotkey,

            HotkeyKind::EntryMenu => handle_entry_menu_hotkey,
            HotkeyKind::Tcato => handle_tcato_summon_hotkey,
            HotkeyKind::ShowWindow => handle_show_window_hotkey,
        };
        let result = global.on_shortcut(shortcut, move |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                handler(app);
            }
        });
        if let Err(e) = result {
            eprintln!("failed to register global {label} hotkey `{shortcut}`: {e}");
        }
    }
}

#[cfg(desktop)]
fn handle_entry_menu_hotkey(app: &tauri::AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = entry_menu::show(&app) {
            eprintln!("entry menu: popup failed: {error}");
            entry_menu::report_error(&app, &error);
        }
    });
}

/// Bring the main window to front (KeePass `HotKeyShowWindow`); logged only
/// on failure so the hotkey thread never panics.
#[cfg(desktop)]
fn handle_show_window_hotkey(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Replay the auto-type sequence of the entry matching the focused window.
/// Runs on a background thread; failures are logged only.
#[cfg(desktop)]
fn handle_global_hotkey(app: &tauri::AppHandle) {
    handle_matching_autotype_hotkey(app, vault::AutoTypeMode::Default);
}

#[cfg(desktop)]
fn handle_password_hotkey(app: &tauri::AppHandle) {
    handle_matching_autotype_hotkey(app, vault::AutoTypeMode::Password);
}

#[cfg(desktop)]
fn handle_matching_autotype_hotkey(app: &tauri::AppHandle, mode: vault::AutoTypeMode) {
    let Some((options, flags)) = configured_autotype_picker(app) else {
        return;
    };
    let Some(window_title) = platform::focus::foreground_external_window_title() else {
        return;
    };
    let Some(session) = app.try_state::<Mutex<VaultSession>>() else {
        return;
    };
    let Some(vaults) = app.try_state::<VaultSessions>() else {
        return;
    };
    let Ok(mut replay) = platform::autotype::ReplaySession::new(app) else {
        return;
    };
    if replay.captured_window_title() != Some(window_title.as_str()) {
        return;
    }
    let action = {
        let mut session = match session.lock() {
            Ok(session) => session,
            Err(_) => return,
        };
        let Some(session_id) = vaults.active_id() else {
            return;
        };
        let prepared = session.prepare_global_autotype_with_columns(
            &window_title,
            &options,
            &session_id,
            mode,
            flags,
        );
        match prepared {
            Ok(action) => {
                replay.bind_source(session.autotype_origin());
                action
            }
            Err(error) => {
                eprintln!("global auto-type: {error}");
                return;
            }
        }
    };

    match action {
        vault::AutoTypeAction::Pick(request) => {
            let _ = app.emit("autotype-pick-request", &request);
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        vault::AutoTypeAction::Run(sequence, ctx) => {
            let sequence = zeroize::Zeroizing::new(sequence);
            if platform::autotype::run_sequence_admitted(&sequence, &ctx, replay, || true).is_err()
            {
                eprintln!("global auto-type admission failed");
            }
        }
        vault::AutoTypeAction::RunOtp(sequence, ctx, _state) => {
            // A notification carries no secret or stale state payload. Refresh
            // reads current snapshots/tab summaries through guarded service IPC.
            let _ = app.emit("browser-vault-changed", ());
            let sequence = zeroize::Zeroizing::new(sequence);
            if platform::autotype::run_sequence_admitted(&sequence, &ctx, replay, || true).is_err()
            {
                eprintln!("global auto-type admission failed");
            }
        }
    }
}

/// Ask the main renderer for its current single selection without activating
/// the main window. Native mode/window/token remain owned by the session.
#[cfg(desktop)]
fn handle_selected_autotype_hotkey(app: &tauri::AppHandle) {
    let Some(window_title) = platform::focus::foreground_external_window_title() else {
        return;
    };
    let Some(session) = app.try_state::<Mutex<VaultSession>>() else {
        return;
    };
    let Some(vaults) = app.try_state::<VaultSessions>() else {
        return;
    };
    let request = {
        let Ok(mut session) = session.lock() else {
            return;
        };
        let Some(session_id) = vaults.active_id() else {
            return;
        };
        let Ok(request) = session.prepare_selected_autotype_request(&window_title, &session_id)
        else {
            return;
        };
        request
    };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("autotype-selected-request", &request);
    }
}

/// Open the TCATO overlay for the entry uniquely matching the focused
/// window; several matches open the overlay in pick mode instead.
/// Runs on the hotkey thread; failures are logged only.
#[cfg(desktop)]
fn handle_tcato_summon_hotkey(app: &tauri::AppHandle) {
    let Some(options) = configured_autotype_matching(app) else {
        return;
    };
    let Some(window_title) = platform::focus::foreground_external_window_title() else {
        return;
    };
    let Some(session) = app.try_state::<Mutex<VaultSession>>() else {
        return;
    };
    let Some(vaults) = app.try_state::<VaultSessions>() else {
        return;
    };
    let Some(target) = app.try_state::<commands::TcatoTarget>() else {
        return;
    };
    enum Summon {
        Target(String, String),
        Pick(Vec<vault::AutotypeCandidate>),
    }
    let summon = {
        let guard = match session.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        let Some(session_id) = vaults.active_id() else {
            return;
        };
        let mut candidates =
            match guard.autotype_match_candidates_with_options(&window_title, &options) {
                Ok(candidates) => candidates,
                Err(e) => {
                    eprintln!("tcato summon: {e}");
                    return;
                }
            };
        if candidates.is_empty() {
            eprintln!("tcato summon: no entry matches the foreground window");
            return;
        }
        if candidates.len() == 1 && !options.always_show_selection {
            let uuid = candidates[0].uuid.clone();
            Summon::Target(session_id, uuid)
        } else {
            for candidate in &mut candidates {
                candidate.session_id.clone_from(&session_id);
            }
            Summon::Pick(candidates)
        }
    };
    let result = match summon {
        Summon::Target(session_id, uuid) => commands::tcato::open_tcato_overlay_for(
            app,
            vaults.inner(),
            session.inner(),
            target.inner(),
            session_id,
            uuid,
        ),
        Summon::Pick(candidates) => {
            commands::tcato::open_tcato_pick(app, target.inner(), candidates)
        }
    };
    if let Err(e) = result {
        eprintln!("tcato summon: {e}");
    }
}

#[cfg(desktop)]
fn configured_autotype_picker(
    app: &tauri::AppHandle,
) -> Option<(config::AutoTypeMatchingSettings, u32)> {
    app.try_state::<ConfigStore>()?.get().ok().map(|settings| {
        (
            settings.integration.auto_type_matching,
            settings.general.auto_type_ctx_flags,
        )
    })
}

#[cfg(desktop)]
fn configured_autotype_matching(
    app: &tauri::AppHandle,
) -> Option<config::AutoTypeMatchingSettings> {
    app.try_state::<ConfigStore>()?
        .get()
        .ok()
        .map(|settings| settings.integration.auto_type_matching)
}

// ---------------------------------------------------------------------------
// System tray (KeePassTray-like)
// ---------------------------------------------------------------------------

/// Show (or toggle, when `force_show` is false) the main window.
#[cfg(desktop)]
fn toggle_main_window(app: &tauri::AppHandle, force_show: bool) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let focused = window.is_focused().unwrap_or(false);
    if force_show || !visible || !focused {
        if !visible {
            if let Some(state) = app.try_state::<window_search::WindowSearchState>() {
                state.untray();
            }
        }
        if window.show().is_ok()
            && window.unminimize().is_ok()
            && window.set_focus().is_ok()
            && !visible
        {
            window_search::request(app, window_search::FocusReason::Untray);
        }
        tray_preferences::sync(app);
    } else {
        let _ = minimize_main_to_tray(app);
    }
}

/// Build Show / Lock / Quit actions. Windows uses the configured click kind;
/// the menu always forces a show.
#[cfg(desktop)]
fn setup_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let Some(icon) = app.default_window_icon().cloned() else {
        eprintln!("tray: bundle icon missing, skipping tray setup");
        return Ok(());
    };
    let show = MenuItem::with_id(app, TRAY_MENU_SHOW, "显示主窗口", true, None::<&str>)?;
    let lock = MenuItem::with_id(app, TRAY_MENU_LOCK, "锁定数据库", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, TRAY_MENU_QUIT, "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &lock, &quit])?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("SecPivot")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            TRAY_MENU_SHOW => toggle_main_window(app, true),
            TRAY_MENU_LOCK => {
                let _ = app.emit(TRAY_LOCK_EVENT, ());
            }
            TRAY_MENU_QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if tray_preferences::activates(tray.app_handle(), &event) {
                toggle_main_window(tray.app_handle(), false);
            }
        })
        .build(app)?;
    Ok(())
}

/// When `minimizeToTray` is enabled, the window close button hides the window
/// instead of exiting the app; the tray "退出" menu item is the way out.
#[cfg(desktop)]
fn handle_close_requested(window: &tauri::Window, api: &tauri::CloseRequestApi) {
    if window.label() != "main" {
        return;
    }
    let app = window.app_handle();
    let minimize_to_tray = app
        .state::<ConfigStore>()
        .get()
        .map(|cfg| cfg.security.minimize_to_tray)
        .unwrap_or(false);
    if minimize_to_tray {
        api.prevent_close();
        if minimize_main_to_tray(app).is_err() {
            eprintln!("window: unable to minimize to tray");
        }
    } else {
        // Keep the renderer/window alive while native save or cancellation is
        // pending. ExitRequested handles both this path and tray quit.
        api.prevent_close();
        app.exit(0);
    }
}

/// Shared close-button / explicit Esc action. Refuse to hide without a live
/// tray icon; lock preference is read at the time of this transition.
#[cfg(desktop)]
pub(crate) fn minimize_main_to_tray(app: &tauri::AppHandle) -> Result<(), String> {
    if app.tray_by_id(TRAY_ID).is_none() {
        return Err("WINDOW_ACTION_UNAVAILABLE".into());
    }
    let window = app
        .get_webview_window("main")
        .ok_or("WINDOW_ACTION_UNAVAILABLE")?;
    let cfg = app.state::<ConfigStore>().get()?;
    let lock_on_hide = cfg.security.lock_on_minimize_to_tray;
    tray_preferences::prepare_hide(app)?;
    let hidden = window.hide().map_err(|e| e.to_string());
    tray_preferences::finish_hide(app);
    hidden?;
    if lock_on_hide {
        if let Err(error) = app.emit(TRAY_LOCK_EVENT, ()) {
            // Do not leave an unlocked window hidden if its lock request
            // could not reach the existing renderer listener.
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
            tray_preferences::sync(app);
            return Err(error.to_string());
        }
    }
    Ok(())
}
// ---------------------------------------------------------------------------
// App entry point
// ---------------------------------------------------------------------------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    // The single-instance plugin is desktop-only; its crate is empty on
    // Android/iOS, where one process per app is already guaranteed.
    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }));
    }
    let builder = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_saf::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            #[cfg(mobile)]
            vault::file_io::capture_app(app.handle().clone());
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()));
            let app_data = app.path().app_data_dir().ok();
            let (project_dir, portable) = config::resolve_data_dir(exe_dir.as_deref(), app_data);
            let store = ConfigStore::load_with_mode(project_dir, portable)?;
            let config = store.get()?;
            diagnostics::global().configure(store.data_dir(), config.logging.enabled);
            app.manage(store);
            #[cfg(desktop)]
            setup_tray(app.handle())?;
            #[cfg(desktop)]
            tray_preferences::start(app.handle());
            // Crash leftovers: a killed process never ran its temp-attachment
            // discard, so sweep day-old plaintext copies before serving.
            vault::sweep_stale_temp_attachments(std::time::Duration::from_secs(24 * 3600));
            app.manage(Mutex::new(VaultSession::default()));
            app.manage(VaultSessions::default());
            app.manage(system_lock::SystemLockState::default());
            #[cfg(target_os = "android")]
            app.manage(mobile_background_lock::MobileBackgroundLockState::default());
            app.manage(idle_lock::IdleLockState::default());
            system_lock::install(app.handle());
            app.manage(commands::QuickFindState::default());
            app.manage(commands::NativeAdvancedSearchState::default());
            app.manage(commands::EntryListValuesState::default());
            #[cfg(desktop)]
            app.manage(entry_menu::EntryMenuState::default());
            #[cfg(desktop)]
            app.manage(exit::ExitGate::default());
            #[cfg(desktop)]
            app.manage(window_search::WindowSearchState::default());
            app.manage(vault::AttachmentTempStore::default());
            app.manage(commands::FaviconCancel::default());
            app.manage(commands::HibpCancel::default());
            #[cfg(desktop)]
            app.manage(commands::TcatoTarget::new());
            #[cfg(desktop)]
            app.manage(crate::bridge::server::BridgeState::default());
            #[cfg(desktop)]
            app.manage(crate::bridge::server::ApprovalBoard::default());
            #[cfg(desktop)]
            app.manage(crate::rpc::server::RpcState::default());
            commands::sync_vault_matching(app.handle(), &config);
            commands::sync_local_backup(app.handle(), &config);
            #[cfg(desktop)]
            if config.general.start_minimized_and_locked {
                // Setup begins with empty VaultSession/VaultSessions. No saved
                // credential is fetched and startup does not open a database.
                if let Some(window) = app.get_webview_window("main") {
                    if window.minimize().is_err() {
                        eprintln!("startup minimize failed");
                    } else if config.security.minimize_to_tray && app.tray_by_id(TRAY_ID).is_some()
                    {
                        let hidden = tray_preferences::prepare_hide(app.handle()).is_ok()
                            && window.hide().is_ok();
                        tray_preferences::finish_hide(app.handle());
                        if !hidden {
                            eprintln!("startup tray hide failed");
                        }
                    }
                }
            }
            #[cfg(desktop)]
            commands::sync_bridge(app.handle(), &config);
            #[cfg(desktop)]
            commands::sync_rpc(app.handle(), &config);
            #[cfg(desktop)]
            register_global_hotkeys(
                app.handle(),
                &[
                    (&config.keyboard.auto_type_global, HotkeyKind::AutoType),
                    (
                        &config.keyboard.auto_type_password_global,
                        HotkeyKind::AutoTypePassword,
                    ),
                    (
                        &config.keyboard.auto_type_selected_global,
                        HotkeyKind::AutoTypeSelected,
                    ),
                    (&config.keyboard.tcato_summon_global, HotkeyKind::Tcato),
                    (&config.keyboard.show_window_global, HotkeyKind::ShowWindow),
                    (&config.keyboard.entry_menu_global, HotkeyKind::EntryMenu),
                ],
            );
            idle_lock::install(app.handle());
            Ok(())
        });

    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_menu_event(|app, event| entry_menu::handle_event(app, event.id().as_ref()));

    let builder = builder.on_window_event(mobile_background_lock::on_window_event);

    #[cfg(desktop)]
    let builder = builder.on_window_event(|window, event| {
        if window.label() == "main"
            && matches!(event, WindowEvent::Resized(_) | WindowEvent::Focused(_))
        {
            if let (Some(state), Ok(minimized)) = (
                window
                    .app_handle()
                    .try_state::<window_search::WindowSearchState>(),
                window.is_minimized(),
            ) {
                if state.observe_minimized(minimized) && window.is_visible().unwrap_or(false) {
                    window_search::request(
                        window.app_handle(),
                        window_search::FocusReason::Restore,
                    );
                }
            }
        }
        if let WindowEvent::CloseRequested { api, .. } = event {
            // The TCATO overlay can be dismissed directly (Alt+F4); tell
            // the main window so its focus-loss lock re-arms and clear the
            // in-memory target so a later reopen does not reuse a stale entry.
            if window.label() == commands::tcato::TCATO_WINDOW_LABEL {
                commands::tcato::clear_tcato_target(window.app_handle());
                let _ = window
                    .app_handle()
                    .emit(commands::tcato::TCATO_CLOSE_EVENT, ());
            }
            handle_close_requested(window, api);
        }
    });

    let app = builder
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::tray_preferences_supported,
            commands::screen_reader_active,
            commands::list_system_font_families,
            commands::validate_autotype_abort_windows,
            #[cfg(desktop)]
            window_search::consume_window_search_focus,
            #[cfg(desktop)]
            window_search::prepare_open_window_minimize,
            system_lock::system_lock_capabilities,
            idle_lock::global_idle_lock_supported,
            #[cfg(desktop)]
            tray_settings::tray_icon_capabilities,
            #[cfg(desktop)]
            idle_lock::application_idle_lock_supported,
            #[cfg(desktop)]
            idle_lock::application_idle_lock_observe,
            #[cfg(desktop)]
            idle_lock::application_idle_lock_activity,
            #[cfg(desktop)]
            window_search::complete_open_window_minimize,
            #[cfg(desktop)]
            hotkey_check::check_auto_type_hotkey,
            commands::quick_find_entries,
            commands::advanced_search_entries,
            commands::find_expiry_entries,
            commands::find_duplicate_passwords,
            commands::find_password_quality,
            commands::find_similar_passwords,
            commands::find_database_changes,
            commands::find_history_events,
            commands::validate_advanced_search_query,
            commands::cancel_advanced_search,
            commands::entry_list_values,
            commands::cancel_entry_list_values,
            commands::cancel_quick_find,
            commands::remote_secret_present,
            commands::proxy_secret_present,
            commands::clear_proxy_secret,
            commands::app_info,
            commands::set_config,
            commands::set_window_opacity,
            commands::set_always_on_top,
            #[cfg(desktop)]
            commands::perform_window_action,
            #[cfg(desktop)]
            commands::drop_main_window_to_back,
            #[cfg(desktop)]
            commands::copy_window_action_supported,
            #[cfg(desktop)]
            commands::finish_copy_window_action,
            #[cfg(desktop)]
            commands::clipboard_exit_clear_supported,
            #[cfg(desktop)]
            entry_menu::entry_menu_focus_lease,
            commands::open_vault,
            commands::create_vault,
            commands::close_vault,
            commands::close_all_vaults,
            commands::get_vault_state,
            commands::set_active_session,
            commands::list_sessions,
            commands::get_database_settings,
            commands::get_kdf_upgrade_offer,
            commands::get_master_key_expiry_offer,
            commands::validate_master_key_expiry_rule,
            commands::search_key_files,
            commands::diagnostic_log_status,
            commands::validate_local_backup_template,
            commands::reload_changed_vault,
            commands::apply_changed_vault,
            commands::upgrade_weak_kdf,
            commands::benchmark_database_kdf,
            commands::update_database_settings,
            commands::save_vault,
            commands::refresh_remote_vault,
            commands::merge_remote_vault,
            commands::save_vault_as,
            commands::change_master_key,
            commands::add_entry,
            commands::duplicate_entries,
            commands::save_entry,
            commands::import_entries,
            commands::import_entries_with_group_paths,
            commands::import_1pux_file,
            commands::import_1pif_file,
            commands::import_keepass_xml_file,
            commands::import_bitwarden_file,
            commands::update_entry,
            commands::update_entry_flags,
            commands::update_entries,
            commands::entry_tag_offer,
            commands::mutate_entry_tags,
            commands::entry_quick_edit_offer,
            commands::move_entries_previous_parent,
            commands::reorder_entries,
            commands::move_entries_to_group,
            commands::set_entries_expiry,
            commands::set_entries_color,
            commands::set_entries_icon,
            commands::get_custom_icon_catalog,
            commands::custom_icon_metafile_supported,
            commands::get_custom_icon_previews,
            commands::rename_custom_icon,
            commands::delete_custom_icons,
            commands::import_custom_icons,
            commands::export_custom_icons,
            commands::update_custom_field,
            commands::delete_entry,
            commands::delete_entries,
            commands::move_entry,
            commands::get_entry_history,
            commands::get_history_entry_properties,
            commands::restore_entry_version,
            commands::delete_entry_history,
            commands::restore_entry,
            commands::delete_group,
            commands::restore_group,
            commands::empty_recycle_bin,
            commands::maintain_database,
            commands::database_maintenance_offer,
            commands::save_attachment,
            commands::preview_attachment,
            commands::open_attachment_temp,
            commands::cleanup_attachment_temp,
            commands::import_attachment_from_temp,
            commands::add_attachments,
            commands::totp_code,
            commands::toggle_favorite,
            commands::update_entry_autotype,
            #[cfg(desktop)]
            commands::auto_type,
            #[cfg(desktop)]
            commands::autotype_window_supported,
            #[cfg(desktop)]
            commands::autotype_layout_supported,
            #[cfg(desktop)]
            commands::autotype_focus_lease,
            #[cfg(desktop)]
            commands::auto_type_otp,
            #[cfg(desktop)]
            commands::char_picker_supported,
            #[cfg(desktop)]
            commands::char_picker_current,
            #[cfg(desktop)]
            commands::char_picker_focus_lease,
            #[cfg(desktop)]
            commands::char_picker_reply,
            #[cfg(desktop)]
            commands::char_picker_cancel,
            #[cfg(desktop)]
            commands::autotype_pick,
            #[cfg(desktop)]
            commands::open_tcato_overlay,
            #[cfg(desktop)]
            commands::tcato_state,
            #[cfg(desktop)]
            commands::tcato_send,
            #[cfg(desktop)]
            commands::close_tcato_overlay,
            commands::add_group,
            commands::move_group,
            commands::reorder_group,
            commands::move_group_previous_parent,
            commands::duplicate_group,
            commands::sort_groups,
            commands::rename_group,
            commands::set_group_icon,
            commands::set_group_icon_selection,
            commands::get_group_properties,
            commands::get_auto_type_sequence_suggestions,
            commands::update_group_properties,
            commands::update_group_meta,
            commands::set_group_expanded,
            commands::set_groups_expanded,
            commands::group_expansion_offer,
            commands::set_group_subtree_expanded,
            commands::update_group_autotype,
            commands::update_db_meta,
            commands::get_entry_password,
            commands::get_entry_username,
            commands::get_entry_totp,
            commands::get_custom_field_value,
            commands::get_entry_website_rules,
            commands::get_history_website_rules,
            commands::set_entry_website_rules,
            commands::get_entry_storage,
            commands::security_report,
            commands::similar_passwords,
            commands::clear_all_history,
            commands::expired_entries,
            commands::change_timeline,
            commands::check_hibp,
            commands::cancel_hibp,
            commands::export_csv,
            commands::export_xml,
            #[cfg(desktop)]
            commands::export_kdbx,
            commands::export_emergency_sheet,
            commands::download_favicons,
            commands::cancel_favicons,
            #[cfg(desktop)]
            commands::capture_screen_png,
            #[cfg(desktop)]
            commands::decode_barcode_png,
            commands::read_text_file,
            commands::parse_bitwarden_json,
            commands::parse_1pif,
            commands::clipboard_read_text,
            commands::clipboard_clear,
            commands::clipboard_clear_if_matches,
            commands::clipboard_schedule_wipe,
            commands::clipboard_privacy_supported,
            commands::clipboard_write_text,
            commands::clipboard_schedule_exchange_wipe,
            commands::clipboard_cancel_scheduled_wipe,
            commands::copy_entries_exchange,
            commands::paste_entries_exchange,
            #[cfg(desktop)]
            commands::remember_credential,
            #[cfg(desktop)]
            commands::get_saved_credential,
            #[cfg(desktop)]
            commands::clear_saved_credential,
            commands::s3_list_objects,
            commands::open_remote_vault,
            commands::create_remote_vault,
            commands::upload_vault_to_remote,
            #[cfg(desktop)]
            commands::bridge_status,
            #[cfg(desktop)]
            commands::bridge_clients,
            #[cfg(desktop)]
            commands::bridge_remove_client,
            #[cfg(desktop)]
            commands::bridge_approve,
            #[cfg(desktop)]
            commands::rpc_status,
            #[cfg(desktop)]
            commands::rpc_sessions,
            #[cfg(desktop)]
            commands::rpc_close_session,
            #[cfg(desktop)]
            commands::open_entry_url,
            #[cfg(desktop)]
            commands::list_builtin_url_overrides
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app_handle, event| {
        #[cfg(desktop)]
        if let tauri::RunEvent::ExitRequested { api, code, .. } = &event {
            exit::handle_request(_app_handle, api, *code);
        }
        // Approved desktop exits apply clipboard policy and ownership in
        // exit::handle_request. Final teardown only stops the idle worker.
        if let tauri::RunEvent::Exit = event {
            idle_lock::stop(_app_handle);
        }
    });
}
