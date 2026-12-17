# Bounded EMF identity bitmap transfer

Development source, 2026-12-18. This adds EMR_BITBLT for a complete opaque
4/8-bit indexed or 24/32-bit direct-color bitmap, or a full-height horizontal
source crop copied through the identity source transform. It shares the DIB
rules in CUSTOM-ICON-EMF-STRETCHDIBITS.md and does not enable source rotation,
scaling, vertical cropping, mirroring or brush-combined raster operations.

## Official record basis

Microsoft [MS-EMF] section 2.3.1.2 defines EMR_BITBLT as record type
0x0000004C. Its fixed header is 100 bytes: the 8-byte EMF record header and
92 bytes of fields. Windows GDI places the 40-byte DIB header at offset 100,
followed by any inline color table and pixel bytes when the bitmap buffer is
contiguous. Direct inspection of a Windows-emitted EMR_BITBLT record confirmed
the identity transform bit pattern and field order.

After Bounds, the fields are xDest, yDest, cxDest, cyDest,
BitBltRasterOperation, xSrc, ySrc, the six-value XformSrc, BkColorSrc,
UsageSrc, offBmiSrc, cbBmiSrc, offBitsSrc and cbBitsSrc. The admitted
transform is exactly the identity matrix [1, 0, 0, 1, 0, 0]. Source
coordinates, source usage and destination extents are checked together so the
source can select only a horizontal full-height crop without scaling or
mirroring the DIB.

## Admission and work

The bitmap uses the same complete DIB contract as EMR_STRETCHDIBITS: a
40-byte BitmapInfoHeader, positive width, nonzero signed height, one plane,
BI_RGB, four-byte row padding and ImageSize zero or the exact padded byte
count. Four- and eight-bit sources require the complete 16/256-entry
0x00RRGGBB palette with ColorUsed zero or the full entry count; 24/32-bit
sources require zero ColorUsed and no palette or masks, and 32-bit reserved
octets stay opaque. One-bit and 16-bit sources refuse because Windows GDI and
GDI+ pixels differ.

The record must place the header at 100, report cbBmiSrc as 40 plus four bytes
per required indexed-palette entry (40 for direct color), place the bits at
100 plus cbBmiSrc, and report cbBitsSrc equal to the complete padded pixel
count. The record must end immediately after those pixel bytes.

BitBltRasterOperation must be SRCCOPY (0x00CC0020). xSrc must be nonnegative,
ySrc must be zero, and xSrc + cxDest must not exceed the DIB width. cxDest and
cyDest must be positive, and cyDest must exactly match the DIB height. This
admits a full-width copy or a horizontal source crop while keeping the complete
height. GDI and GDI+ disagree on the vertical source direction for
EMR_BITBLT, so vertical cropping is refused. UsageSrc must be DIB_RGB_COLORS.
BkColorSrc accepts the existing bounded 24-bit ColorRef range; SRCCOPY does not
combine the source with the background color. Destination Bounds and
coordinates obey the existing EMF coordinate limit, with normal canvas and
clip clipping at playback.

Because Windows GDI ignores ColorAdjustment for EMR_BITBLT while GDI+ applies
it, any non-neutral adjustment refuses the record at every stretch mode. A
neutral adjustment remains admitted under all modes; see
CUSTOM-ICON-EMF-COLOR-ADJUSTMENT.md for the complete parity matrix.

Each admitted record charges one primitive-work unit per pixel in the full
DIB, including columns outside a horizontal crop, and remains subject to the
existing 32768-unit aggregate bound, 4096-per-side canvas limit, 4 Mi-pixel
canvas limit and 64 Mi-unit area-times-work limit. An open path bracket refuses
this immediate bitmap operation.

## Prepared evidence and acceptance

Portable tests cover all four admitted depths, both DIB orientations, bounded
horizontal source crops, complete and noncanonical palette refusals,
monochrome/16-bit refusals, vertical, scaled and out-of-bounds source refusals,
zero and exact ImageSize values, resolution metadata, signed coordinate
limits, background-color bounds, identity-transform refusals, SRCCOPY and
layout refusals, exact lengths, open-path refusal, full-DIB per-pixel
accounting, aggregate work, dimensions and the joint canvas/work limit.
Windows tests decode bottom-up and top-down indexed and opaque 32-bit grids in
private memory and check exact cropped pixels, transparent surroundings and
clipping. Portable state-coupling tests also verify that neutral
adjustment is accepted and every non-neutral field refuses EMR_BITBLT across
modes 1 through 4.

An 80-case Windows GDI and GDI+ private-memory probe covered both EMR_BITBLT
and EMR_STRETCHBLT on 4x4 DIBs across all four depths, both orientations,
full/horizontal/centered crops, zero/full ColorUsed, zero/exact ImageSize and
32-bit reserved bytes 0x00/0x40/0x80; every case matched with zero differing
pixels and maximum channel delta zero.

A 177-case Windows probe on 2026-12-19 tested signed destination extents for
EMR_BITBLT and EMR_TRANSPARENTBLT. Negative EMR_BITBLT extents drew nothing or
disagreed (horizontal cropping painted 4 pixels in GDI versus 8 in GDI+, and
scaled cases differed), while every negative-size EMR_TRANSPARENTBLT case
failed GDI playback and painted nothing through GDI+. Positive-size controls
had identical GDI and GDI+ output, so signed destination extents and mirroring
remain refused for both records.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This identity case does not
complete the broader compatibility TODO for transformed sources, vertical crop
selection, mirroring, compressed or bitfield images, 1/16-bit sources, masks
or brush-combined operations.

Primary references: Microsoft [MS-EMF] section 2.3.1.2, [MS-WMF] sections
2.2.2.3, 2.2.2.9 and 2.1.1.31, the Win32 BitBlt API, and a Windows-emitted
EMR_BITBLT record inspected field by field.
