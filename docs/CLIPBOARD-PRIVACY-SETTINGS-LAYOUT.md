# Clipboard privacy settings layout

`SecuritySettingsPanel.svelte` adds two compact `SettingToggleCard` controls to
the existing Clipboard section, also visible under the combined `all` section.
They bind `security.clipboardNoPersist` and
`security.useClipboardViewerIgnoreFormat` through the existing generic `change`
handler, with each gesture updating only its matching boolean. Root owns their
strict TypeScript/Rust boolean contracts, true defaults, normalization,
save/reload behavior and the native clipboard metadata implementation.

The first card uses Root's `security.clipboardNoPersist` and
`security.clipboardNoPersistDesc` bilingual keys to describe the request to
exclude copied data from Windows clipboard history and cloud synchronization.
The second uses `security.useClipboardViewerIgnoreFormat` and
`security.useClipboardViewerIgnoreFormatDesc` to describe the ignore-format
request understood by supporting third-party clipboard managers. These are
requests to the system or manager; the descriptions must not promise that every
manager observes them. Root applies the metadata to the relevant Win32 text and
entry-binary clipboard writes. The panel neither reads nor writes clipboard
content and never accesses vault fields or keys.

Both controls start disabled. An independent effect follows the panel's
existing capability-query pattern: only a desktop Tauri runtime invokes the
argument-free `clipboard_privacy_supported -> boolean` command. The response
enables the controls only for literal `true`, and an effect-local `disposed`
guard refuses replies after retirement. Native Windows reports support; other
platforms return false. Browser/mobile never issue this query, false or invalid
responses leave the cards disabled, and invocation failure leaves the initial
disabled state without exposing exception details. Existing saved checkbox
values remain visible while capability is pending or unsupported.

The theme-token gate reuses `SettingToggleCard`, its existing `copy`/`eye-off`
icons, label/description hierarchy and accessible Toggle labels. The existing
settings scroll region owns both new cards. No CSS, theme variable, spacing,
fixed width, input primitive or extra scroll owner is introduced. Long translated
descriptions use the current card wrapping at narrow widths. The existing
Clipboard clear deadline, clear on lock, clear on exit and lock after action
controls keep their handlers and capability behavior. Other sections, password
visibility/remember controls, panel props, shared subscription and styles remain
unchanged.

The sole verifier's next assembled privacy batch should exercise both
independent combinations and true defaults in Security > Clipboard and `all`.
Check late capability success after unmount, pending/error/false/invalid replies,
browser/mobile/non-Windows disabled controls and a fresh mounted Windows query.
Confirm each enabled switch writes only its own strict boolean and values
survive save/reload. Include the old clear/exit/lock controls and other security
sections, keyboard labels, English/Chinese, dark/light/custom, 320px width and
short windows. Native text and entry-binary metadata evidence belongs to Root's
shared contract verification; this UI document does not assert actual operating
system or third-party manager behavior.

This independent worktree starts at Main
`220ee697ea0b84dc313a05e0dd6414dbb9e049fb` and owns only the panel and this
focused document. Root owns the new types, defaults, Rust fields, command,
locales, existing fixture adapters and shared reference currency. The currency
gate assigns matching settings/security/contract/structure reference updates to
Root's complete integration commit; no existing test or shared reference changes
are made here.

Only source/Git review and `git diff --check` are performed here. Tests,
compiler/parser, formatter, check, build and actual UI remain with the sole
verifier after full commit integration through `cherry-pick -x`. This later
privacy feature stays outside the current installed-font catalog freeze. No
broad TODO or full clipboard-manager interoperability item is marked complete.
