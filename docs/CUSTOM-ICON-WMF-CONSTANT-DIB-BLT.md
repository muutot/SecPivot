# Bounded WMF constant no-DIB BLT records

Development source, 2026-12-19. This extends the classic WMF admission subset
with the no-DIB forms of `META_DIBBITBLT` and `META_DIBSTRETCHBLT` when the
raster operation is `BLACKNESS` or `WHITENESS`. Native decoding continues to
play the original metafile through private-memory GDI+; application code does
not recreate the rectangle.

## Exact layouts and writer evidence

Microsoft [MS-WMF] defines two forms of each device-independent bitmap transfer.
The form without an embedded source bitmap uses the canonical record functions
`META_DIBBITBLT` (`0x0940`) and `META_DIBSTRETCHBLT` (`0x0B41`):

- `META_DIBBITBLT` without a bitmap is exactly 24 bytes: the six-byte record
  header, 32-bit raster operation, `YSrc`, `XSrc`, reserved word, `Height`,
  `Width`, `YDest` and `XDest`.
- `META_DIBSTRETCHBLT` without a bitmap is exactly 28 bytes: the six-byte record
  header, 32-bit raster operation, `SrcHeight`, `SrcWidth`, `YSrc`, `XSrc`,
  reserved word, `DestHeight`, `DestWidth`, `YDest` and `XDest`.

A live Windows GDI writer emitted the 28-byte no-DIB `META_DIBSTRETCHBLT` form
for constant `StretchBlt` operations and the 24-byte no-DIB `META_DIBBITBLT`
form for `BitBlt` from a compatible source DC. Private-memory GDI and GDI+
playback of both no-DIB layouts produced the same opaque rectangles.

Bitmap-bearing forms continue through the existing bounded SRCCOPY admission.
A constant-operation record extended with DIB bytes, a truncated record, an
encoded high-byte variant or any other layout refuses the complete file. No
device-backed or destination-derived source surface is admitted.

## Constant operations and work

Admission selects only `BLACKNESS` (`0x00000042`) and `WHITENESS`
(`0x00FF0062`). These raster operations do not read either a source surface or
the existing destination. Other operations, including `SRCCOPY` and `PATCOPY`,
refuse because the no-DIB form would require the current output region.

Destination width and height must each be in `1..=4096`; destination positions
retain the full signed 16-bit WMF range. Source coordinates, source extents and
the reserved word are ignored by both constant operations and may use their
full signed 16-bit encodings. GDI and GDI+ produced identical opaque black or
white destination rectangles and left the surrounding transparent canvas
unchanged, including arbitrary ignored source fields.

Both records are drawing primitives in placeable WMF and ordinary WMF with an
explicit stable recorded frame. In ordinary WMF, either record observes the
current mapping frame, and a later frame change refuses any subsequent
primitive. Each admitted record charges four primitive-work units, matching the
bounded rectangle and constant no-bitmap classic BLT charges.

## Prepared evidence

Portable tests cover the exact 24-byte and 28-byte layouts, both constant
operations, source-independent fields, signed destination positions,
destination dimension bounds, unsupported raster operations, embedded-DIB
constant extensions, truncated and trailing data, high-byte variants, both WMF
frame contracts and stable ordinary-WMF frames. A Windows test prepares
private-memory GDI+ pixel baselines for both records and operations, checks
exact opaque interior pixels and transparent surrounding pixels.

Root prepares this unit without running tests, compiler, formatter, build or
product UI. The sole verifier owns the next composed check; any real failure
goes to an independent repair agent. The broad custom-icon compatibility TODO
remains partial.

Primary references: Microsoft [MS-WMF] sections 2.3.1.2
`META_DIBBITBLT`, 2.3.1.3 `META_DIBSTRETCHBLT`,
2.1.1.31 `TernaryRasterOperation`, Win32 `SetMetaFileBitsEx`/`PlayMetaFile`,
and GDI+ private-memory `Metafile` playback.
