# Bounded WMF embedded 24-bit DIB transfers

Development source, 2026-12-18; extended 2026-12-19. This admits two classic
WMF records that copy one bounded source rectangle from an embedded, opaque,
24-bit device-independent bitmap into the private in-memory icon canvas at 1:1
scale, including signed destination extents on META_STRETCHDIB for horizontal
or vertical mirroring, while retaining the existing input, record, object,
coordinate, canvas and joint-work limits.

## Official record basis

Microsoft [MS-WMF] defines META_DIBBITBLT with an embedded source bitmap in
section 2.3.1.2.1 and META_STRETCHDIB in section 2.3.1.6. Windows GDI writes
the canonical record functions 0x0940 and 0x0F43 respectively. The fixed part
before the DIB is 22 bytes for META_DIBBITBLT and 28 bytes for META_STRETCHDIB.
The latter's fields are RasterOperation, ColorUsage, SrcHeight, SrcWidth, YSrc,
XSrc, DestHeight, DestWidth, yDst and xDst in that order. Direct inspection of
records emitted by Windows confirmed those offsets.

The admitted destination raster operation is SRCCOPY
(0x00CC0020). META_STRETCHDIB must also specify DIB_RGB_COLORS. Other
operations and palette-selected source colors are refused, so the record
cannot depend on a playback palette or on nontrivial source/destination
combinations.

The DIB follows the [MS-WMF] DeviceIndependentBitmap layout in section
2.2.2.9. Only a packed 40-byte BitmapInfoHeader from section 2.2.2.3 with the
following values is admitted:

- width is positive;
- height is nonzero and has absolute value at most 4096, so bottom-up and
  top-down orientation are both admitted;
- planes is one and bit count is 24;
- compression is BI_RGB;
- ImageSize is zero or the exact computed byte count;
- ColorUsed and ColorImportant are zero, so there is no color table or mask;
- rows use the required four-byte stride padding, and no bytes may be missing
  or appended after the last padded row.

The signed horizontal and vertical resolution metadata fields do not size the
pixel buffer or change the explicit 1:1 copy. The complete record must equal
the fixed fields, the 40-byte header and the computed padded pixel bytes.

## Admission and work

For META_DIBBITBLT, XSrc and YSrc must be nonnegative, the record Width and
Height must be positive, and the selected source rectangle must fit completely
inside the DIB. Width and Height are both the source and destination extents,
so the transfer is 1:1. For META_STRETCHDIB, source coordinates and both
source extents must select a nonempty rectangle inside the DIB, and each
destination extent must equal its corresponding source extent in magnitude.
A negative destination width or height mirrors that axis; zero extents, scaling
and unequal magnitudes refuse. Windows playback measures YSrc from the bottom
of the DIB for both scanline orientations.

Direct Windows playback comparison showed that GDI and GDI+ agree for full and
cropped 1:1 rectangles in both DIB orientations, including vertical crops.
They differ on scaled META_STRETCHDIB output, so scaling remains refused.
Signed destination extents match exactly for full and cropped 4/8/24-bit
META_STRETCHDIB sources in both orientations and are admitted. The same probe
showed negative width or height on META_DIBBITBLT diverges, so that record
retains positive extents. Destination coordinates accept the full signed
16-bit WMF range; normal canvas and clip clipping still applies.

Each successfully validated record charges one primitive-work unit per pixel
in the full DIB, including pixels outside a cropped source rectangle. The
existing 32768-unit aggregate bound, 4096-per-side canvas bound, 4 Mi-pixel
canvas bound and 64 Mi-unit canvas-area-times-work bound remain authoritative.
This prevents repeated or large embedded bitmaps from multiplying the allowed
work without a joint limit.

Placeable WMF uses its explicit header bounds. WMF beginning with the standard
18-byte header still needs an explicit stable recorded logical frame before
the first bitmap transfer, and a later mapping change cannot silently move or
rescale that frame between transfers.

## Prepared evidence and acceptance

Portable tests cover both record layouts, bounded source crops on both axes,
signed META_STRETCHDIB destination mirrors, META_DIBBITBLT mirror refusal,
scaled and out-of-bounds source refusals, exact packed and padded lengths,
bottom-up and top-down DIB headers, zero and exact ImageSize values, resolution
metadata, signed destination extremes, SRCCOPY and layout refusals, every fixed
DIB field, full-DIB work accounting, joint canvas/work limits and ordinary-WMF
frame stability. Windows tests decode both forms in private memory, check
complete, cropped and mirrored opaque pixels, transparent surroundings, row
padding and clipping, and compare placeable and explicit recorded-frame outputs
byte for byte.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This bounded transfer does
not complete the broader compatibility TODO for text, scaled or otherwise
transformed embedded images, META_DIBBITBLT mirroring or other WMF bitmap
records. A live Windows GDI/GDI+ probe on 2026-12-19 confirmed zero differing
pixels for signed META_STRETCHDIB destination mirrors with 4/8/24-bit sources,
both orientations and full or cropped rectangles. The later indexed 4/8-bit
forms and the 1-bit `META_SETDIBTODEV` addition are in
CUSTOM-ICON-WMF-INDEXED-DIB.md; the 16/32-bit direct-color and top-down
`META_SETDIBTODEV` addition is in CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md, and
its bounded scan-band and horizontal source-crop extension is in
CUSTOM-ICON-WMF-SETDIBTODEV.md.

Primary references: Microsoft [MS-WMF] sections 2.3.1.2, 2.3.1.2.1, 2.3.1.6,
2.2.2.3 and 2.2.2.9, the WMF TernaryRasterOperation SRCCOPY value, the Win32
BitBlt and StretchDIBits APIs, and the live Windows WMF writer record layouts.
