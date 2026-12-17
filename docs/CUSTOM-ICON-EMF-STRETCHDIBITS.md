# Bounded EMF indexed and direct-color DIB transfers

Development source, 2026-12-18; extended 2026-12-19. This admits
EMR_STRETCHDIBITS for a complete embedded 4/8-bit indexed or 24/32-bit
direct-color bitmap copied from a bounded source rectangle at 1:1 scale into
the private in-memory icon canvas, including signed destination extents for
horizontal or vertical mirroring. Scaling remains refused. It complements the
bounded classic WMF bitmap transfers in CUSTOM-ICON-WMF-DIB.md while retaining
the existing input, record, object, coordinate, canvas and joint-work limits.

## Official record basis

Microsoft [MS-EMF] section 2.3.1.7 defines EMR_STRETCHDIBITS as record type
0x00000051. Its fixed header is 80 bytes: the 8-byte EMF record header and
72 bytes of record fields, followed by the variable bitmap buffer. Windows GDI
uses a 40-byte DIB header at offset 80, followed by any inline color table and
then the pixel bytes. Direct inspection of a Windows-emitted record confirmed
the field order and contiguous layout used by the admitted subset.

The fields before the bitmap buffer are Bounds, xDest, yDest, xSrc, ySrc,
cxSrc, cySrc, offBmiSrc, cbBmiSrc, offBitsSrc, cbBitsSrc, UsageSrc,
BitBltRasterOperation, cxDest and cyDest. Bounds and the destination
coordinates use the existing bounded EMF coordinate limit. Source coordinates
and extents must select a nonempty rectangle fully inside the DIB. The
destination extents must match the source extents in magnitude, and opposite
signs mirror the corresponding axis as specified by [MS-EMF].

For bottom-up DIBs both Windows GDI and GDI+ measure ySrc from the bottom of
the DIB, so every valid source band agrees. For top-down DIBs GDI+ measures
ySrc from the bottom, while GDI treats ySrc == 0 as the topmost row and ySrc

> 0 from the bottom; ySrc == 0 must therefore cover the full DIB height, and
> partial top-down bands require ySrc > 0.

## Admitted bitmap and transfer

The source data uses the same narrowly packed DIB form as the WMF transfer:

- a 40-byte BitmapInfoHeader from [MS-WMF] section 2.2.2.3;
- positive width and nonzero signed height whose absolute value is at most
  4096, allowing both bottom-up and top-down row order;
- one plane and BI_RGB compression;
- for 4-bit and 8-bit indexed sources, the complete 16-entry or 256-entry
  inline palette in 0x00RRGGBB form, zero or the full corresponding ColorUsed
  count, and no truncated, extra or noncanonical entries;
- for 24-bit and 32-bit direct-color sources, zero ColorUsed and no palette or
  masks; 32-bit reserved octets are ignored by GDI and GDI+ playback, so every
  transferred pixel is opaque;
- ImageSize either zero or the exact computed padded byte count;
- zero ColorImportant;
- four-byte scanline stride padding and no missing or appended bytes.

1-bit and 16-bit sources refuse. A 57-case Windows GDI/GDI+ probe showed that
1-bit playback diverges by 128 channel levels and 16-bit playback uses different
channel expansion in the two renderers, including a much larger top-down band
difference.

offBmiSrc must be 80, cbBmiSrc must be 40 plus four bytes for each of the
16 or 256 required indexed-palette entries (40 for 24/32-bit direct color),
offBitsSrc must equal 80 plus cbBmiSrc, and cbBitsSrc must equal the complete
computed padded pixel-byte count. The full record length must then equal
offBitsSrc plus that count. These exact checks exclude overlapping or truncated
buffers, unused gaps, trailing data, partial palettes and mask extensions.

UsageSrc must be DIB_RGB_COLORS and BitBltRasterOperation must be SRCCOPY
(0x00CC0020). xSrc and ySrc must be nonnegative, cxSrc and cySrc must be
positive, and xSrc + cxSrc and ySrc + cySrc must not exceed the DIB width and
height. A top-down DIB (negative height) additionally requires ySrc > 0 or
cySrc equal to the full DIB height; ySrc == 0 with a shorter top-down band
refuses. cxDest and cyDest must match cxSrc and cySrc in magnitude; a negative
destination extent mirrors that axis. Zero extents, unequal magnitudes and
scaling refuse. Normal EMF canvas and clip clipping still applies to the signed
destination origin.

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

Portable tests cover both DIB orientations, every valid ySrc/cySrc pair on an
eight-row DIB, bounded source crops on both axes, all four admitted depths,
zero/full ColorUsed and zero/exact ImageSize values, noncanonical and missing
palette refusals, 1/16-bit refusals, signed destination mirrors, out-of-bounds,
unequal-magnitude and scaled source refusals, resolution metadata, coordinate
and operation refusals, every fixed header field, overlap and exact-length
refusals, open-path refusal, full-DIB per-pixel accounting, aggregate work,
dimensions and the joint canvas/work limit. Windows tests decode bottom-up and
top-down indexed/direct-color sources in private memory and check exact
cropped and mirrored pixels, 32-bit reserved octets, transparent surroundings
and clipping. Portable state-coupling tests cover neutral and non-neutral
adjustments across modes 1 through 4 and SaveDC/RestoreDC.

A 72-case Windows GDI and GDI+ private-memory probe on a 24-bit 4x8 DIB
matched for all 36 bottom-up source bands and for top-down bands with ySrc > 0
or full height; top-down ySrc == 0 partial bands differed because GDI selects
the topmost rows while GDI+ selects the bottommost rows, so those bands are
refused.

A second 282-case Windows probe covered all admitted 4/8/24/32-bit sources and
both orientations on 4x8 DIBs, every admitted ySrc/cySrc pair with alternating
full-width and cropped horizontal bands, zero/full ColorUsed, zero/exact
ImageSize and 32-bit reserved bytes 0x00/0x40/0x80. Every case produced zero
differing pixels and maximum channel delta zero between GDI and GDI+.

A 70-case Windows probe covered EMR_STRETCHDIBITS on 4x4 4/8/24/32-bit sources
through both scanline orientations, full and cropped sources, and all four
destination sign combinations, plus clipped, off-canvas and diagnostic
destination bounds. All 64 equal-magnitude mirror cases matched GDI and GDI+
with zero differing pixels. Positive and negative 2x scaling each produced 63
differing pixels, so scaling remains refused.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This bounded record does not
complete the broader compatibility TODO for scaling, compressed or bitfield
images, 1/16-bit sources, masks or other EMF bitmap records.

Primary references: Microsoft [MS-EMF] section 2.3.1.7, [MS-WMF] sections
2.2.2.3, 2.2.2.9 and 2.1.1.31, the Win32 StretchDIBits API, and a
Windows-emitted EMR_STRETCHDIBITS record inspected field by field.
