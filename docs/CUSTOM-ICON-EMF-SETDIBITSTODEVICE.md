# Bounded EMF scan-band, crop and depth DIB transfer

Development source, 2026-12-19; indexed and direct-color depth extension,
2026-12-19. This admits EMR_SETDIBITSTODEVICE for 1/4/8/16/24/32-bit BI_RGB
bitmaps while selecting a bounded initial scan band and optional horizontal
source crop, transferred directly into the private in-memory icon canvas. The
original packed 24-bit form and its later indexed and direct-color extensions
share the record, region and work rules below so Windows GDI and GDI+ playback
have one exact meaning.

## Official record basis

Microsoft [MS-EMF] section 2.3.1.5 defines EMR_SETDIBITSTODEVICE as record type
0x00000050. Its fixed header is 76 bytes: the 8-byte EMF record header and
68 bytes of fields. Windows GDI emits the canonical 40-byte DIB header at
offset 76, followed by any inline palette and then the pixel data for a
contiguous bitmap buffer. Direct inspection of a record emitted by Windows
confirmed the field order and byte offsets.

After Bounds and the signed destination coordinates, the fixed fields are
xSrc, ySrc, cxSrc, cySrc, offBmiSrc, cbBmiSrc, offBitsSrc, cbBitsSrc,
UsageSrc, iStartScan and cScans. This record has no raster-operation field:
SetDIBitsToDevice copies source pixels rather than combining them with a
brush, so every admitted source is drawn opaque and palette selection cannot
alter the result.

## Header, depth and palette contract

offBmiSrc must be 76, cbBmiSrc must be at least 40 and offBitsSrc must equal
76 + cbBmiSrc; UsageSrc (DIB_RGB_COLORS) must be zero. The 40-byte
BitmapInfoHeader at that range must have positive width, nonzero signed
height, one plane, BI_RGB (0) compression, zero biClrImportant and ImageSize
either zero or the exact four-byte-aligned scanline byte count.

The following depths and color tables are admitted:

- 1-bit, 4-bit and 8-bit indexed forms require the complete inline palette of
  two, sixteen or 256 entries; cbBmiSrc is exactly 40 + 4 * entries,
  biClrUsed is zero or the exact entry count, and every entry is a
  0x00RRGGBB color with the high octet zero;
- 16-bit, 24-bit and 32-bit direct-color forms require biClrUsed to be zero,
  cbBmiSrc exactly 40 and no color table;
- 16-bit BI_RGB uses the 5-5-5 layout with the most significant bit unused,
  24-bit is packed with four-byte row padding, and 32-bit high-octet source
  bytes are ignored so playback stays opaque;
- positive and negative heights select bottom-up and top-down rows
  respectively, with the same logical row mapping.

cbBitsSrc must equal the full padded pixel byte count, and the record must end
exactly at offBitsSrc + cbBitsSrc with no missing or trailing bytes.
Compressed or bitfield DIBs, non-40-byte headers, other bit depths, partial or
noncanonical palettes, missing palette bytes and trailing data refuse.

## Admission and work

The source uses the bounded DIB subset above. With offBmiSrc fixed at 76,
cbBmiSrc covering the 40-byte header and any complete inline palette,
offBitsSrc at the end of the header bytes and cbBitsSrc equal to the complete
padded pixel count, the buffer is exact and contiguous. The record must end
immediately after those bytes.

xSrc must be nonnegative, ySrc and iStartScan must be zero, cxSrc and cySrc
must be positive, xSrc + cxSrc must not exceed the DIB width and cySrc must
not exceed the DIB's absolute height. cScans must exactly equal cySrc.

With ySrc and iStartScan fixed at zero, a bottom-up DIB selects its bottommost
logical cySrc rows and a top-down DIB selects its topmost logical rows. Both
draw the selected rows top-to-bottom from yDest, and columns
xSrc through xSrc + cxSrc - 1 map 1:1 to xDest through
xDest + cxSrc - 1. Destination coordinates use the existing bounded EMF
coordinate range, and normal canvas and clip clipping still applies. Requiring
cScans to equal cySrc preserves matching GDI and GDI+ pixels; nonzero ySrc or
iStartScan and zero, out-of-bounds or mismatched regions refuse.

Each admitted record charges one primitive-work unit per DIB pixel. The
existing 32768-unit aggregate bound, 4096-per-side canvas bound, 4 Mi-pixel
canvas bound and 64 Mi-unit canvas-area-times-work bound remain authoritative.
As with EMR_STRETCHDIBITS, an open path bracket refuses this immediate bitmap
operation.

## Prepared evidence and acceptance

Portable tests cover all six admitted depths and both DIB orientations, with
one-to-four-row initial scan bands, full and horizontally cropped columns
including the right edge, zero and exact ImageSize and biClrUsed values,
signed coordinate limits, every fixed header field, zero ySrc or iStartScan,
mismatched or out-of-bounds region refusal, exact offsets and lengths, padded
rows, complete inline palettes, missing palette bytes, open-path refusal,
full-DIB per-pixel accounting, aggregate work, dimensions and the joint
canvas/work limit. Windows tests decode bottom-up and top-down indexed and
direct-color grids in private memory and verify exact opaque pixels and
transparent surroundings for every admitted depth, band and horizontal crop,
plus canvas clipping and ignored 32-bit reserved source bytes.

Live Windows GDI and GDI+ private-memory probes compared 45 newly prepared
cases: full images, two-row initial scan bands and 2x2 horizontal crops at
1/4/8/16/24/32 bits in both orientations, zero and full palette entry counts,
zero and exact ImageSize values, and 32-bit reserved source bytes 0x00, 0x40
and 0x80. Every case played on both paths with zero differing pixels and zero
maximum channel delta. A prior band-and-crop probe also showed that a nonzero
scan origin or ySrc shifts row selection, an out-of-bounds region clips
playback, and mismatched cScans exposes a GDI/GDI+ difference on top-down
images; those forms remain refused.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This bounded initial-band
extension does not complete the broader compatibility TODO for nonzero row or
scan origins, compressed or bitfield DIBs, non-40-byte headers, other bit
depths or other EMF bitmap records.

Primary references: Microsoft [MS-EMF] section 2.3.1.5, [MS-WMF] sections
2.2.2.3 and 2.2.2.9, the Win32 SetDIBitsToDevice API, and a Windows-emitted
EMR_SETDIBITSTODEVICE record inspected field by field. The installed Windows
SDK wingdi.h confirms the 76-byte fixed record layout.
