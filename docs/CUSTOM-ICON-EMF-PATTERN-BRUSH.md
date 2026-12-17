# Bounded EMF pattern brushes

Development source, 2026-12-19. This admits the two classic EMF records that
create monochrome, direct-color 16/24/32-bit and indexed 1/4/8-bit DIB pattern
brushes. The native decoder continues to play the original metafile with
private-memory GDI+; no pattern is reconstructed or resampled by application
code.

## Official record basis

Microsoft [MS-EMF] defines `EMR_CREATEMONOBRUSH` (record type 93) and
`EMR_CREATEDIBPATTERNBRUSHPT` (record type 94). Their 32-byte fixed fields are:

- record type and size (8 bytes);
- `ihBrush`, `iUsage`, `offBmi`, `cbBmi`, `offBits` and `cbBits`.

`offBmi` and `offBits` are offsets from the start of the record. `offBits` is
`offBmi + cbBmi`, and the record must end immediately after the pixel bytes.
`cbBmi` is 40 when no palette is embedded and 40 plus four bytes per entry for
the indexed type 94 form. The bytes between the fixed fields and `offBmi`, if
any, are not part of the DIB. Windows emits `offBmi = 36`; direct Windows
playback also accepts `offBmi = 32` and zeroed alignment bytes, so the admission
rule requires `offBmi >= 32` and ignores that gap.

Windows-emitted records from `CreatePatternBrush` and
`CreateDIBPatternBrushPt` confirmed the layouts and values below:

- type 93 uses `iUsage = 2`, a positive 1-bit BI_RGB bitmap height, one plane
  and no explicit color table in the record. Zero bits select the current
  background color and one bits select the current text color; changing
  `EMR_SETTEXTCOLOR` before or after creation changes the rendered foreground
  in both GDI and GDI+.
- type 94 uses `iUsage = 0`, one plane and either bottom-up or top-down row
  order. It admits 16-bit RGB555, 24-bit packed and 32-bit BI_RGB bitmaps
  without a palette, plus indexed 1/4/8-bit BI_RGB bitmaps with their complete
  inline palette of 2/16/256 `0x00RRGGBB` entries. GDI and GDI+ ignore the
  unused top bit of 16-bit pixels and the reserved high octet of 32-bit pixels.
  `cbBmi` counts both the 40-byte header and palette, and the high octet of
  every palette entry must be zero.

Both forms require `biSize = 40`, `biCompression = BI_RGB`,
`biClrImportant = 0`, a positive width and nonzero height. Type 93 requires
`biClrUsed = 0`; direct-color type 94 requires zero, and indexed type 94
accepts zero or the exact palette entry count.
The type 93 form additionally requires a positive height because negative-height
monochrome pattern brushes do not play through the recorded WMF/EMF paths. Rows
use the standard four-byte-aligned DIB stride. `cbBits` must equal the complete
padded pixel byte count, and `biSizeImage` must be zero or that same count.

## Admission and work

The fixed fields must identify an object slot other than zero; the existing
256-slot object table, duplicate-owner, selection, save/restore and deletion
rules then apply unchanged. The DIB is bounded by the existing 4096-per-side
and 32768-pixel limits, so a pattern tile cannot exceed the aggregate
primitive-work budget or the input-size limit. An open EMF path bracket
continues to refuse brush creation records.

Each successfully validated pattern creation charges one primitive-work unit
per tile pixel. The existing 32768-unit aggregate work limit and 64 Mi-unit
canvas-area-times-work limit apply to every creation. This charges the full
decoded tile even when only part of it is visible or the brush is never
selected.

Direct Windows playback comparison showed that the overlapping rectangle
interior has identical RGB tile colors and phase in GDI and GDI+, including a
shifted `EMR_SETBRUSHORGEX` origin and the already admitted world-transform
operations. The existing one-pixel rectangle-edge and alpha differences
between GDI and GDI+ are independent of pattern selection. Scaling and
mirroring do not synthesize a new tile: the admitted direct-color and
monochrome patterns remain device-patterned while the existing transform state
changes the painted geometry. Windows playback probes for the new 16/32-bit
forms compared bottom-up and top-down rows, zero and exact `biSizeImage`, odd
and even widths, shifted brush origins and 32-bit reserved octets `0x00`,
`0x40`, `0x80` and `0xff`; tile colors and phase matched between GDI and GDI+.

## Prepared evidence and acceptance

Portable tests cover both Windows-emitted record forms, direct-color 16/32-bit
rows, indexed 1/4/8-bit palettes, the 32- and 36-byte DIB offsets, zero and
exact `biSizeImage`, bottom-up and top-down DIBs, monochrome mapping and
bounded tile work.
Rejection tests cover fixed fields, DIB header fields, wrong type/usage/bit
depth, negative monochrome
height, incomplete or reserved palettes, open paths, duplicate owners,
selected-object deletion, trailing or missing bytes, aggregate work and the
joint canvas/work limit.

Windows tests decode monochrome, 16/24/32-bit and indexed 1/4/8-bit tiles in
private memory. They check direct-color and indexed tile cells, explicit inline
palette colors, current text color, both orientations, brush-origin phase
changes, transparent surroundings and exact rectangle coverage.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. Inline palettes in type 94 do
not use or depend on active logical-palette objects. Separately admitted
palette-state records remain mutually exclusive with `EMR_CREATEMONOBRUSH` in
[CUSTOM-ICON-EMF-PALETTE-STATE.md](CUSTOM-ICON-EMF-PALETTE-STATE.md).
Compressed DIBs, bitfields and other bit depths remain refused. The separate
WMF record is covered by CUSTOM-ICON-WMF-PATTERN-BRUSH.md; its 16/32-bit
pattern forms remain refused because GDI+ paints them white instead of tiling
the GDI colors.

Primary references: Microsoft [MS-EMF] `EMR_CREATEMONOBRUSH` and
`EMR_CREATEDIBPATTERNBRUSHPT`, [MS-WMF] `BitmapInfoHeader`, Win32
`CreatePatternBrush`, `CreateDIBPatternBrushPt`, `SetBrushOrgEx` and
`SetTextColor`, plus Windows-emitted records and live GDI/GDI+ playback probes.
