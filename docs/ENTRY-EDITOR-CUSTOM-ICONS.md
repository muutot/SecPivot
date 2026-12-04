# Entry editor custom icon drafts

## Development scope

Ordinary create/edit now offers the existing database icon picker alongside
the editor's original compact representative built-in choices. The shared `EntryIconDialog` owns
its existing grid, default option, keyboard behavior and modal chrome. No
management callback is supplied: choosing an icon changes only this editor's
draft and preview. Cancel leaves the draft unchanged. Multi-edit now shares the picker through its complete batch patch; see
[ENTRY-BATCH-EDITOR-CUSTOM-ICONS.md](ENTRY-BATCH-EDITOR-CUSTOM-ICONS.md).

The editor captures the source catalog and root UUID when it mounts. A picker
captures its exact owner, source revision, target group and template operation.
Apply requires that owner plus the existing editor/session/epoch/path/root,
read-only, save, template, sequence, secret-readiness, reload and close guards.
Source publication and the reactive blocker effect retire stale pickers.
Retired callbacks cannot apply to or close a replacement picker.

Only a complete UUID matching exactly one captured catalog key is admitted;
matching is case insensitive and the original catalog spelling is retained.
Choosing a built-in always clears the custom draft. If the previous selection
was custom, clicking its native fallback first selects that built-in; clicking
the selected built-in again resets it. Templates now copy their existing custom
UUID and independent built-in fallback, or explicitly select their built-in/default
icon. A failed or stale template read preserves the current draft. The later
contract/source guards are documented in
[ENTRY-TEMPLATE-CUSTOM-ICONS.md](ENTRY-TEMPLATE-CUSTOM-ICONS.md).

## Final save contract

The complete `submit` and `runSave` path calls `onsaved` once. A touched custom
draft sends `EntryInput.customIcon` and omits `icon`; a custom template may also
supply the paired `customIconFallback`. A built-in sends `icon`,
and reset sends `icon: null`; both omit `customIcon`. An untouched icon omits
both keys, preserving the native current icon. There is no follow-up
`setEntryIcon` call or immediate vault mutation. The native/catalog transaction
contract is documented in [ENTRY-INPUT-CUSTOM-ICON.md](ENTRY-INPUT-CUSTOM-ICON.md).

## Theme and ownership gate

The new entrance reuses the shared action `Button` and `EntryIconDialog`.
The existing editor grid and its 33 representative built-in choices are retained;
all 69 numbered choices remain in the shared picker. Header
preview uses the selected UUID from the captured catalog. Underlying panels,
tabs and outer save/close actions are blocked while the nested picker is open.
The editor's entire style block is unchanged: no theme token, color, spacing,
control metric, parallel CSS spelling or grid redesign is introduced.

This independent work owns `EntryEditorDialog.svelte`, two locale keys and this
fixture/document. It does not alter shared picker/service/types/Rust/Page or
existing test assertions. Root owns the matching shared data/security/CSS and
project reference updates at integration, avoiding overlapping agent edits.

## Integration and evidence

The isolated worktree starts from Main
`a18d16e983feb6f4de0857b769b9503a2f72ad27`. Its prerequisite contract is source
`cfdc15c02f4bd7bf76320ae932e8e907b972bbe0`, cherry-picked locally as
`9020cad62af7dc8b147cc76b4b5c1e97d5301110`. Root already has that contract and
must cherry-pick only the later editor feature commit with `-x`.

`tests/entry-editor-custom-icons.test.mjs` prepares seven groups using the
complete production editor script with the real Svelte rune compiler and real
utility modules. Synthetic service boundaries exercise local custom/built-in/
default/cancel/untouched drafts, one pending save, malformed/ambiguous UUIDs,
stale owner/source and readiness refusal, template behavior, and multi patches.
A complete component AST gate covers the shared keyed picker, normal-only
entrance, preserved grid and inert panels.

Only source/Git review is performed for this development commit. Tests,
compiler/parser, formatter, build, native and rendered UI checks are not run
here. The sole verifier runs the latest assembled batch once, including these
sources and the prerequisite contract. Formatting and actual themes/locales/
narrow/short-height/keyboard acceptance remain pending. No TODO is marked
complete by this source-only delivery.
