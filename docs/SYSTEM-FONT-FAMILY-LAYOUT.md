# Installed font family selection layout

`FontFamilySettings.svelte` adds an installed-font action beside Apply only in
custom mode when `getSystemFontFamiliesSupport(): boolean` reports a Windows
Tauri runtime. The manual local-name input remains available on every platform.
`SystemFontFamilyDialog.svelte` calls
`loadSystemFontFamilies(): Promise<readonly string[] | null>` on each fresh
opening. Native `null` is the final unsupported result. Root owns the service,
the Windows GDI background worker behind `list_system_font_families`, complete
catalog admission and bilingual strings. The service admits at most 4096 unique
sorted names under the existing 128 UTF-16 local-name bound and publishes a
frozen readonly catalog. The dialog copies that catalog into its own lifetime;
neither component caches it across openings or persists it.

The dialog shows a control-size search field, matching count and at most 48
names per page. Search uses trimmed, case-insensitive substring matching. A
changed search or page clears the selection; repeating the same search retains
it. Initial selection uses the draft captured at opening and moves to its exact
catalog page when present. Empty catalogs, unmatched searches, unsupported
platforms and loading have separate local messages. Loader failure displays
generic translated Feedback and Retry without rendering exception details.

A compact selected-font sample occupies its own row in the existing modal
footer, so long catalog scrolling keeps the effect available beside the dialog
actions. It appears only when the current, unfinished dialog has an admitted
selection on its visible page (`canChoose`). The example uses only Root's fixed
translated `settings.systemFontSample` text; `settings.systemFontPreview` is
separate UI-font explanation. Only the sample span receives
`style:font-family={localFontFamilyCss(selected)}`. That existing helper quotes
the complete local name, escapes punctuation and provides system-ui/sans-serif
fallback. Search, page changes and retired dialog props hide the sample through
the existing selection guard. Previewing does not change the draft, Apply or
global font, and reads no vault fields or attachment text.

The listbox has one Tab target and uses an active descendant for the selected
option. Individual option buttons have `tabindex=-1`. Arrow keys, Home and End
move within the current page; Page Up and Page Down change page; Enter chooses
the current admitted selection. Selection requires both exact membership in
the visible page and the existing local-name predicate. Composition, modified
and already-handled keyboard events are ignored. Numeric row selectors reveal
keyboard selections within the shared modal body scroll region. The dialog adds
no global keyboard handler or Escape scope: `ModalShell` owns nested Escape,
focus trapping, focus restoration and short-window fallback scrolling.

Choosing a font only normalizes and fills the parent's local draft and marks it
touched. The existing Apply action is the sole saved-setting write. Cancel,
the close button and Escape preserve the draft text, touched state and warning,
including an invalid draft. Choose and Cancel finish the dialog once and retire
pending requests before invoking their captured callback.

Each parent opening receives a plain owner identity plus a captured saved
family/name tuple. Selection refuses an old owner, a replaced saved tuple or a
disposed component, including before the source-sync effect flushes. A true
saved tuple change, direct preset gesture or disposal retires the dialog.
Same-value parent object replacements after size or style writes retain the
draft and active dialog. The keyed callback gives every reopening a fresh
component and native query. The conditional key and child props tolerate the
parent becoming null during retirement. The child separately captures its
initial value and both callbacks; changed values/callbacks, superseded requests,
completion and disposal reject late catalog results and actions. Equal-value
coarse props invalidation retains that child's catalog and selection.

The theme-token gate reuses `setting-row`, `settings-label`, `settings-note`,
control-size `TextField`, `Button`, inline `Feedback` and scrollable large
`ModalShell`. Option colors use `--text-primary`, `--hover-bg`, `--selection-color`
and `--card-bg`; size and radius use the existing settings tokens. Names wrap
within the available width. Parent actions wrap, and pagination takes a wrapped
footer row so Cancel and Choose remain reachable. The sample reuses the current
border/card/text/radius/base-font-size tokens, wraps within its row and leaves
the explanation in the existing settings-note typography. The shared modal's
body scroll and short-window outer fallback remain the only scroll owners. No
token alias, fixed input column, ancestor layout rule or font-file access is
added.

Eleven prepared groups in `system-font-family-dialog.test.mjs` retain complete
production scripts and actual `$props` declarations for both components. Only
language and unique-ID bindings are substituted before exporting fixture access.
Incoming getters share an actual Svelte client parent-object source, with the
original local-name helper and translations. The groups cover the full 4096
catalog, pagination, Unicode search, keyboard navigation, once-only actions,
unsupported/empty/error/retry, superseded and retired requests, actual dialog
value/callback replacement, manual fallback and connected draft/Apply behavior.
They also distinguish equal parent invalidation from saved tuple changes,
preset gestures, reopening and disposal. No markup or handler fragments are
mirrored, and the seven existing family fixture bodies remain unchanged here.

The sole verifier's later assembled batch should include these actual scenes:

| Scene                              | Expected observation                                                                                                                                                                                                  |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Three font settings                | Attachment, standard and password custom-family controls share the picker; choosing fills only that draft, and Apply saves only the selected font.                                                                    |
| Both attachment entries            | Appearance settings and the nested attachment-font dialog retain the same draft/save contract without modifying attachment bytes.                                                                                     |
| Draft and source lifetime          | Valid/invalid drafts survive Cancel and equal-value size/style writes; Reset, font kind replacement, disable, preset change and close retire the old dialog.                                                          |
| Delayed loader and fresh reopening | Cancel, source replacement or close rejects late success/error; reopening queries a fresh catalog and old callbacks cannot affect it.                                                                                 |
| Search and keyboard                | Search, empty/no-match states, 48-entry pages, initial page, Arrow/Home/End/Page keys, Enter and repeated closing retain visible selection and nested focus ownership.                                                |
| Selected-font sample               | The current visible-page selection changes only the fixed sample's local font; the explanation retains the UI font. Long catalog scrolling keeps the footer sample reachable, and cleared/retired selection hides it. |
| Fallback and retry                 | Browser/non-Windows retain manual entry; native null shows unsupported; generic failure offers Retry and never publishes exception text.                                                                              |
| Locales, themes and size           | English/Chinese, dark/light/custom, long names, 320px width and short windows retain contrast, wrapping, reachable actions and keyboard selection reveal.                                                             |

This independent unit starts at Main
`3bb08a5217da7ea288d60b5fa1a81121af21b56e`. Root's service/API source is
`a77eb42d9299f66b0d3d4e6308bc11521d8c7460`, integrated into Main as
`7dd2552391d34bd3c9c273462302e3e611ef0ac8`. The documentation currency gate
assigns shared structure/settings/theme/contract reference updates to Root's
complete integration commit. This worktree owns only the two UI components,
this focused document and the new fixture file. Root also owns the existing
family fixture import adaptation, without changing its seven original bodies.

Only source/Git review and `git diff --check` are performed here. Tests,
compiler/parser, formatter, build and actual UI remain with the sole verifier
after integration through a complete `cherry-pick -x` commit. This later feature
is outside the current font-size/style freeze. Prepared source does not close
platform/font-editor parity or any broad TODO.

The sample continuation starts at UI source
`ae213c56fdf2e38c4416de3ad674b9179db4e2e5` and owns only the dialog and this
document. Root owns the two new locale keys and shared reference currency. The
existing fixture already imports the real helper namespace; its complete eleven
bodies and entire file remain unchanged. No redundant markup-mirroring test is
added for this reversible sample. Source/Git review and whitespace checking
remain the only local checks; the catalog composition has not frozen, and the
sample joins that same single assembled verifier batch.
