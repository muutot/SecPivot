# Bounded EMF color-key bitmap transfer

Development, 2026-12-18; depth, height, crop and scaling evidence added
2026-12-19. `EMR_TRANSPARENTBLT` (record type 116) is admitted for a bounded
transfer of a four-, eight-, 24- or 32-bit BI_RGB bitmap within the shared DIB
dimension limits. `cxSrc` and `cySrc` may select a positive top-left
subrectangle of the DIB, and the positive destination width and height may
scale that source extent independently. This supplies a color-key transparency
path distinct from `EMR_ALPHABLEND` binary alpha.

## Admitted slice

- The fixed prefix is 108 bytes; a 40-byte `BITMAPINFOHEADER` begins at offset 108. Indexed color tables follow the header, so the packed bits begin at
  offset 148 plus four bytes per palette entry. `cbBmiSrc` is exact and the
  record ends after the complete bit buffer, including padding rows, with no
  trailing data.
- The source is uncompressed BI_RGB, one plane, using `DIB_RGB_COLORS`.
  Four- and eight-bit sources require a complete 16- or 256-entry
  `0x00RRGGBB` palette and `biClrUsed` is either zero or that full count.
  Twenty-four- and 32-bit sources are direct color with no palette,
  `biClrUsed == 0`, and ignored 32-bit reserved bytes. One- and 16-bit sources
  refuse because Windows GDI and GDI+ do not agree on their pixels.
  `ImageSize` is zero or the exact padded bit-buffer length. Dimensions are
  positive after accounting for top-down DIBs.
- Source height is bounded by the shared DIB dimension and pixel limits. GDI
  and GDI+ agree at the metafile's intrinsic size for every admitted source
  height; the decoder replays at that size and never rescales the metafile. The
  earlier two-scanline restriction was a probe artifact: the old probe compared
  GDI drawing at 24x24 with GDI+ drawing a metafile whose intrinsic size is
  25x25.
- The source transform is identity. `xSrc` and `ySrc` are zero, while positive
  `cxSrc` and `cySrc` values do not exceed the DIB dimensions. Destination
  width and height are independent of those source extents, so a top-left crop
  may be enlarged, reduced or scaled by different horizontal and vertical
  factors. Translation of the source origin and mirroring refuse. The crop
  probe confirmed that bottom-up and top-down DIBs select the same visual
  top-left extent.
- Destination width and height are positive and bounded by the same
  per-side and area limits as other raster transfers; `Bounds` is exactly the
  inclusive destination rectangle. Coordinates remain inside the shared
  `MAX_COORDINATE` range.
- `TransparentColor` and `BkColorSrc` each pass the strict ColorRef range check;
  they remain independent fields. The source pixels keep their RGB values and
  are not interpreted as alpha. A pixel equal to `TransparentColor` leaves the
  destination unchanged, while other pixels replace it.
- The bitmap transfer is refused inside an open EMF path bracket. It charges
  one primitive-work unit for every source pixel, including transparent and
  padded pixels, before the shared aggregate and canvas-area limits apply.

All other forms remain refused: one- and 16-bit sources, masks, noncanonical
or invalid palettes, source extents outside the DIB, mirroring, non-identity
source transforms, nonzero source origins, mismatched bounds and extra records
or trailing bytes. `EMR_MASKBLT` and `EMR_PLGBLT` keep their separate refusal
policy.

## Prepared evidence and acceptance

Portable tests cover four-, eight-, 24- and 32-bit sources, bottom-up and
top-down rows, zero and exact image sizes, full and zero-used indexed palettes,
ignored 32-bit reserved bytes, extreme destination coordinates, independent
transparent/background colors, identity transforms, exact bounds and source
extents, independent destination-size admission and refusal, DIB header,
palette and extent refusals, tall full and cropped sources at heights 3, 8, 16
and 31, truncation, trailing data, open paths, full-DIB work accounting for
cropped and scaled transfers, aggregate repeat refusal and the joint
canvas-area budget.

The Windows private-memory test paints an underlying destination rectangle,
replays the candidate record and requires exact source colors at opaque pixels,
the underlying color at color-key holes and transparency outside the
destination. It runs across every admitted bit depth, both DIB orientations,
both palette-use modes, both zero/exact image-size metadata and the bounded
32-bit reserved-byte values. A compact scaled-source case additionally checks
enlargement, reduction, anisotropic scaling and a cropped source over a
color-key underlying rectangle. Tall-source cases also cover full and cropped
transfers at heights 3, 8 and 16, with and without an underlying rectangle.
The `emf-transparentblt-crop-probe-20261219` probe found exact parity for all 48
admitted top-left source-extent combinations across the four depths and both
row orientations; nonzero `xSrc`/`ySrc` values were rejected by Windows
playback.

The `emf-transparent-tall-probe-20261219` native GDI+ probe checked 96 cases at
heights 3, 4, 5, 8 and 16 across all four depths, both row orientations, full
and cropped sources, zero and exact `ImageSize`, zero and full `biClrUsed`, an
underlying yellow rectangle and the 32-bit reserved byte 0x80; all 96 matched
the expected pixels. The `emf-transparent-very-tall-probe-20261219` probe added
20 cases at heights 32, 64, 128, 256 and 512 for four- and 24-bit sources in
both orientations; all 20 matched. The
`emf-transparent-height-recheck-20261219` native-path recheck showed that the
old depth probe's two-row cutoff came from comparing GDI at 24x24 with GDI+ at
that metafile's 25x25 intrinsic size; GDI+ drawn at the intrinsic size matched
the source pixels, and a 97x49-header metafile replayed at its 98x50 intrinsic
size matched GDI output with zero differences.

The `emf-transparentblt-scale-probe-20261219` probe used a self-consistent
metafile header and compared 480 multi-color resize, crop, palette and
reserved-byte cases, 512 axial size-scan cases and 112 targeted resize cases.
All 1,104 cases matched GDI+ with zero difference across 4/8/24/32-bit sources,
both row orientations, up/down and anisotropic scaling, cropped sources, zero
and full palettes, and zero or exact `ImageSize`. The sampling follows the
destination-pixel center:

```text
source_x = ((2 * dx + 1) * source_width) / (2 * destination_width)
source_y = ((2 * dy + 1) * source_height) / (2 * destination_height)
```

The earlier crop probe's scaling mismatches came from replaying GDI at its
96x48 logical frame while comparing GDI+ at the metafile's 97x49 intrinsic
size; once the header and comparison geometry are consistent, the differences
disappear.

The 177-case `emf-transparent-bitblt-mirror-probe-20261219` probe checked signed
destination extents. Every `EMR_TRANSPARENTBLT` case with a negative destination
width or height failed GDI playback and painted nothing through GDI+;
positive-size controls had identical GDI and GDI+ output. Mirroring therefore
remains refused.

The sole verifier owns compilation, formatting, native execution and final
acceptance. A real failure goes to an independent repair agent. This narrow
slice does not close the broad classic-record compatibility TODO.

Primary reference: Microsoft [MS-EMF] section 2.3.1.8 and Win32
`EMRTRANSPARENTBLT`; the layout is checked against the installed Windows SDK
header and shares the bounded `emf_dib_transfer_layout` admission contract.
