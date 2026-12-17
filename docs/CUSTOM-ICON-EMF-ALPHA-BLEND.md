# Bounded EMF alpha blend

Development source, 2026-12-18; width, height, crop and scaling evidence added
2026-12-19. This admits `EMR_ALPHABLEND` for a bounded 32-bit DIB transfer.
The source may use a 40-byte BI_RGB header or a 52-byte BI_BITFIELDS header
with standard RGB masks, either bottom-up or top-down rows, a positive
top-left source crop and a positive destination size, optionally scaling the
source.
`AlphaFormat` zero copies the source colors opaquely while ignoring pixel
alpha bytes; `AlphaFormat` one accepts only binary premultiplied alpha, where
every pixel is fully transparent with zero RGB or fully opaque.
Semi-transparent pixels, constant-alpha blending at values other than 255,
nonzero source origins, source transforms, mirroring and other bitmap records
remain outside this subset.

## Windows record layout

Microsoft [MS-EMF] section 2.3.1.1 defines `EMR_ALPHABLEND` as record type
`0x00000072`. Its fixed prefix is 108 bytes:

- four-byte type and size, then destination Bounds at offsets 8 through 23;
- signed `xDest`, `yDest`, `cxDest` and `cyDest` at offsets 24 through 39;
- a four-byte `BLENDFUNCTION` at offset 40;
- signed `xSrc` and `ySrc` at offsets 44 and 48;
- the six-value `XformSrc` matrix at offsets 52 through 75;
- source background color at offset 76, source usage at 80, and the four
  bitmap offsets and sizes at 84, 88, 92 and 96;
- source width and height at offsets 100 and 104.

A Windows-emitted `GdiAlphaBlend` record with two-by-two source pixels was
inspected field by field. Windows placed the 52-byte bitmap header at offset
108 and the 16 pixel bytes at offset 160, making the complete record 176
bytes. It normalized top-down and bottom-up DIB sections to a positive
bottom-up height. The DIB header was the 40-byte `BitmapInfoHeader` followed
by 12 bytes of color masks for BI_BITFIELDS. A later Windows probe also
constructed and replayed both compact forms directly: the 40-byte BI_RGB
header places pixels at record offset 148, while the 52-byte BI_BITFIELDS
header places them at 160. A negative DIB height selects top-down rows in
both forms.

## Admission and pixel ownership

The fixed fields require `BlendOp` zero, `BlendFlags` zero,
`SourceConstantAlpha` 255, and `AlphaFormat` zero or `AC_SRC_ALPHA` (1). The
source origin is zero and `XformSrc` is the exact identity matrix
`[1, 0, 0, 1, 0, 0]`. Source usage is `DIB_RGB_COLORS`; the background color
accepts the existing bounded 24-bit ColorRef range.

The destination Bounds must exactly equal
`[xDest, yDest, xDest + cxDest - 1, yDest + cyDest - 1]`, with signed
coordinates inside the existing limit. `cxDest` and `cyDest` must be positive
and satisfy the shared dimension and area limits. They may differ from the
source extents to request scaling in either direction and with independent
horizontal and vertical ratios. Normal canvas and clip clipping at playback
still applies.

The bitmap header must begin at record offset 108 and its pixel bytes must
immediately follow the complete header, finishing exactly at the declared
record end with no trailing data. It requires a 40-byte header structure, a
positive width, a nonzero signed height, one plane and 32 bits per pixel.
The compact form is exactly 40 bytes with BI_RGB compression. The mask form is
exactly 52 bytes with BI_BITFIELDS compression, no color-table entries and
fixed masks `0x00FF0000`, `0x0000FF00` and `0x000000FF` for red, green and
blue. Header/pixel pairs that mix those forms refuse. The absolute DIB height
and the width must satisfy the shared limits, and `biSizeImage` is zero or the
exact unpadded byte count. Resolution metadata remains passed through as for
the existing DIB records.

Positive `cxSrc` and `cySrc` values select a top-left subrectangle that must fit
within the DIB dimensions. The source origin remains zero, so a crop cannot
move independently of the bitmap's top-left corner. Scaling maps that selected
rectangle onto the positive destination rectangle; signed destination extents
would mirror the result and therefore refuse.

With `AlphaFormat` one, every BGRA pixel in the complete source DIB must have
alpha zero or 255. An alpha-zero pixel must also have zero blue, green and red
bytes, which is the premultiplied form required for `AC_SRC_ALPHA`. Opaque
pixels retain their three color bytes unchanged. With `AlphaFormat` zero, all
pixel alpha bytes are ignored and the three color bytes replace the destination
opaque, including when a stored alpha byte is zero or partially transparent.
Binary alpha remains mandatory for `AlphaFormat` one because Windows GDI and
the private GDI+ playback surface differ for partially transparent pixels.

Each admitted record charges one primitive-work unit per pixel in the complete
source DIB, even when a smaller top-left source rectangle is selected or the
destination scales it. The existing 32768-unit aggregate bound,
4096-per-side canvas bound, 4 Mi-pixel canvas bound and 64 Mi-unit
canvas-area-times-work bound remain authoritative. An open EMF path bracket
refuses this immediate bitmap operation.

## Prepared evidence and acceptance

Portable tests cover both header forms, both row directions, zero and exact
image sizes, resolution metadata, signed destination coordinates, exact
Bounds, background-color limits, both valid `AlphaFormat` values, opaque
source alpha-byte independence, identity-transform and blend-field refusals,
invalid source crops and destination scales, mismatched header/compression
pairs, DIB header and mask refusals, semitransparent and non-premultiplied
transparent pixels, truncation, trailing data, open-path refusal and full-DIB
pixel work accounting after cropping or scaling.

Windows tests decode binary-alpha grids in private memory for all four
BI_RGB/BI_BITFIELDS and bottom-up/top-down combinations, require exact colors,
transparent holes and transparent surroundings, and compare every pixel
across those combinations. Further private-memory cases require a top-left
crop, a cropped 2x scale, and opaque `AlphaFormat` zero rendering with arbitrary
source alpha bytes. A clipped replay additionally checks that the transfer
honors the current rectangular EMF clip.

A 40-case Windows probe compared GDI playback with the private GDI+ surface.
Every admitted binary-alpha form, including both headers and directions,
top-left cropping, 2x, half-size, anisotropic and non-integer scaling, and
crop-plus-scale, produced zero pixel differences. Opaque `AlphaFormat` zero
with arbitrary alpha bytes also matched. Partially transparent pixels and
constant alpha values 1, 128 and 254 produced differences, while nonzero
source origins produced playback failures or inconsistent results; those
forms remain refused.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This bounded slice does not
admit partially transparent `AC_SRC_ALPHA` pixels, constant alpha below 255,
nonzero source origins, non-identity source transforms, mirroring, palettes,
other bit depths or other bitmap records. A separate bounded color-key
`EMR_TRANSPARENTBLT` slice is described in
[CUSTOM-ICON-EMF-TRANSPARENT-BLT.md](CUSTOM-ICON-EMF-TRANSPARENT-BLT.md).

Primary references: Microsoft [MS-EMF] sections 2.3.1.1 and 2.2.28,
[MS-WMF] sections 2.2.2.3 and 2.2.2.9, Win32 `AlphaBlend`, `BLENDFUNCTION`
and `AC_SRC_ALPHA`, plus a Windows-emitted `EMR_ALPHABLEND` record inspected
field by field.
