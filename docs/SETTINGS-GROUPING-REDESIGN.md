# Settings grouping redesign

This pass reorganizes the SecPivot settings information architecture from the
bottom up. Every visible setting control was treated as a minimal unit, then
classified by the task a user is trying to complete instead of inheriting the
historical tab and heading structure. It changes grouping, navigation depth,
labels, and control placement only: every persisted key, default, normalization
rule, IPC command, capability gate, and native behavior stays unchanged.

## Method

1. Extract minimal setting units: one toggle, range, select, text field, action
   button, list row, or self-contained card editor. A card that edits one
   concept (for example the data-editor font or a duplication option group) is
   kept as one unit rather than split across headings.
2. Classify each unit by user intent: what the user is trying to protect, see,
   control, or configure. Units that answer the same question share a group;
   units that answer different questions do not share a heading.
3. Remove redundant navigation layers. A primary section exposes tabs only when
   two or more secondary views have enough distinct content to justify a tab.
   Group headings exist only when at least one unit sits under them, and a
   single-control heading is dissolved into its parent group.
4. Keep conditional content non-empty. Platform-conditional controls stay inside
   groups that still contain at least one always-visible (or section-visible)
   unit, so desktop, browser-preview, and mobile never render an orphan heading.
5. Preserve semantics while moving presentation. Cross-panel moves reuse the
   existing settings store, capability checks, and labels instead of duplicating
   state or adding preference keys.

## Navigation before and after

The eight primary categories stay the same, but two redundant secondary layers
are removed and two unrelated Security tabs are merged.

| Primary category | Before                                                              | After                                                               |
| ---------------- | ------------------------------------------------------------------- | ------------------------------------------------------------------- |
| General          | 2 tabs: General / Network                                           | 1 page (no tabs): four groups                                       |
| Appearance       | 5 tabs: Theme / Display / Window / Layout / Toolbar                 | unchanged tab count, regrouped contents                             |
| Security         | 6 tabs: Lock / Clipboard / Passwords / Master key / Saving / Expiry | 4 tabs: Lock / Clipboard & passwords / Master key / Saving & expiry |
| Keyboard         | 1 page                                                              | unchanged                                                           |
| Database         | 1 page                                                              | unchanged tab count, backup and entry duplication split             |
| Remote           | 2 tabs: S3 / WebDAV                                                 | unchanged                                                           |
| Integrations     | 4 tabs: KeePassHttp / RPC / URL Overrides / Auto-Type               | unchanged tab count, URL Overrides and Auto-Type regrouped          |
| About            | 1 page                                                              | unchanged                                                           |

Rendered panel states drop from 22 to 19: General no longer has its two states,
and Security drops from six tabs to four while keeping every control.

## Removed or dissolved upper layers

- **General tabs**: `nav.general.general` and `nav.general.network` are removed.
  The General page owns language/startup, files/logs/maintenance, confirmation
  dialogs, and website-icon download settings in one scrollable column.
- **Security tabs**: the `Passwords` tab is folded into **Clipboard & passwords**
  (clipboard group followed by password visibility), and the `Expiry` tab is folded
  into **Saving & expiry** (saving group followed by entry expiry).
- **Appearance · Display headings**: `Confirmation dialogs` moves out to General;
  `Editor & accessibility` is dissolved (data editor moves to Layout fonts,
  screen-reader optimization becomes the sole Accessibility group); `List
  details & links` is dissolved into Entry list & links; the old Entry list &
  buttons, Quick search, and Interface & groups ordering is replaced by Entry
  list & links, Groups & navigation, Quick search, and Accessibility.
- **Security · Lock / Clipboard headings**: `Tray, minimize & focus` is dissolved
  (tray minimization moves to Appearance Window; lock triggers join Lock
  triggers; minimize-after-locking stays with Auto-lock & exit); `Automatic
clearing`, `Privacy & protection`, `Default hiding`, and `Reveal controls` are
  replaced by the two intent groups Clipboard and password visibility.
- **Single-control headings**: `URL Overrides → Enable` is dissolved into the
  single Override rules group; `Database → Backup & duplication` is split into
  Local backups and Duplication & recycle bin so backup settings and duplication
  defaults are not mixed; `Auto-Type → Typing & matching` is split into Timing &
  behavior and Matching & selection.

## Cross-panel and cross-group moves

