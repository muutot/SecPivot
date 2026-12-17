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

The entrance reuses the shared action `Button` and `EntryIconDialog`. The
existing 9-column compact grid and its 33 representative built-in choices are
retained; all 69 numbered choices remain in the shared picker. The chooser is
the trailing `.icon-library-slot` inside `.icon-grid` after every choice, flush
with the final icon row's right edge. It spans the unfilled columns (3
normally, 2 when the initial custom-icon shortcut occupies the first cell) and
becomes a full-width right-aligned row at viewport widths ≤520px, where the
grid also uses `minmax(0, 1fr)` tracks and zero-min-width options to prevent
narrow overflow. The shared action button keeps the 30px row height and wraps
to at most two lines, with 6px inline padding (4px in the two-column compact
slot). Header preview uses the selected UUID from the captured catalog.
Underlying panels, tabs and outer save/close actions are blocked while the
nested picker is open. Existing semantic tokens, radii and control silhouettes
are reused; no color, parallel token, glyph size or tertiary hierarchy is added.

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

## Compact trailing icon action

The shared chooser button now renders after `{#each KEEPASS_ICON_CHOICES}` as
the last child of the same `.icon-grid`. `--icon-library-span` spans the
remaining final-row columns (3 for the 33 choices, 2 when an existing custom
icon adds the 34th option). The slot right-aligns the shared action button flush
with the grid edge; its DOM position follows the icons so keyboard order matches
the visual row. At ≤520px the slot drops to its own last grid row and stays
right-aligned, while `repeat(9, minmax(0, 1fr))` and `.icon-option { min-width:
0 }` let the existing nine columns shrink inside the narrow modal instead of
overflowing. The button remains 30px high and wraps only when required (English
wraps to two lines in the two-column custom slot).

The existing draft/picker guards, disabled condition, `EntryIconDialog` markup
and modal hierarchy are unchanged. `tests/entry-editor-custom-icons.test.mjs`
extends the complete-component AST gate to require the slot inside `.icon-grid`,
its span custom property and the chooser following the choices loop. A
production-preview browser check covered 34 scenes across Chinese dark/Chinese
light/English dark, new-entry and custom-icon edit (34 options), and widths from
1264px down to 320px: zero overflow, clipping, collisions or off-grid right
edges; Tab moved from the last icon to the chooser; a real click opened the
nested picker (including the custom icon group) and Escape closed it.
