# Display font decoration settings layout

Appearance > Layout renders `DisplayFontSettings` twice, for `standardFont`
and `passwordFont`. Each enabled custom-font card adds Underline and Strikeout
after the existing Bold and Italic rows. Both use the shared compact Toggle,
`setting-row` and `settings-label` primitives. The existing bilingual
`settings.previewFontUnderline` and `settings.previewFontStrikeout` keys supply
visible labels and accessible names prefixed by the current font card title.

Each switch calls the existing generic `change` handler once with its boolean.
That handler publishes the complete normalized font for the current `kind`,
preserving the saved family/name, size/unit, weight, italic and other decoration.
The two decorations are independent; their four combinations are admitted by
Root's strict boolean contract, with both defaults false. Disable hides the
controls through the existing `font.enabled` condition and retains saved fields.
Reset continues to copy `DEFAULT_DISPLAY_FONT` into only the selected kind and
increment its existing local reset key, clearing both decorations and drafts.

The complete script and existing font controls are unchanged. The family and
size controls retain their nested `kind` and `fontReset` keys. Decoration writes
do not add keys or change either source tuple, so their existing source snapshot
guards must retain unapplied font-name and point-size drafts across the shared
parent font-object update. Reset, kind replacement, disable and close still
retire the corresponding child controls through the existing ownership path.

The sample span, password-font marker, standard base-size binding and sample
accessible label are unchanged. Root owns actual standard/password decoration
projection through the common font tokens and semantic text endpoints. Password
decoration follows standard when its override is disabled and uses its own
none/underline/line-through value when enabled. Attachment text owns its separate
font decoration; Root's standard projection excludes password/attachment text,
their descendants and semantic ancestors containing those surfaces.

The theme-token gate reuses the existing card, row, label and Toggle. No CSS,
inline decoration, token alias, fixed width or ancestor layout rule is added.
The two rows keep the current vertical layout and existing scroll owner.

The sole verifier's next assembled size/style batch should exercise the actual
Settings > Appearance > Layout path for both font cards. Cover each decoration
alone, both together and neither; toggle custom-font enablement; confirm each
sample and ordinary/password semantic text use the intended projection. With
unapplied named-font and valid/invalid point-size drafts, change each decoration
and confirm text plus touched/warning state remain. Then use Reset, disable and
close/reopen to confirm retirement and the selected-font default without changing
the other font or attachment preferences. The existing complete-parent component
fixture should retain its separate live kind-replacement retirement coverage.
Include saved/reloaded booleans, keyboard operation and accessible names,
English/Chinese, light/dark/custom, large fonts, 320px width and short windows.

This unit starts at Main `26e5dd5f3b7c527b6b104db24fd18608b69df272` and owns only
`DisplayFontSettings.svelte` and this document. No markup-mirroring fixture is
added for the two reversible rows; existing generic handlers and key ownership
are unchanged. Root owns types, Rust/defaults/schema, normalizers, rendering,
locales, existing fixture expectations and shared references. The documentation
currency gate assigns those shared contract/reference updates to Root's complete
integration commit.

Only source/Git review and `git diff --check` are performed here. Tests, compiler,
formatter, build and actual UI remain with the sole verifier after the complete
overlay is assembled. This later feature is outside the current named-font
freeze; earlier bounded acceptance does not prove these new settings or rendering.
No broad TODO is marked complete.