| Minimal unit                                                                    | Before                                          | After                                                                         |
| ------------------------------------------------------------------------------- | ----------------------------------------------- | ----------------------------------------------------------------------------- |
| `showRefPPlhConfirmDialog`, `showCmdUriConfirmDialog`, `showDbOpenUnkVerDialog` | Appearance · Display · Confirmation dialogs     | General · Confirmation dialogs (capability/platform disabled rules preserved) |
| `DataEditorSettings` (preview word wrap, font family/size/styles/reset)         | Appearance · Display · Editor & accessibility   | Appearance · Layout · Fonts & text editor                                     |
| `showDetailOnSelect` detail auto-show toggle                                    | Appearance · Toolbar · Visibility & behavior    | Appearance · Layout · Detail pane                                             |
| `iconOnlyButtons` toolbar icons-only toggle                                     | Appearance · Display · Entry list & buttons     | Appearance · Toolbar · Visibility & buttons                                   |
| `hideCloseDatabaseButton`                                                       | Appearance · Display · Entry list & buttons     | Appearance · Toolbar · Visibility & buttons                                   |
| `showFullPathInTitle`                                                           | Appearance · Display · List details & links     | Appearance · Window · Window appearance                                       |
| `minimizeToTray` tray-minimize toggle                                           | Security · Lock · Tray, minimize & focus        | Appearance · Window · Startup & tray                                          |
| `lockOnMinimizeToTray`, `lockOnFocusLoss`                                       | Security · Lock · Tray, minimize & focus        | Security · Lock · Lock triggers                                               |
| `disableSaveIfNotModified`                                                      | Appearance · Display · Entry list & buttons     | Security · Saving & expiry · Saving & closing                                 |
| `lockAfterAction` ("Lock after copy")                                           | Security · Clipboard · Privacy reorganized tail | Security · Clipboard & passwords · Clipboard                                  |
| `optimizeForScreenReader`                                                       | Appearance · Display mixed with editor controls | Appearance · Display · Accessibility                                          |
| `toolbarHelp` description                                                       | Appearance · Toolbar · Visibility & behavior    | Appearance · Toolbar · Toolbar buttons                                        |
| `recycleBinCollapse`                                                            | Database · Backup & duplication                 | Database · Duplication & recycle bin                                          |
| Auto-Type timing card / keyboard-layout / picker columns / advanced commands    | Auto-Type · Typing & matching                   | Auto-Type · Timing & behavior                                                 |
| Auto-Type keyboard layout supported flag                                        | Auto-Type · Typing & matching                   | Auto-Type · Timing & behavior                                                 |

`showGroupSeparators` still controls whether the Appearance Theme List
separators group is rendered, so Theme intentionally has one or two groups.

## Final group inventory

Every heading below is bilingual (`en.ts` / `zh-CN.ts` exact key parity) and a
direct child of the panel's single `.settings-scroll` grid. Settings remain in
their existing components and persistence paths.

