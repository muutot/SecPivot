# Bounded WMF indexed DIB transfers

Development source, 2026-12-19. This extends WMF embedded-bitmap transfers
with 4-bit and 8-bit indexed BI_RGB DIBs and admits the 1-bit form only for
`META_SETDIBTODEV`. Native decoding continues to play the original metafile
through private-memory GDI+; application code does not repaint or resample the
bitmap.

## Record scope and layout

The extension applies to the existing 1:1 SRCCOPY WMF transfer records:
`META_DIBBITBLT` (`0x0940`), `META_STRETCHDIB` (`0x0F43`),
`META_DIBSTRETCHBLT` (`0x0B41`) and `META_SETDIBTODEV` (`0x0D33`). Their
fixed prefixes, source rectangles, orientation rules and frame requirements
were unchanged at this indexed unit; the DIB starts at offset 22, 28, 26 and 24
respectively. The later `META_SETDIBTODEV` region extension in
`CUSTOM-ICON-WMF-SETDIBTODEV.md` retains these DIB and palette rules.

An admitted indexed DIB uses the same 40-byte `BitmapInfoHeader` contract:

- width is positive, height is nonzero, and both dimensions are bounded;
- planes is one, compression is `BI_RGB`, and reserved color-mask fields are
  zero;
- bits per pixel is 4 or 8 for the general transfer forms, or additionally 1
  for `META_SETDIBTODEV`;
- `biClrUsed` is zero or exactly 16/256 entries, or exactly two entries for
  1-bit `META_SETDIBTODEV`;
- `biClrImportant` is zero and `biSizeImage` is zero or the exact padded pixel
  byte count;
- every inline palette entry is a 24-bit `0x00RRGGBB` value, with the high
  octet zero, followed by the complete palette and all padded scanlines with no
  missing or trailing bytes.

Rows use the standard four-byte-aligned DIB stride. `META_DIBBITBLT` accepts
both orientations with positive destination extents. `META_STRETCHDIB` accepts
both orientations and admits signed destination extents matching the source
extent in magnitude for mirroring. `META_DIBSTRETCHBLT` also admits signed
destination extents and both orientations for full uncropped sources; a
top-down source crop remains refused. The later direct-color/top-down
extension in `CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md` also admits both
orientations for 1/4/8-bit `META_SETDIBTODEV`. `META_STRETCHDIB` still
requires `DIB_RGB_COLORS`; all four records still require SRCCOPY and equal
source/destination magnitudes.

## GDI and GDI+ evidence

Live private-memory probes compared GDI and GDI+ playback for 1/4/8-bit DIBs
with explicit palettes, bottom-up and top-down rows, zero and exact
`biClrUsed`, zero and exact `biSizeImage`, full images and 1:1 source crops.
The 4-bit and 8-bit forms produced identical palette-indexed pixels in both
playback paths for all four records. The 1-bit `META_SETDIBTODEV` form also
matched exactly. Selecting and realizing a different logical palette left the
inline palette pixels unchanged.

For 1-bit `META_DIBBITBLT`, `META_STRETCHDIB` and `META_DIBSTRETCHBLT`, GDI+
produced interpolated colors at some adjacent 0/1 boundaries where GDI
produced the palette color. Those three 1-bit forms therefore remain refused;
admitting them would silently publish different pixels from GDI/KeePass.

## Work and ownership

Each admitted indexed transfer keeps the existing charge of one primitive-work
unit per pixel in the full source DIB, including pixels outside a crop or clip.
Palette bytes are bounded by the explicit entry count and exact record-length
check; they do not change the canvas, aggregate-work or joint
canvas-area-times-work limits. The original record is retained for native
playback.

## Prepared evidence and acceptance

Portable tests cover 4/8-bit full and cropped transfers, both orientations,
zero and exact `biClrUsed`, zero and exact `biSizeImage`, complete palettes,
the 1-bit `META_SETDIBTODEV` exception, work charges and aggregate limits, and
refusal of unsupported depths, bad palette bytes, malformed headers,
truncation, trailing data and missing palette entries. Windows tests check
exact opaque palette pixels, transparent surroundings, full and cropped images,
both orientations and the 1-bit `META_SETDIBTODEV` baseline in private memory.
The 2026-12-19 WMF DIB mirror probe also requires exact palette pixels for
full and cropped mirrored `META_STRETCHDIB` transfers at 4 and 8 bits in both
orientations; the portable tests retain `META_DIBBITBLT` mirror refusal.

Root prepares this unit without running tests, compiler, formatter, build or
product UI. The sole verifier owns the next composed check; any real failure
goes to an independent repair agent. The broad custom-icon compatibility TODO
remains partial.

Primary references: Microsoft [MS-WMF] `META_DIBBITBLT`,
`META_STRETCHDIB`, `META_DIBSTRETCHBLT`, `META_SETDIBTODEV`,
`BitmapInfoHeader` and `RGBQUAD`, Win32 `BitBlt`, `StretchBlt`,
`StretchDIBits` and `SetDIBitsToDevice`, Win32 GDI private-memory playback,
and Windows GDI+ `Metafile` playback.
