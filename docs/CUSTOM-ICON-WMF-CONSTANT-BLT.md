# Bounded WMF constant no-bitmap BLT records

Development source, 2026-12-19. This extends the classic WMF admission subset
with the source-independent `BLACKNESS` and `WHITENESS` forms of
`META_BITBLT` and `META_STRETCHBLT`. Native decoding continues to play the
original metafile through private-memory GDI+; application code does not
recreate the rectangle.

## Exact layouts and record functions

Microsoft [MS-WMF] defines `META_BITBLT` with low-order record-function byte
`0x22` and `META_STRETCHBLT` with low-order byte `0x23`. The record-function
high byte encodes whether an embedded `Bitmap16` follows. Admission accepts
only the exact no-bitmap layouts:

- `META_BITBLT` (`0x0922`, 24 bytes): record header, 32-bit raster operation,
  `YSrc`, `XSrc`, reserved word, `Height`, `Width`, `YDest` and `XDest`.
- `META_STRETCHBLT` (`0x0B23`, 28 bytes): record header, 32-bit raster
  operation, `SrcHeight`, `SrcWidth`, `YSrc`, `XSrc`, reserved word,
  `DestHeight`, `DestWidth`, `YDest` and `XDest`.

Bitmap-bearing records, encoded high-byte variants, truncation and trailing
bytes therefore refuse the complete file. No device-dependent source surface
is admitted.

Admission selects only `BLACKNESS` (`0x00000042`) and `WHITENESS`
(`0x00FF0062`). These raster operations do not read either a source bitmap or
the existing destination. Other operations, including `SRCCOPY` and `PATCOPY`,
refuse instead of depending on device or surface state.

Destination width and height must each be in `1..=4096`; destination positions
retain the full signed 16-bit WMF range. Source coordinates, source extents and
the reserved word are ignored by both constant operations and may use their
full signed 16-bit encoding. Live Windows probes confirmed that GDI and GDI+
produce identical opaque black or white destination rectangles and leave the
surrounding transparent canvas unchanged, including zero source extents and
arbitrary source coordinates.

## Frame and work rules

Both records are drawing primitives in placeable WMF and ordinary WMF with an
explicit stable recorded frame. In ordinary WMF, either record observes the
current mapping frame, and a later frame change refuses any subsequent
primitive.

Each admitted record charges four primitive-work units, matching the existing
bounded `META_PATBLT` rectangle charge. Aggregate record, primitive-work and
area-times-work limits remain unchanged.

## Prepared evidence

Portable tests cover exact no-bitmap sizes, high-byte/bitmap rejection, both
constant operations, unsupported raster operations, signed destination
coordinates, destination dimension bounds, both WMF frame contracts, stable
ordinary-WMF frames and aggregate limits. A Windows test prepares private-memory
GDI+ pixel baselines for both records, both operations, arbitrary ignored source
metadata and transparent surrounding pixels.

Root prepares this unit without running tests, compiler, formatter, build or
product UI. The sole verifier owns the next composed check; any real failure
goes to an independent repair agent. The broad custom-icon compatibility TODO
remains partial.

Primary references: Microsoft [MS-WMF] sections 2.3.1.1 `META_BITBLT`,
2.3.1.5 `META_STRETCHBLT` and 2.1.1.31 `TernaryRasterOperation`, Win32
`SetMetaFileBitsEx`/`PlayMetaFile`, and GDI+ private-memory `Metafile`
playback.
