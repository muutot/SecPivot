# Bounded EMF text and fonts

Development source, 2026-12-19. This admits a narrow classic EMF text subset:
fonts created by `EMR_EXTCREATEFONTINDIRECTW` across the short `LogFont`, fixed
`LogFontPanose`, and variable-axis `LogFontExDv` layouts, their selection and
lifecycle, bounded rotation values, stock font selection, `EMR_EXTTEXTOUTA`,
and `EMR_EXTTEXTOUTW` with `ETO_OPAQUE`, `ETO_CLIPPED` and `ETO_PDY` paired
character advances. The native decoder continues to play the original
metafile with private-memory GDI+; application code does not measure, shape or
rasterize glyphs.

## Font record and ownership

Microsoft [MS-EMF] allows `EMR_EXTCREATEFONTINDIRECTW` (record type 82) to
carry a short `LogFont`, a fixed `LogFontPanose`, or a variable `LogFontExDv`.
The prepared subset accepts all three layouts, selected strictly by the
record length after the 12-byte record type, size and object-index header:

- 104 bytes: a 92-byte `LogFont` ending at record offset 104;
- 332 bytes: a 320-byte `LogFontPanose` containing the 92-byte `LogFont`, a
  128-byte full name, a 64-byte style, and 36 bytes of opaque font-matching
  metadata and padding;
- 368 through 432 bytes in four-byte increments: a 348-byte `LogFontEx` ending
  at record offset 360, followed by an eight-byte `DesignVector` header and
  zero through sixteen signed 32-bit axis values.

The `LogFontExDv` signature at record offset 360 must be `0x08007664`, and
`dvNumAxes` at offset 364 must equal the axis count derived from the record
length. Each axis value is passed unchanged to native playback.

The logical font begins at record offset 12. The prepared subset requires
height zero or absolute value at most 4096, width zero through 4096,
escapement and orientation in `-3600..=3600` tenths of a degree, and weight
zero through 1000. Italic, underline and strike-out flags are boolean, out
precision is zero through nine and quality is zero through five. Clip
precision accepts the same low-nibble and combinable upper flags as the
bounded WMF subset and rejects the mutually exclusive disable/override pair.
Character set and pitch/family remain opaque bytes passed to native playback.
Out-of-range rotation fields refuse the complete input.

The face name is a 32-unit UTF-16 field at record offset 40 and is validated
in every layout. `LogFontPanose` and `LogFontExDv` also validate the 64-unit
full name at offset 104 and 32-unit style at offset 232; `LogFontExDv`
validates its 32-unit script at offset 296. Each present field must contain a
NUL terminator, only zero code units after it, and no unpaired surrogate or
Unicode control character before it. An empty face name is valid in every
layout and selects the platform default.

In `LogFontPanose`, the 36 bytes at offsets 296 through 331 contain the style
version, style size, match, reserved value, vendor ID, culture, ten PANOSE
bytes, and two padding bytes. Those bytes are opaque font-matching metadata
passed to native playback rather than admission criteria.

Each creation allocates the declared nonzero slot in the existing 256-slot
object table. In EMF, index 0 is reserved; `nHandles = 256` therefore permits
indices 1 through 255 (255 created objects). Stock font objects 10 through 17
are selectable in EMF as well as WMF. A created font that is selected or
retained in a saved DC state cannot be deleted; selecting a stock font or
restoring a state without that owner releases it, after which deletion follows
the existing object-table rules.

## Text records

`EMR_EXTTEXTOUTA` (record type 83) and `EMR_EXTTEXTOUTW` (record type 84) share
the 76-byte fixed prefix emitted by Windows for the Unicode form:

- ignored-by-specification Bounds at offsets 8 through 23, which must still be
  bounded and nonempty;
- graphics mode `GM_COMPATIBLE` (1) at offset 24, with finite X and Y scales at
  offsets 28 and 32 in the range `0.01..=64.0`;
