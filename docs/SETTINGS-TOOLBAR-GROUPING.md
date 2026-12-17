# Settings and toolbar menu grouping

The main toolbar and overflow menu group actions canonically, and settings
panels separate their cards into labelled logical sections. This pass is a
layout/grouping change only: it adds no preference, IPC command, credential
handling or database mutation.

## Canonical overflow (More) menu groups

`buildToolbarMenuItems` now builds its top level in canonical group order and
`sorted` toolbar order no longer re-ranks hidden actions. `toolbarOrder`
remains accepted on `ToolbarMenuInput` for existing callers but has no effect
on overflow ordering. `groupToolbarMenuItems` adds `separatorBefore` to the
first surviving row after each group boundary, after pin filtering, so a
pinned row never leaves an orphan divider.

| Group          | Direct top-level ids in order                                                                                |
| -------------- | ------------------------------------------------------------------------------------------------------------ |
| Navigation     | `search`, `view`                                                                                             |
| File & entry   | `toolbar-new-entry`, `toolbar-save` (folded only), `save-as`, `save-to-remote`                               |
| Checks/reports | `security-report`, `similar-passwords`, `hibp-check`, `expired-entries`, `large-entries`, `database-changes` |
| Exchange       | `import`, `export`                                                                                           |
| Cleanup        | `clear-history`, `custom-icons`, `database-maintenance`                                                      |
| Session/app    | `lock`, `db-settings`, `settings`                                                                            |

View children, labels, icons, checked/disabled expressions, busy guards, folded
toolbar recovery leaves and single-occurrence cascade contents are unchanged.
Import and export move next to each other before cleanup; `large-entries` and
`database-changes` follow `expired-entries` in the checks group.

## Toolbar defaults, dividers and migration

- Legacy right-group separators default to `toggleDetail`, `expiredEntries`,
  `clearHistory`, `exportMenu` (hidden separators are skipped automatically).
- `DEFAULT_TOOLBAR_FULL_ORDER` moves `clearHistory` after `exportMenu`, so the
  default order ends `... expiredEntries, importMenu, exportMenu, clearHistory,
dbSettings, appSettings, moreMenu, windowMinimize, windowMaximize,
windowClose`.
- `DEFAULT_TOOLBAR_FULL_SEPARATORS` is `saveAs`, `toggleDetail`,
  `expiredEntries`, `exportMenu`, `dbSettings`, `appSettings`, `moreMenu`.
- Frontend `normalizeSettings` and Rust `normalize_config` migrate the untouched
  legacy pair once: when the stored full order is exactly the legacy default
  order (or missing/empty) and the stored separator list is exactly
  `["saveAs"]`, both become the new grouped defaults. The migrated result is
  no longer a legacy candidate, so normalization is idempotent.
- `toolbarDividerMigrationDone` (Rust `toolbar_divider_migration_done`) is the
  persisted one-shot marker. Older configs omit it (deserializing as `false`);
  every normalized result writes `true`, including explicit lists that only
  sanitize down to `["saveAs"]`. A second normalization or restart therefore
  cannot promote that explicit result to the new defaults.
- `normalizeToolbarFullSeparators` / `normalize_toolbar_full_separators` stay
  pure filters/dedupers. Any other stored list — including an explicit
  `["saveAs"]` alongside a non-legacy or custom order, `[]` from the Clear
  dividers action, and lists that only sanitize down to `["saveAs"]` — remains
  explicit and is never overwritten by the default. Missing/non-array frontend
  input still yields `[]` as before.
- Rust `default_toolbar_separators()` / `default_toolbar_full_separators()` and
  the `GeneralSettings::default()` initializer match the TypeScript defaults.
- `AppToolbar` full mode now renders a divider only when another visible button
  follows on the same side. Hidden items, folded business actions and hidden
  window controls no longer leave a trailing divider (for example after `saveAs`
  when `lock` is hidden and Close Database is hidden, or after `moreMenu` in
  browser previews without window controls). A visible Close Database button
  rendered after the left list counts as a following left-side button, so the
  `saveAs` divider stays when `lock` is hidden and Close Database is shown.
  Legacy mode keeps its original markup and fixed divider behavior.

## Settings panel group layout

`.settings-scroll` centers its single grid column at
`--settings-content-max: 864px` using
`padding: 16px max(18px, calc((100% - var(--settings-content-max)) / 2)) 44px`
with a compact 4px grid gap and thin scrollbar (top padding changes 14px→16px
and bottom padding changes 48px→44px).

The shared spacing rhythm is compact without merging adjacent text lines:
`.setting-card` uses `padding: 9px 13px`; `.setting-heading strong` uses
`line-height: 1.2`; `.setting-heading p` keeps a 4px top margin with
`line-height: 1.35` so title and description stay visually separate;
`.transparency-slider` uses `margin-top: 10px` (saving 2px versus the previous
12px), and a segmented `RadioGroup` directly inside a card (the detail pane
position choice) gets `margin-top: 10px` so the control does not touch the
heading row above it. No setting rows are added.

