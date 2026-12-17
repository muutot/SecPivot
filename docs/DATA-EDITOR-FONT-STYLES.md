# Attachment text font styles

Status: developed and prepared for the next combined font-size milestone.
This source is outside the frozen named-family batch; the sole verifier owns
formatting, execution, build and actual UI. No broad TODO is checked.

`DataEditorFont` adds strict `underline` and `strikeout` booleans with false
defaults in TS and Rust. Container defaults load old files without these
fields. Actual settings save/reload preserves them alongside family/name,
size/unit, bold and italic. Font Reset restores the entire attachment font;
standard/password fonts and word-wrap remain independent.

The inspected official `AceFont.ToCss` combines the `Underline` and `Strikeout`
flags as `underline line-through`, or either flag alone, and emits `none` with
defaults. `dataEditorTextDecoration` returns exactly those four code-owned
values for the plain-text preview's `text-decoration-line`. No input string
can supply CSS, and no attachment byte, external-editor option or vault field
changes. Other preview modes keep their existing behavior.

`normalizeFontPresentation` owns the existing common family/name/size/unit/
bold/italic normalization. `normalizeDataEditorFont` adds attachment-only style
defaults and strict caller-fallback handling. `normalizeDisplayFont` consumes
the common helper so the new attachment fields cannot leak into its TS/Rust
schema. Standard/password underline and strikeout are implemented too: both font schemas carry `underline` and `strikeout` with false defaults in TS and Rust, `DisplayFontSettings` exposes both toggles, and `displayFontTextDecoration` reuses the same four code-owned `dataEditorTextDecoration` values so no input string can supply CSS. Complete AceFont remains open for the remaining axes (fractional point size and DPI).

Both settings entry points use `DataEditorSettings` with two existing compact
row/Toggle controls. Each submits one complete normalized font object. The
approved semantic controls and preview chrome remain; no CSS, token, color or
fixed width is added. The actual source-value guards in `FontFamilySettings`
and `FontSizeSettings` preserve pending name/point drafts across these style
changes. Source changes and existing keyed Reset/unmount still retire drafts.

Prepared coverage is one strict/default/isolation frontend group, one actual
settings-store/save/reload/reset group and two native ConfigStore groups. All
four style combinations, old files, malformed booleans, independent display
preferences, point size/name retention and Reset are covered by those fixtures.
Existing complete frontend/native scenarios retain their oracles; expected
attachment objects gain the two false defaults. Root reviews source/Git and
static syntax only, then integrates complete commits with `cherry-pick -x`.

The next sole-verifier batch should combine size units, both source-value draft
guards and these styles. Actual Appearance and nested preview settings should
exercise all four decoration combinations, Apply/Reset/draft preservation,
computed `text-decoration-line`, unchanged long-text preview bytes, both
word-wrap modes, keyboard controls, three themes, two languages and narrow/
short windows. Real native WebView/Android and complete AceFont remain outside
this prepared evidence.

## Compact layout currency

`DataEditorSettings` now wraps its shared controls in a responsive
`.font-controls` flex layout owned by `settings-shared.css`; see
`docs/SETTINGS-TOOLBAR-GROUPING.md` for the full layout description. In the
default state font family, size unit and pixel size share the first row and
wrap at narrow widths. The custom-family detail is a wide item after the
family field that shares its row when width allows and wraps below when space
is tight; the point-size detail follows the unit field and shares a row when
it fits. Both keep label, input, actions and helper/warning notes in
DOM order; the four style toggles use an auto-fit grid with Reset trailing the
row. The earlier statement that no CSS or fixed width was added describes the
original stacked rows. Controls, labels, values, draft/Apply guards, Reset
behavior and persistence are unchanged. `DisplayFontSettings` keeps its
stacked rows and the shared detail spacing guards.