- the signed reference point at offsets 36 and 40, bounded by the existing
  coordinate limit;
- a count of one through 4096 characters at offset 44;
- `offString` at offset 48, aligned to the one-byte ANSI or two-byte UTF-16
  code unit;
- any combination of `ETO_OPAQUE` (`0x0002`), `ETO_CLIPPED` (`0x0004`) and
  `ETO_PDY` (`0x2000`) at offset 52, including zero, while every other option
  bit is refused;
- a 16-byte rectangle at offsets 56 through 71, and the 32-bit-aligned
  `offDx` at offset 72.

When either `ETO_OPAQUE` or `ETO_CLIPPED` is present, the rectangle must be
bounded and nonempty. When neither flag is present, Windows ignores the
rectangle and admission likewise leaves its bytes unconstrained; this admits
the `(0, 0, -1, -1)` value written by Windows recorders as well as four
negative ones. The string resides at `offString` after the 76-byte prefix;
canonical Windows records place it at 76, while arbitrary disjoint placement,
gaps and trailing bytes are documented in
[CUSTOM-ICON-EMF-TEXT-PLACEMENT.md](CUSTOM-ICON-EMF-TEXT-PLACEMENT.md).
For type 83 it contains one single-byte ANSI character per count unit. Bytes
below `0x20` and `0x7f` are refused; other bytes, including high-bit values,
are passed unchanged to GDI+ for the system ANSI code page. For type 84 it
contains one UTF-16LE code unit per count unit. Unpaired surrogates and Unicode
control characters are refused, while ordinary Unicode text, including valid
surrogate pairs, is passed unchanged.

For both forms, `offDx` identifies a four-byte-aligned advance array disjoint
from the string and fixed prefix. Without `ETO_PDY`, the array contains one
signed 32-bit horizontal advance per count unit. With `ETO_PDY`, it contains
one interleaved `(dx, dy)` pair of signed 32-bit values per count unit.
Alignment padding, gaps and trailing UndefinedSpace bytes are ignored, and
every advance component must lie in `-4096..=4096`. Paired advance geometry and
GDI+ evidence are documented in
[CUSTOM-ICON-EMF-TEXT-PDY.md](CUSTOM-ICON-EMF-TEXT-PDY.md).
The current font can be created, stock or the playback device's initial
default font. The existing text color, background mode, background color,
alignment and justification state records remain authoritative.

Windows `ExtTextOutW` probes confirmed the 368-byte font record and a 96-byte
type 84 record for three characters: 76 fixed bytes, six string bytes, two
alignment bytes, then three 32-bit advances. A Windows `ExtTextOutA` probe
normalized playback output to type 84 with UTF-16LE text. The type 83 layout
is checked from its specified 8-bit string layout: the same three characters
occupy three bytes, one alignment byte, then three 32-bit advances, for a
92-byte record. A GDI+ replay of a handcrafted 612-byte file containing that
type 83 record produced foreground pixels.

Windows GDI and GDI+ private-memory probes compared the 104-byte `LogFont`,
332-byte `LogFontPanose` with nonzero metadata, nonzero padding and both
combined, 368-byte zero-axis `LogFontExDv`, 372-byte one-axis `LogFontExDv`,
and 432-byte sixteen-axis `LogFontExDv` against a 368-byte baseline. Every
variant matched the baseline with zero differing pixels in transparent GDI+,
white-background GDI+, and white-background GDI playback.

Additional Windows GDI and GDI+ probes rendered `EMR_EXTTEXTOUTW` and
`EMR_SMALLTEXTOUT` with `lfEscapement` and `lfOrientation` values spanning
negative, fractional and full-turn angles. Both paths rotated glyphs in the
same direction: `900` produced the quarter-turn layout, `1800` produced the
half-turn layout, `-900` and `2700` produced the same three-quarter-turn
layout, and `-3600`, `3600` and zero reproduced the baseline.
`lfOrientation` alone was neutral while `lfEscapement` alone carried the
rotation. GDI and GDI+ cardinal bounding boxes differed by at most one pixel
from antialias/hinting, and the native decoder continues to use GDI+
private-memory playback for the final raster. Values outside `-3600..=3600`
remain refused even though Windows wraps them.

