# Bounded WMF META_EXTTEXTOUT Dx arrays

Development source, 2026-12-19. This extends the existing horizontal
`META_EXTTEXTOUT` admission with its optional `Dx` character-origin advance
array. Native decoding continues to play the original metafile through
private-memory GDI+; application code does not shape, measure or rasterize
glyphs.

## Official record basis

Microsoft [MS-WMF] section 2.3.3.5 defines `META_EXTTEXTOUT` (`0x0A32`) with
signed 16-bit Y and X origins, a 16-bit `StringLength`, a 16-bit `fwOpts`
field, an optional 8-byte rectangle when `ETO_OPAQUE` (`0x0002`) or
`ETO_CLIPPED` (`0x0004`) is present, the string, an optional alignment byte
when the string length is odd, and an optional `Dx` array. When present, `Dx`
contains one signed 16-bit value for every string character. Each value is
the distance in logical units between the origins of adjacent character
cells.

The record does not encode a separate presence flag for `Dx`. Its exact
length distinguishes the two forms: after the aligned string, a record either
ends immediately or contains exactly `StringLength` signed 16-bit advances.
All existing origin, option, rectangle and string rules remain unchanged:
`fwOpts` is zero, opaque, clipped or their combination; a rectangle has
positive width and height; strings contain one through 4096 single-byte
characters with C0 controls and DEL refused; and every other record field
matches the existing WMF header, frame and object rules.

## Admission and work

After the string and its optional alignment byte, admission accepts either
zero extra bytes or exactly two bytes per string character. Incomplete
advance arrays, extra entries and trailing bytes refuse the complete
metafile. Every advance is read as a signed 16-bit value, so the complete
`-32768..=32767` field domain remains available without an artificial ceiling.
Zero, negative and endpoint advances are valid; normal canvas and clip handling
remain authoritative.

The text record keeps its existing charge of eight primitive-work units plus
four units per character. The per-character charge covers the individually
validated advance entry, so adding `Dx` does not change aggregate or joint
canvas/work limits. Placeable WMF uses its explicit bounds, and ordinary WMF
still requires one explicit stable recorded frame; `META_EXTTEXTOUT` with
`Dx` participates in that frame observation like the no-array form.

## GDI and GDI+ evidence

Live Windows probes compared GDI `PlayMetaFile` with GDI+ private-memory
`Metafile` playback on 96 by 48 placeable WMFs using an Arial font at -24
logical height and red foreground pixels. The control without `Dx` produced
394 changed pixels; a three-character positive array `[10, 14, 12]` produced
366 pixels and changed 412 pixels relative to the control. A signed
two-character array `[-4, 18]`, a single-character array `[15]`, a
zero-only array `[0, 0, 0]` and the endpoint array `[-32768, 32767, 0]` all
produced exact GDI/GDI+ equality (`differences=0`, `maxDelta=0`).

The same exact equality held for both `ETO_OPAQUE` and `ETO_CLIPPED`, and for
their combination, with the existing nonempty rectangles. GDI+ playback of
the ordinary recorded-frame WMF with `Dx` was also pixel-identical to the
placeable form. Probe source and fixtures are retained in
`C:/Users/admin/.codex/visualizations/2026/11/27/01a21f50-40c7-7291-af72-ec6312b310c0/wmf-exttextout-dx-probe-20261219`.

## Prepared tests

Portable tests cover odd, even and single-character strings; positive,
negative, zero and signed 16-bit endpoint advances; all four rectangle/option
combinations; unchanged work charges and aggregate/joint limits; stable
ordinary-WMF frames; and rejection of incomplete, extra and trailing advance
arrays plus invalid rectangles and text controls.

Windows private-memory tests decode `Dx` arrays with transparent text, a
zero-only array, an opaque rectangle and a clipped rectangle, checking exact
opaque background, transparent surroundings, visible foreground pixels and
ordinary recorded-frame equality. The sole verifier owns formatting,
compilation, tests and final acceptance; real failures go to an independent
repair agent.

Primary references: Microsoft [MS-WMF] sections 2.3.3.5
`META_EXTTEXTOUT`, 2.1.2.2 `ExtTextOutOptions` and 2.2.2.18 `Rect Object`;
Win32 `ExtTextOutA`; and live Windows GDI/GDI+ private-memory probes.
