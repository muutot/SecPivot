# Bounded direct-color and top-down WMF META_SETDIBTODEV

Development source, 2026-12-19. This extends the full-image
`META_SETDIBTODEV` admission with 16-bit and 32-bit `BI_RGB` DIBs and
top-down rows. Native decoding continues to play the original metafile through
private-memory GDI+; application code does not repaint or resample the bitmap.

## Record and DIB contract

Microsoft [MS-WMF] defines `META_SETDIBTODEV` (`0x0D33`) with a 24-byte fixed
prefix and a DeviceIndependentBitmap beginning at offset 24. The unchanged
prefix fields are `ColorUsage`, `ScanCount`, `StartScan`, `yDib`, `xDib`,
`Height`, `Width`, `yDest` and `xDest`.

At this direct-color unit, admission kept `DIB_RGB_COLORS` (`0`) and one
complete, unbanded image: `StartScan`, `yDib` and `xDib` were zero;
`ScanCount` and `Height` equalled the absolute DIB height; and `Width` equalled
the DIB width. The later bounded scan-band and horizontal source-crop
extension in `CUSTOM-ICON-WMF-SETDIBTODEV.md` widens those region limits while
retaining these DIB header and depth rules. Destination coordinates retain the
full signed 16-bit range.

The 40-byte `BitmapInfoHeader` must have positive width, nonzero signed height,
one plane, `BI_RGB` compression, zero `biClrImportant`, and `biSizeImage`
either zero or the exact four-byte-aligned row-byte count. The following bit
depths and color tables are admitted:

- 1-bit, 4-bit and 8-bit indexed forms require a complete inline palette with
  two, sixteen or 256 entries; `biClrUsed` is zero or the exact entry count;
- 16-bit and 32-bit direct-color forms require `biClrUsed` to be zero and
  contain no palette;
- 24-bit retains the existing direct-color contract from
  `CUSTOM-ICON-WMF-SETDIBTODEV.md`;
- positive and negative heights select bottom-up and top-down rows
  respectively, with the same visual top row in both orientations.

For 16-bit `BI_RGB`, Windows uses the [MS-WMF] 5-5-5 layout with the most
significant bit unused. For 32-bit `BI_RGB`, the high octet is not used as
alpha: GDI and GDI+ both produce opaque destination pixels even when that
source byte is zero. Compression, color masks, JPEG/PNG payloads, scan-band
subsets, horizontal source crops and trailing DIB bytes remained outside this
unit. The later bounded scan-band and horizontal source-crop extension in
`CUSTOM-ICON-WMF-SETDIBTODEV.md` widens the admitted region without changing
these DIB rules; compression, masks and trailing bytes remain refused.

## GDI and GDI+ evidence

Live Windows private-memory probes compared GDI and GDI+ playback before this
source unit was prepared. A 256 by 128 16-bit image containing every 15-bit
5-5-5 value produced zero differing pixels and zero maximum channel delta;
the corresponding 24-bit and 32-bit full matrices also matched exactly.
Dedicated bottom-up and top-down cases matched for 1/4/8/16/24/32-bit rows,
including opaque output from 32-bit source pixels whose unused octet was zero.

The other classic embedded-DIB records keep their narrower depth gates:
16-bit and 32-bit `META_DIBBITBLT`, `META_STRETCHDIB` and
`META_DIBSTRETCHBLT` are refused because GDI+ private-memory playback skipped
their 16/32-bit sources even though GDI drew them.

## Work, frames and prepared tests

Each admitted record still charges one primitive-work unit per pixel in the
full DIB. Raw DIB bytes rather than decoded pixels consume the 8 MiB input cap;
the existing 4096 per-side, 4 Mi-pixel canvas, 32768 embedded-bitmap pixel,
32768 aggregate work, area-times-work and 4096-record limits remain
authoritative.

Placeable WMF uses its explicit bounds. Ordinary WMF must establish one
explicit stable recorded frame before `META_SETDIBTODEV`; later mapping changes
cannot move or rescale the frame between drawings.

Prepared portable tests cover 16/32-bit and top/bottom orientation acceptance,
zero and exact `biSizeImage`, signed destination extremes, work limits, and
invalid header, palette, stride, truncation and trailing-byte layouts. They
also retain refusal of direct-color DIBs on the other three WMF transfer
records. Prepared Windows pixel baselines cover both orientations at 16 and
32 bits, 5-5-5 primaries, ignored 32-bit alpha, transparent surroundings and
both WMF frame contracts. Root prepares this unit without running product
tests, compiler, formatter, build or UI; the sole verifier owns the next
composed check and an independent repair agent owns any real failure.

Primary references: Microsoft [MS-WMF] sections 2.2.2.3 `BitmapInfoHeader`,
2.2.2.9 `DeviceIndependentBitmap` and 2.3.1.4 `META_SETDIBTODEV`; Win32
`SetDIBitsToDevice`; and GDI+ private-memory `Metafile` playback.