| Panel / section                  | Groups in order                                                                                                        | Minimal units grouped                                                                                                                                                                                                                                                                                                               |
| -------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| General                          | Language & startup; Files, logs & maintenance; Confirmation dialogs; Website icons                                     | language segmented control + remember-last-database; recent-files card + logging card + maintenance-results dialog + auto-reload changed files; three confirmation toggles; favicon auto-save + download concurrency                                                                                                                |
| Appearance · Theme               | Theme colors; List separators (conditional)                                                                            | theme mode + custom palette editor + saved custom themes + color pickers; group separator color                                                                                                                                                                                                                                     |
| Appearance · Display             | Entry list & links; Groups & navigation; Quick search; Accessibility                                                   | field-reference display keys + descriptions + alternating rows/color + auto-fit columns + mobile columns + URL copy; group icon/chevron/connector lines + list grouping + parent-group selection + subgroup entries; search focus behavior + quick-find filters + password search + expanded references; screen-reader optimization |
| Appearance · Window              | Startup & tray; Window behavior (desktop/auto-type); Window appearance                                                 | desktop startup keys + minimize-to-tray + desktop tray click/gray/hidden-only toggles; drop/minimize after copy + escape action + conditional auto-type minimize; always-on-top + opacity + window effect + full-path title                                                                                                         |
| Appearance · Layout              | Detail pane; Fonts & text editor; List density                                                                         | pane position radio group + detail auto-show toggle; display standard/password fonts + font-size sliders + data-editor preview font card; density sliders with explanatory note                                                                                                                                                     |
| Appearance · Toolbar             | Visibility & buttons; Toolbar buttons                                                                                  | show toolbar + labels-only/icon-only + hide Close Database; toolbar help + ordered 18-button visibility/side/separator editor                                                                                                                                                                                                       |
| Security · Lock                  | Lock triggers; Auto-lock & exit                                                                                        | system lock capability toggles + lock-on-minimize-to-tray (coupled to tray minimize) + lock-on-focus-loss; auto-lock range + desktop global idle/exit-instead rules + minimize-after-locking                                                                                                                                        |
| Security · Clipboard & passwords | Clipboard; password visibility                                                                                         | clear timeout + clear-on-lock + no-persist + viewer ignore-format + desktop clear-on-exit + lock-after-copy; remember main-window hiding + separate entry-window hiding + hide-in-entry-window + reveal empty data + reveal source                                                                                                  |
| Security · Master key            | Expiry & forced change; Key files (desktop); Unlock & validation; Change master key                                    | recommendation/forced expiry cards; desktop key-file search + removable-media search; master-key tries + repeat-only-when-hidden + weak-key warning + remember password; master-key change form (unmounted outside the tab)                                                                                                         |
| Security · Saving & expiry       | Saving & closing; Entry expiry                                                                                         | auto-save after edit + auto-save on close + disable Save when unchanged; default expiry days + show expired on open + expiry-soon days                                                                                                                                                                                              |
| Keyboard                         | Global hotkeys; In-window shortcuts                                                                                    | global hotkey profiles/chords; in-window action bindings                                                                                                                                                                                                                                                                            |
| Database                         | Save location; Export & import; Local backups; Duplication & recycle bin; Encryption & file format; password generator | save directory card; export post-actions + parent groups + master-key-spec + import status; local backup card; duplication options card + recycle-bin collapse; KDF/cipher/compression/file extension; generator sliders/charsets/profiles                                                                                          |
| Remote · S3 / WebDAV             | Profile; Connection & credentials; Sync & backup                                                                       | protocol profile rows; protocol connection/credential fields; sync/backup behavior                                                                                                                                                                                                                                                  |
| Integrations · KeePassHttp       | Service; Authorized clients                                                                                            | service enable/port/status; authorized client rows                                                                                                                                                                                                                                                                                  |
| Integrations · RPC               | Service; Sessions & access; Connection guide                                                                           | service configuration; sessions/access controls; connection guide                                                                                                                                                                                                                                                                   |
| Integrations · URL Overrides     | Override rules                                                                                                         | global template enable + template input + built-in scheme table + custom override rows                                                                                                                                                                                                                                              |
| Integrations · Auto-Type         | Timing & behavior; Matching & selection; Safety; Excluded windows                                                      | timing card + keyboard-layout toggle + picker columns + advanced commands; matching keys; safety keys; excluded-window filter editor                                                                                                                                                                                                |
| About                            | (none)                                                                                                                 | single version/stack/license card                                                                                                                                                                                                                                                                                                   |

## Invariants and verification seams

- No setting key or persisted schema changed. `SecuritySettingsSection` is the
  only TypeScript type change: `"lock" | "clipboard" | "masterKey" | "saving"`
  replacing six values; standalone `SecuritySettingsPanel` still defaults to
  `section="all"` and preserves all existing controls.
- Capability effects remain unchanged: `autotype_window_supported` is now also
  queried by General to gate the reference-confirmation toggle; Appearance keeps
  tray capability gating; Security keeps lock/clipboard/global-idle/char-picker
  capability gates. Browser/mobile disabled states are preserved.
- The Security lock-on-minimize-to-tray control keeps
  `disabled={!security.minimizeToTray}` and lives in the Lock triggers group;
  its source toggle now lives in Appearance Window and still writes
  `security.minimizeToTray`.
- Master key change remains conditionally mounted only for its section, so
  leaving that tab unmounts and clears the form.
- All group headings remain direct grid children of `.settings-scroll` with at
  least one card between adjacent headings. The regrouping introduces no new
  token, layout metric, or primitive; a follow-up narrow-layout correction lets
  `.toolbar-order-item` wrap and keeps `.order-actions` right-aligned.
- `tests/settings-grouping.test.mjs` locks the navigation counts, group order,
  cross-panel moved controls, obsolete key removal, and replacement bilingual
  headings. Existing `i18n`, component-contract, tray-capability, and Auto-Type
  tests continue to cover parity, disabled gates, and persistence.

## Verification ownership

Implementation and structural coverage live in the development worktree.
Rendered acceptance is recorded separately in
`docs/SETTINGS-GROUPING-REDESIGN-VERIFICATION-20261218.md` after the isolated
browser matrix and real-input checks complete; this document does not claim
those results on its own.
