# Bounded EMF StretchBlt DIB transfer

Development source, 2026-12-18; extended 2026-12-19. This admits
EMR_STRETCHBLT for an opaque 4/8-bit indexed or 24/32-bit direct-color DIB
copied from a bounded source rectangle at 1:1 scale through the identity source
transform, including signed destination extents for horizontal or vertical
mirroring. It shares the DIB rules in CUSTOM-ICON-EMF-STRETCHDIBITS.md and
retains the existing input, record, object, coordinate, canvas and joint-work
limits.

## Official record basis

Microsoft [MS-EMF] section 2.3.1.6 defines EMR_STRETCHBLT as record type
0x0000004D. Its fixed header is 108 bytes: the 8-byte EMF record header and
100 bytes of fields. Windows GDI places the 40-byte DIB header at offset 108,
followed by any inline color table and pixel bytes when the bitmap buffer is
contiguous. A Windows-emitted record generated with the Win32 StretchBlt API
confirmed the identity transform bit pattern and field order for both DIB
scanline orientations.

After Bounds, the fields are xDest, yDest, cxDest, cyDest,
BitBltRasterOperation, xSrc, ySrc, the six-value XformSrc, BkColorSrc,
UsageSrc, offBmiSrc, cbBmiSrc, offBitsSrc, cbBitsSrc, cxSrc and cySrc.
Unlike EMR_BITBLT, this record carries independent source and destination
extents. Source extents remain positive; a destination extent may equal its
source extent or that extent's negative for horizontal or vertical mirroring.
Zero, unequal magnitudes and scaling refuse.

## Admission and work

The bitmap uses the same complete DIB contract as EMR_STRETCHDIBITS: a
40-byte BitmapInfoHeader, positive width, nonzero signed height, one plane,
BI_RGB, four-byte row padding and ImageSize zero or the exact padded byte
count. Four- and eight-bit sources require the complete 16/256-entry
0x00RRGGBB palette with ColorUsed zero or the full entry count; 24/32-bit
sources require zero ColorUsed and no palette or masks, and 32-bit reserved
octets stay opaque. One-bit and 16-bit sources refuse because Windows GDI and
GDI+ pixels differ.

The record must place the header at 108, report cbBmiSrc as 40 plus four bytes
per required indexed-palette entry (40 for direct color), place the bits at
108 plus cbBmiSrc, and report cbBitsSrc equal to the complete padded pixel
count. The record must end immediately after those pixel bytes.

BitBltRasterOperation must be SRCCOPY (0x00CC0020), UsageSrc must be
DIB_RGB_COLORS and XformSrc must be exactly the identity matrix
[1, 0, 0, 1, 0, 0]. BkColorSrc accepts the existing bounded 24-bit ColorRef
range; SRCCOPY does not combine the source with that background color.

xSrc and ySrc must be nonnegative, cxSrc and cySrc must be positive, and
xSrc + cxSrc and ySrc + cySrc must not exceed the DIB width and height.
For bottom-up DIBs both Windows GDI and GDI+ measure ySrc from the top and
agree on every valid source band. For top-down DIBs GDI measures ySrc from the
top while GDI+ measures it from the bottom, so a top-down band is admitted
only when it is vertically centered (`2 * ySrc + cySrc == DIB height`);
asymmetric top-down bands refuse. cxDest and cyDest must match cxSrc and cySrc
in magnitude; a negative destination extent mirrors that axis. Zero extents,
unequal magnitudes and scaling refuse. Direct Windows playback comparison
showed GDI and GDI+ agree for full and centered 1:1 rectangles, including every
signed destination mirror, but differ on asymmetric top-down rows and scaled
output, so those forms are refused. Normal EMF canvas and clip mapping still
applies to the signed destination origin.

When the current ColorAdjustment is non-neutral, this record is admitted only
with STRETCH_HALFTONE (4), where both Windows GDI and GDI+ apply it. Modes 1
through 3 refuse because GDI ignores the adjustment while GDI+ applies it.
Neutral adjustment remains admissible under all modes, and SaveDC/RestoreDC
restore both states; see CUSTOM-ICON-EMF-COLOR-ADJUSTMENT.md.

Each admitted record charges one primitive-work unit per pixel in the full
DIB, including pixels outside a cropped source rectangle. The existing
32768-unit aggregate bound, 4096-per-side canvas bound, 4 Mi-pixel canvas
bound and 64 Mi-unit canvas-area-times-work bound remain authoritative. An
open EMF path bracket refuses this immediate bitmap transfer so it cannot be
mixed into a deferred vector path.

## Prepared evidence and acceptance

Portable tests cover all four admitted depths, both DIB orientations, every
valid ySrc/cySrc pair on an eight-row DIB (admitting only vertically centered
top-down bands), bounded source crops on both axes, complete and noncanonical
palette refusals, monochrome/16-bit refusals, signed destination mirrors,
scaled, unequal-magnitude and out-of-bounds source refusals, zero and exact
ImageSize values, signed coordinate and background-color limits,
identity-transform and SRCCOPY refusals, exact offsets and lengths, open-path
refusal, full-DIB per-pixel accounting, aggregate work, dimensions and the
joint canvas/work limit. Windows tests decode full grids, centered
indexed/direct-color rectangles and opaque 32-bit sources in private memory for
both scanline orientations, check exact pixels, transparent surroundings and
clipping, cover every source and mirror combination for paletted, 24-bit and
opaque 32-bit rows, and require asymmetric top-down bands to refuse. Portable
state-coupling tests cover neutral and non-neutral adjustments across modes 1
through 4 and SaveDC/RestoreDC.

A 72-case Windows GDI and GDI+ private-memory probe on a 24-bit 4x8 DIB
matched for all 36 bottom-up source bands and, for top-down DIBs, only the
four vertically centered bands (`2 * ySrc + cySrc == 8`). On asymmetric
top-down bands GDI measures ySrc from the top while GDI+ measures it from the
bottom.

An 80-case Windows GDI and GDI+ private-memory probe covered both EMR_STRETCHBLT
and EMR_BITBLT on 4x4 DIBs across all four depths, both orientations,
full/horizontal/centered crops, zero/full ColorUsed, zero/exact ImageSize and
32-bit reserved bytes 0x00/0x40/0x80; every case matched with zero differing
pixels and maximum channel delta zero.

A 70-case Windows probe covered EMR_STRETCHBLT on 4x4 4/8/24/32-bit sources
through both scanline orientations, full and cropped sources, and all four
destination sign combinations, plus clipped, off-canvas and diagnostic
destination bounds. All 64 equal-magnitude mirror cases matched GDI and GDI+
with zero differing pixels. Positive and negative 2x scaling each produced 63
differing pixels, so scaling remains refused.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This bounded record does not
complete the broader compatibility TODO for scaled or otherwise transformed
sources, compressed or bitfield images, 1/16-bit sources, masks or other EMF
bitmap records.

Primary references: Microsoft [MS-EMF] section 2.3.1.6, [MS-WMF] sections
2.2.2.3, 2.2.2.9 and 2.1.1.31, the Win32 StretchBlt API, and a Windows-emitted
EMR_STRETCHBLT record inspected field by field.
