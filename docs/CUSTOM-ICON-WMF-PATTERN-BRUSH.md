# Bounded WMF pattern brushes

Development source, 2026-12-18. This admits the classic WMF record that creates
monochrome, packed 24-bit and indexed 1/4/8-bit DIB pattern brushes. Native
decoding continues to play the original metafile through private-memory GDI+;
application code does not rebuild or resample the tile.

## Record and DIB layout

Microsoft [MS-WMF] defines `META_DIBCREATEPATTERNBRUSH` as record function
`0x0142`. The six-byte record header is followed by a four-byte style value,
then a self-contained packed DIB. Windows-emitted records use style `3` for a
monochrome pattern and style `5` for a packed 24-bit or indexed pattern.

- Style `3` has a one-plane, 1-bit BI_RGB bitmap. Two four-byte palette entries
  follow the 40-byte bitmap header, so the pixels begin 48 bytes into the DIB.
  Each entry is a 24-bit color and must leave its high octet zero. The record
  requires both entries even when their values are the defaults.
- Style `5` has one plane and either bottom-up or top-down row order. It admits
  a 24-bit BI_RGB bitmap with no palette or an indexed 1/4/8-bit BI_RGB bitmap
  with its complete inline palette of 2/16/256 `0x00RRGGBB` entries. Each
  palette entry must leave its high octet zero.

For either style, `biSize` must be 40, the width must be positive, the height
must be nonzero, and `biCompression` must be BI_RGB. `biClrImportant` must be
zero. Style `3` requires `biClrUsed = 0`; style `5` accepts zero or the exact
indexed palette entry count. `biSizeImage` must be zero or exactly the padded
pixel byte count. Rows use the standard four-byte-aligned DIB stride, and the
record must end immediately after the final padded row. Trailing bytes,
truncation and any unsupported style, bit depth or palette representation
refuse the complete file.

## Admission, ownership and work

Each creation allocates the next free slot in the existing 256-slot object
table. The existing selection, saved-state and deletion rules then apply:
selected or saved pattern brushes cannot be deleted, and a full object table
refuses another creation. The actual WMF record is retained without
reconstruction.

Tiles are limited to 4096 pixels per side and 32768 pixels in total. Each
successfully validated creation charges one primitive-work unit per tile
pixel. The aggregate 32768-unit work limit and the 64 Mi-unit
canvas-area-times-work limit therefore also bound a pattern that is unused or
only partly visible.

Windows playback probes compared GDI and GDI+ inside the painted area of
`META_PATBLT` PATCOPY rectangles. Both implementations produced the same RGB
tile colors and phase for explicit indexed palettes, default and swapped
monochrome palettes, bottom-up and top-down tiles, zero and exact
`biSizeImage`, and a shifted brush origin. Changing the text color or selecting
a separate logical palette does not replace the brush's inline palette.
Existing rectangle-edge and alpha differences between the two playback paths
are outside the tile comparison and remain covered by the decoder's existing
pixel policy.

## Prepared evidence and acceptance

Portable tests cover both styles, indexed 1/4/8-bit palettes, zero and exact
`biSizeImage`, bottom-up and top-down tiles, work charges, fixed and DIB header
fields, palette reserved bits, trailing and missing bytes, object lifecycles,
aggregate work and the joint canvas/work limit.

Windows tests decode monochrome, 24-bit and indexed 1/4/8-bit WMF tiles into
private memory. They check indexed tile cells, explicit inline palette colors,
both monochrome orders, transparent surroundings, both orientations and
independence from a selected logical palette.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This record does not admit
style `4`, style `6`, compressed DIBs, other bit depths, explicit alpha or an
unrestricted native fallback.

Primary references: Microsoft [MS-WMF]
`META_DIBCREATEPATTERNBRUSH` and `BitmapInfoHeader`, Microsoft [MS-EMF]
`EMR_CREATEDIBPATTERNBRUSHPT` for the shared packed-DIB constraints, Win32
`CreatePatternBrush`, `CreateDIBPatternBrushPt`, `PatBlt` and
`SetBrushOrgEx`, Windows-emitted records, and live GDI/GDI+ playback probes.
