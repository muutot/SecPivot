# Main-window topmost menu

The existing `general.alwaysOnTop` preference now has a compact **More → View → Always on top** entry, matching KeePass's View menu. The Appearance setting, strict TS/Rust normalization, false default, persisted configuration and native window command remain the shared implementation.

## Official reference and scope

The pinned local KeePass source has `m_menuViewAlwaysOnTop` in `MainForm.Designer.cs`, `OnViewAlwaysOnTop` in `MainForm.cs`, and `EnsureAlwaysOnTopOpt` in `MainForm_Functions.cs`. The handler negates `Program.Config.MainWindow.AlwaysOnTop`, updates the check and applies the preference. SecPivot uses its existing Tauri window API and topmost guard rather than WinForms' platform workaround. This is menu and preference alignment; real OS behavior remains a separate verification boundary.

## Admission and application

`ToolbarMenuInput.alwaysOnTop` defaults to false; `canSetAlwaysOnTop` defaults to false. The unique direct View leaf has the current check and uses existing localized labels and icons. Browser/mobile and busy/reload/close states disable it. The main-window preference is independent of database writability.

`utils/window-view-menu.ts` recognizes only `toggle-always-on-top`. It requires one enabled View parent, one enabled direct terminal leaf and a boolean check before returning the inverse. Unknown, missing, duplicate, disabled, cascade and malformed-check inputs refuse.

The complete Page dispatcher checks desktop availability, busy/reload/close/modal state again and rebuilds the actual menu from current settings. It writes only `general.alwaysOnTop` through `appSettings.updateGeneral`. Existing `settings-bootstrap.ts` applies the setting through `set_always_on_top`; native `platform/autotype/window.rs` retains its topmost write gate and guard revision. No vault mutation, credential access or new IPC/config field is introduced.

## Development evidence and queued acceptance

Four prepared groups in `tests/window-view-menu.test.mjs` cover the localized availability matrix, strict leaf authorization, complete actual Page dispatcher with live preference changes/read-only/no-vault controls, and browser/mobile/busy/reload/close/modal/forged-menu refusal. They extract the full current handler; synthetic settings and environment boundaries never alter an OS window. Root has not executed these tests or any product check/build/formatter.

The next assembled latest-Main gate must include these groups, the existing topmost settings/component contracts and native configuration/Auto-Type window guards, together with the detail-layout batch. Actual ContextMenu mouse/touch/keyboard behavior in both themes/locales and narrow/short windows is delegated to the sole verifier. Synthetic IPC and rendered browser components do not prove native WebView or live OS topmost behavior. No broad TODO item is checked.

The theme gate reuses existing ContextMenu chrome, `check`/`eye` icons and `settings.alwaysOnTop` translations. Page markup/CSS and shared component styles are unchanged. Shared project/data/style references record the new entry point; existing setting and serialization references stay current.
