# Standard and password font decorations (prepared)

This extends the existing independent `general.standardFont` and
`general.passwordFont` settings with `underline` and `strikeout`. Both are strict
booleans, default false, in TypeScript and Rust. Old configuration objects retain
their existing font/size/weight and load both new fields as false. Disabled
overrides retain saved choices; each Reset clears only its own font.

The inspected official `KeePass/App/Configuration/AceUI.cs` and
`KeePass/UI/FontControlGroup.cs` use `AceFont` with family, fractional point size,
bold, italic, underline and strikeout. This development supplies all four styles
for the standard, password and attachment font settings. The existing compact
size bounds, local-name validation/fallback, supported px/pt units and explicit
Apply controls remain. Installed-font enumeration, other GraphicsUnit values,
OverrideUIDefault parity and native WebView/DPI behavior remain separate gaps.

`normalizeDisplayFont` keeps an independent normalized fallback for both flags;
neither truthy strings nor invalid values can enable a line. It reuses the
existing `dataEditorTextDecoration` projection under the display-specific export
`displayFontTextDecoration`. Only `none`, `underline`, `line-through` and
`underline line-through` reach CSS. The common family/size normalizer retains
its complete existing body; each font owns its decoration fields explicitly.

`applyDisplayFonts` publishes canonical `--font-standard-decoration`,
`--font-password-decoration` and `--font-standard-link-decoration` tokens.
Disabled overrides remove their inline tokens. The standard decoration dataset
is true only for an enabled override with at least one line; default/reset
therefore leave existing link and emphasis styling active. Hovered/focused links
retain underline alongside an enabled strikeout.

The global rule decorates semantic text surfaces instead of the document or
layout containers. Password and attachment text, their descendants, and text
ancestors containing them are excluded, because a descendant `none` cannot
cancel an ancestor's propagated decoration. Current password owners are the
shared TextField, detail edit/read value, entry-table password column, history
masked value and the settings sample. With password override disabled these
owners follow the standard line style; with it enabled they use the independent
password token, including explicit `none`. Attachment `pre.preview-text` retains
its independent inline projection. No display type, spacing, color or font-size
token is changed for isolation.

The UI agent owns only DisplayFontSettings and
`docs/DISPLAY-FONT-DECORATION-LAYOUT.md`. It uses the existing bilingual style
labels and compact setting-row/Toggle primitives. Root owns schemas, renderer,
existing fixture contracts and shared references. Complete source commits are
integrated with `git cherry-pick -x`; Main's pre-existing settings-card/reference
differences and untracked lockfile are preserved.

Three added frontend groups are prepared in `tests/display-font.test.mjs`:
strict legacy/fallback admission; all independent style pairs and removal of
stale tokens; and actual store save/reload/bootstrap with independent Reset and
neighbor preservation. The existing real storage-event case additionally
covers style publication and malformed-field fallback. Existing bodies and
assertions remain apart from explicit new default fields and that extension.
The attachment isolation fixture now expects independently normalized display
flags as the schema intentionally supports them, retaining all previous
attachment invalid-value combinations. Two native ConfigStore groups cover
legacy/default and wrong-type admission, all 16 standard/password style pairs,
fractional points, disable and both resets without changing attachment/wrap or
base typography.

Root performs source/Git/static AST review only. These are prepared counts, not
passing acceptance. The sole verifier owns the next assembled full verify and
one build including size units, both decoration extensions and final family/
Select repairs. Actual UI must check standard text and password/attachment
isolation, independent false, default/reset link behavior, local-name/point
draft retention, keyboard/touch and themes/locales/narrow/short windows. Any
real failure goes to an independent repair agent. No broad TODO is checked.