## Work and prepared evidence

Each validated EMF font creation charges eight primitive-work units. Each text
record charges eight units plus four units per character. Thus a 4096-unit
string costs 16392 units; repeated records cannot bypass the aggregate
32768-unit work bound or the 64 Mi-unit canvas-area-times-work limit. The
existing 4096-record, 256-object, 64-saved-DC and 8 MiB input bounds remain
authoritative.

Portable tests cover all three font layouts, opaque PANOSE metadata and
padding, signed axis extremes, invalid lengths and common `LogFont` fields,
invalid extended names, design-vector signatures and axis counts, both text
types, the exact Windows layouts, every admitted option combination, signed
reference, horizontal and paired-advance extremes, stock font selection,
created-font lifecycle, opaque charset and pitch bytes, invalid graphics
scales, rectangles, offsets, alignment, lengths, ANSI and UTF-16 strings, and
work limits.

Windows tests decode transparent `EMR_EXTTEXTOUTW` and opaque
`EMR_EXTTEXTOUTW`, plus a handcrafted `EMR_EXTTEXTOUTA`, in private memory.
They require visible foreground pixels, an exact opaque background rectangle
and transparent area outside it without depending on a specific installed
font's glyph bitmap. Windows tests also require all three font layouts,
including zero-, one- and sixteen-axis design vectors, to match the
368-byte baseline pixel-for-pixel in private memory. A separate Windows test
renders `EMR_SMALLTEXTOUT` across cardinal escapement values and verifies
visible glyphs, changed pixel buffers and bounds, equivalent signed angles,
neutral orientation-only input and full-turn equivalence.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. `EMR_POLYTEXTOUTA/W` batches
and `EMR_SMALLTEXTOUT` are covered separately in
[CUSTOM-ICON-EMF-POLYTEXT.md](CUSTOM-ICON-EMF-POLYTEXT.md) and
[CUSTOM-ICON-EMF-SMALLTEXT.md](CUSTOM-ICON-EMF-SMALLTEXT.md). This subset does
not admit other EMF text/font records, other font record sizes or more than
sixteen design axes, glyph indices, right-to-left or numeric options,
unbounded rotations, payloads inside the fixed prefix or overlapping payload
regions, missing advances, EMF+ text, or other palette or text escape forms.
Disjoint arbitrary payload placement is documented in
[CUSTOM-ICON-EMF-TEXT-PLACEMENT.md](CUSTOM-ICON-EMF-TEXT-PLACEMENT.md).

Primary references: Microsoft [MS-EMF] `EMR_EXTCREATEFONTINDIRECTW`,
`EMR_EXTTEXTOUTA`, `EMR_EXTTEXTOUTW`, `LogFont`, `LogFontEx`,
`LogFontPanose`, `LogFontExDv`, `DesignVector`, `EmrText`, `GraphicsMode`,
`ExtTextOutOptions`, Win32 `CreateFontIndirectW`, `SelectObject`,
`ExtTextOutA`, `ExtTextOutW`, plus Windows-emitted records. The batched
`PolyTextOut` counterpart and its canonical layout are documented in
[CUSTOM-ICON-EMF-POLYTEXT.md](CUSTOM-ICON-EMF-POLYTEXT.md). The compact
`SmallTextOut` record is documented in
[CUSTOM-ICON-EMF-SMALLTEXT.md](CUSTOM-ICON-EMF-SMALLTEXT.md), and paired
`ETO_PDY` advances are in
[CUSTOM-ICON-EMF-TEXT-PDY.md](CUSTOM-ICON-EMF-TEXT-PDY.md).
