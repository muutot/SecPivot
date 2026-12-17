# Bounded WMF DIB stretch blit

Development source, 2026-12-18; extended 2026-12-19. This admits the
embedded-bitmap form of META_DIBSTRETCHBLT (0x0B41) for a packed opaque 24-bit
or complete-palette 4/8-bit BI_RGB DIB copied at 1:1 scale with SRCCOPY,
including signed destination extents for horizontal or vertical mirroring and
full uncropped top-down DIBs. It shares the existing WMF frame, record, object,
coordinate, canvas and joint-work limits.

## Official record basis

Microsoft [MS-WMF] defines the with-bitmap function value 0x0B41. Its fixed
header is 26 bytes: RecordSize, RecordFunction, RasterOperation, signed
SrcHeight, SrcWidth, YSrc, XSrc, DestHeight, DestWidth, YDest and XDest,
followed by one DeviceIndependentBitmap. The without-bitmap 0x0A41 form,
other function values and an absent or trailing DIB remain unsupported.

The embedded bitmap uses the same packed 40-byte BitmapInfoHeader and BI_RGB
rows as the other bounded WMF DIB records: positive width, nonzero signed
height, one plane, opaque 24-bit pixels or a complete-palette 4/8-bit indexed
form as described in `CUSTOM-ICON-WMF-INDEXED-DIB.md`, zero compression,
four-byte row padding, ImageSize zero or the exact padded byte count, and no
bytes before the header, after the pixels or inside the DIB beyond the
computed rows.

## Admission and work

RasterOperation must be SRCCOPY (0x00CC0020). Source heights and widths must be
positive, and each destination extent must equal the corresponding source
extent in magnitude. A negative destination width or height is admitted for
mirroring that axis; a zero extent, scaling, or unequal magnitudes refuse.
XSrc, YSrc and the selected source rectangle must be nonnegative and fit inside
the full DIB. Destination coordinates retain the signed 16-bit WMF range;
normal canvas and clip clipping still applies.

Bottom-up DIBs may use a full image or a bounded 1:1 source crop, with YSrc
measured from the logical top of the DIB. Full uncropped top-down DIBs are also
admitted. Windows playback measurements showed that GDI and GDI+ disagree for
cropped top-down META_DIBSTRETCHBLT input, so a top-down source crop still
refuses even though the full image and its signed destination mirrors match.

Each admitted record charges one primitive-work unit per pixel in the full
DIB, including pixels outside a cropped source rectangle. The existing
32768-unit aggregate bound, 4096-per-side canvas bound, 4 Mi-pixel canvas
bound and 64 Mi-unit canvas-area-times-work bound remain authoritative.
Placeable WMF uses its explicit header bounds. WMF beginning with the standard
18-byte header still requires one explicit stable recorded logical frame, and
a later mapping change cannot move or rescale that frame between bitmap draws.

## Prepared evidence and acceptance

Portable tests cover bottom-up full and cropped copies, full top-down copies,
every destination mirror sign, zero and exact ImageSize values, signed
destination extremes, record-function and raster operation refusals, scaling,
cropped top-down refusal, malformed and padded DIB refusals, ordinary-WMF frame
stability, full-DIB per-pixel accounting, dimensions, aggregate work and the
joint canvas/work limit. Windows tests decode full, cropped, top-down and
mirrored grids in private memory and check exact opaque pixels and transparent
surroundings.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This bounded case does not
complete the broader compatibility TODO for top-down cropped input, scaling,
other raster operations or without-bitmap forms. The later 4/8-bit indexed
addition is in CUSTOM-ICON-WMF-INDEXED-DIB.md. A live Windows GDI/GDI+ probe
on 2026-12-19 compared 4/8/24-bit full, cropped, top-down and signed-mirror
destinations: all admitted forms matched with zero differing pixels. The same
probe kept 2x/3x scaling and cropped top-down sources refused because their
private-memory GDI+ pixels differed from GDI.

Primary references: Microsoft [MS-WMF] META_DIBSTRETCHBLT,
DeviceIndependentBitmap section 2.2.2.9 and BitmapInfoHeader section 2.2.2.3,
the Win32 StretchDIBits SRCCOPY contract, and Windows GDI/GDI+ private-memory
playback comparisons.