The data-editor/attachment font card groups font family, size unit and pixel
size (or the point-size detail) in responsive `.font-controls` fields, with
each field allowed to shrink and the select wrap beneath its label instead of
forcing horizontal overflow. The custom-family detail is a wide flex item
(440px basis) that follows the family field in the DOM, shares its row when
width allows and wraps below when space is tight; while it is present the
family field keeps a 224px minimum capped to the container width so its select
label stays readable without overflowing narrow dialogs. The
point-size detail follows the unit field and shares a row when it fits. Detail
action buttons follow the
input in the DOM before the non-focusable helper text, so visual and keyboard
order agree without a CSS `order` jump across focusable controls. The four
font-style toggles use an `auto-fit` grid and the reset button trails the row
or wraps to the right edge when space is tight. `DisplayFontSettings` keeps the
original stacked rows: `.setting-card > .font-detail > .setting-row` adds 8px
above its detail action row, and the shared
`.setting-card > .font-detail + .setting-row` spacing rule prevents a following
row from touching a wrapped detail block. These are
layout-only selectors: the controls, labels, values, defaults and persistence
are unchanged, and no palette value or theme token is added.

Two shared primitives join `settings-shared.css`:

- `.settings-group-heading` (`<h3>`): muted, uppercase section label with a
  hairline `--border-subtle` rule via `::after`; `margin: 0 2px` with
  `line-height: 1.25`, so the grid gap keeps a uniform 4px above and below the
  heading (including the first grid child).
- `.settings-group-description`: faint helper text directly below a group
  heading (used for the toolbar help copy that previously used an inline style)
  with `margin: 0 2px` and `line-height: 1.4`.

Both use existing semantic tokens (`--text-muted`, `--text-faint`,
`--border-subtle`, `--settings-note-size`); no palette value, parallel token or
new control metric is introduced. Headings are direct grid children of
`.settings-scroll` between cards, labelled by bilingual `settings.group.*` keys
in `zh-CN.ts` and `en.ts` (compile-time key parity).

| Panel / section              | Groups in order                                                                                                        |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| General                      | Language & startup; Files, logs & maintenance; Confirmation dialogs; Website icons                                     |
| Appearance · Theme           | Theme colors; List separators (only when separators are shown)                                                         |
| Appearance · Display         | Entry list & links; Groups & navigation; Quick search; Accessibility                                                   |
| Appearance · Window          | Startup & tray (desktop); Window behavior; Window appearance                                                           |
| Appearance · Layout          | Detail pane; Fonts & text editor (standard/monospace/font-size sliders/data editor); List density (density sliders)    |
| Appearance · Toolbar         | Visibility & buttons (show toolbar/icon-only/hide Close Database); Toolbar buttons (help/order/sides/separators)       |
| Security · Lock              | Lock triggers; Auto-lock & exit                                                                                        |
| Security · Clipboard         | Clipboard; Password visibility                                                                                         |
| Security · Master key        | Expiry & forced change; Key files (desktop); Validation & reminders; Change master key                                 |
| Security · Saving            | Saving & closing; Entry expiry                                                                                         |
| Keyboard                     | Global hotkeys; In-window shortcuts                                                                                    |
| Database                     | Save location; Export & import; Local backups; Duplication & recycle bin; Encryption & file format; Password generator |
| Remote                       | Profile; Connection & credentials; Sync & backup                                                                       |
| Integrations · KeePassHttp   | Service; Authorized clients                                                                                            |
| Integrations · KeePassRPC    | Service; Sessions & access; Connection guide                                                                           |
| Integrations · URL Overrides | Override rules                                                                                                         |
| Integrations · Auto-Type     | Timing & behavior; Matching & selection; Safety; Excluded windows                                                      |
| About                        | Single about card (no group heading)                                                                                   |

General no longer has a two-tab subnavigation: language and startup, recent
files, logging, maintenance, confirmation dialogs and website icons appear in
one vertically labelled page. Security consolidates from six tabs to four:
Clipboard absorbs password visibility, Saving absorbs entry expiry, and the
minimize/focus lock triggers join Lock while tray minimization moves to Window.
Confirmation dialogs move to General, the data editor moves to Layout fonts,
icon-only and hidden-close controls move to Toolbar, and full-path title display
moves to Window. These are presentation moves only; setting keys, defaults,
persistence and native behavior are unchanged.

Appearance Layout renders the font-size sliders ahead of the density sliders
and keeps `settings.layoutDensity` under List density; `settings.toolbarHelp`
moves under Toolbar buttons. The SettingsDialog section title remains an `<h2>`
with zero margin, so every group `<h3>` sits under a real heading.

## Verification ownership

The toolbar/overflow grouping and shared settings spacing primitives remain
covered by the mtime-bound checks cited in `data-contracts.md` and the
`SETTINGS-TOOLBAR-GROUPING-*-VERIFICATION-20261217.md` records. The settings
grouping table above was later reorganized bottom-up (General single page,
Security four tabs, moved controls); see
`docs/SETTINGS-GROUPING-REDESIGN.md` for the current information architecture
and `docs/SETTINGS-GROUPING-REDESIGN-VERIFICATION-20261218.md` for rendered
acceptance of that regrouping. This document's spacing primitives and toolbar
menu grouping remain current.
