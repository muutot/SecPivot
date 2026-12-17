# Font size units

Status: developed and prepared for the next combined milestone. The current
named-family frozen verification does not include this source. No broad TODO is
checked; the sole verifier owns execution, formatting, build and actual UI.

`DataEditorFont` and `DisplayFont` add `sizeUnit: "px" | "pt"`, default `px`.
Rust stores their size as `f64` with container defaults; legacy integer JSON
loads unchanged in pixels. Existing `FontSizes` remains integer pixels.
Zero inherits the existing UI base or secondary preview size in both units.
Explicit UI/password sizes remain 8–20px or 6–15pt; attachments remain 8–32px
or 6–24pt. Pixel values are integers; point values are arbitrary finite decimals.
This preserves the approved compact size envelope.

The local official KeePass source in the XML comparison workspace uses
`AceFont.Size` as `float`, default 8.25, and `GraphicsUnit.Point`; its `ToCss`
retains the numeric value and unit. This implementation extends the previous
pixel-only contract with points. It does not implement every GraphicsUnit or
the complete AceFont font-style and installed-font selection contract.

`utils/font-size.ts` owns unit admission, size bounds, CSS conversion, conversion
between saved units and plain decimal parsing. A point draft has a 32-character
bound, refuses control/line separators, exponent/hex/comma/negative syntax and
accepts zero or an in-range decimal. Quarter-point arrows are an input aid;
Apply accepts valid decimals between those steps as well.

Unit changes submit size/unit together. Pixels to points multiply by 0.75;
points to pixels convert with the CSS absolute-unit ratio and round to the
nearest bounded integer. Zero stays zero. Invalid TS updates retain a complete
normalized fallback size/unit pair, preventing a valid pixel fallback from
being reinterpreted in points. Invalid native sizes become zero; unknown string
units normalize to pixels and wrong JSON types still fail deserialization.

Standard points convert to pixels before the existing bootstrap base-size
tokens. Password tokens and plain-text attachment preview emit validated
numeric `px`/`pt` directly. No new CSS, remote font resource, vault field,
attachment byte mutation, IPC, external editor or credential behavior is added.

The shared `FontSizeSettings` replaces the existing two pixel-only controls;
see `FONT-SIZE-UNIT-LAYOUT.md` for ownership and draft lifecycle. Root owns
schema/helper/rendering, shared references and complete synthetic persistence
fixtures. The layout agent owns that control and its two parent components.
Complete source commits integrate using `git cherry-pick -x`.

Prepared coverage is four helper/normalizer groups, one actual settings-store
and document-bootstrap group, and three native ConfigStore groups. Existing
frontend defaults gain `sizeUnit`; native integer literals become `f64` and
the former fractional-pixel serde rejection remains an explicit normalization
rejection. No original scenario is dropped. Shared control script, parent
Reset/kind/unmount callbacks, cross-window changes, three themes, two languages,
narrow/short layout and computed font size join the next assembled verification.
Native WebView/Android glyph availability and complete AceFont remain open.

## Compact layout currency

The later grouped settings layout adds shared `.font-controls` CSS for the
attachment font card; see `docs/SETTINGS-TOOLBAR-GROUPING.md` for the current
layout. Size/unit parsing, bounds, conversion, draft ownership, persistence and
callbacks are unchanged, and no theme token or palette value is added.
`DisplayFontSettings` retains its stacked rows with the shared detail spacing
guards.
