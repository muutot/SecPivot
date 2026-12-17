# Bounded WMF META_SETDIBTODEV regions

Development source, 2026-12-18; scan-band and horizontal source-crop extension,
2026-12-19. This controls the classic WMF record that copies an embedded DIB
into the private in-memory icon canvas at 1:1 scale. The original full-image
form and its later direct-color and indexed extensions share the bounded
region rules below.

## Official record basis

Microsoft [MS-WMF] defines `META_SETDIBTODEV` (`0x0D33`) as a six-byte record
header, nine 16-bit fields and one variable DeviceIndependentBitmap. The fixed
part is 24 bytes: `ColorUsage`, `ScanCount`, `StartScan`, `yDib`, `xDib`,
`Height`, `Width`, `yDest` and `xDest`, in that order. Direct Windows GDI
metafile recording confirmed the 24-byte prefix and a DIB beginning at offset 24.

Only `DIB_RGB_COLORS` (`0`) is admitted. For the 24-bit form described here,
the DIB is a packed 40-byte `BitmapInfoHeader` with:

- positive width and nonzero signed height, accepting bottom-up and top-down
  rows;
- one plane and `BI_RGB` uncompressed storage;
- `ImageSize` either zero or the exact padded pixel byte count;
- zero `ColorUsed` and `ColorImportant` fields, with no color table or masks;
- four-byte padded rows and no missing or trailing bytes.

The later extension in `CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md` admits 16-bit and
32-bit direct-color forms and both row orientations. Indexed 1/4/8-bit forms
are covered by `CUSTOM-ICON-WMF-INDEXED-DIB.md`. Compression, color masks and
JPEG/PNG payloads remain refused; the fixed region rules below accept zero
`StartScan` and `yDib` with source coordinates inside the DIB.

## Admission and work

The copy is admitted as one bounded 1:1 source region:

- `ColorUsage`, `StartScan` and `yDib` must be zero;
- `ScanCount` must equal `Height`, and `1 <= Height <= abs(DIB height)`;
- `Width` must be positive, `xDib` must be nonnegative and
  `xDib + Width` must not exceed the DIB width;
- destination `yDest` and `xDest` retain the full signed 16-bit range, with
  normal canvas and clip clipping.

For a bottom-up DIB, a reduced `Height` selects the bottommost logical rows;
for a top-down DIB, it selects the topmost logical rows. The selected rows are
drawn in logical top-to-bottom order at `yDest..yDest+Height-1`. Starting at
`xDib`, `Width` columns are copied to `xDest..xDest+Width-1`. This mapping is
independent of the DIB memory-row order and applies at every admitted depth.

Live Windows private-memory probes compared GDI and GDI+ playback on 4-by-4
1/4/8/16/24/32-bit DIBs. Both row orientations, scan heights one through four,
full-height horizontal crops and right-edge one-column crops produced zero
differing pixels and zero maximum channel delta. Nonzero `StartScan` repeated
or shifted a row, positive `yDib` shifted or emptied the output, and an
over-wide horizontal crop was silently truncated. Those forms remain refused,
as do negative or zero extents and mismatched `ScanCount`/`Height`.

Because the record has no raster-operation field and `ColorUsage` is fixed to
literal RGB data, its result cannot depend on the selected logical palette or
on a device-dependent bitmap handle. No additional palette-state restriction
is imposed.

Each admitted record charges one primitive-work unit per pixel in the full
DIB. Repeated records accumulate against the existing 32768-unit aggregate
bound, and canvas area times work remains bounded by 64 Mi units. The 4096
per-side, 4 Mi-pixel canvas, 4096-record and 8 MiB input limits remain
authoritative. The DIB itself is also bounded by the existing 32768-pixel
embedded-bitmap point cap.

Placeable WMF uses its explicit header bounds. Ordinary WMF beginning with the
standard 18-byte header must establish one explicit stable recorded frame
before `META_SETDIBTODEV`; the ordinary-WMF pre-scan treats it as a drawing
record, so a later mapping change cannot move or rescale the frame between
draws.

## Prepared evidence and acceptance

Portable tests cover full images and bounded regions across all six admitted
depths and both row orientations. The 24-bit matrix spans scan heights one
through four and horizontal crops through the rightmost column; signed
destination extremes and ordinary-WMF frames are also checked. Rejection cases
cover wrong record type, non-RGB color usage, nonzero scan origin or source
row, negative or out-of-bounds horizontal crops, zero extents, mismatched
`ScanCount`/`Height`, malformed or unpadded DIB rows, missing and trailing
bytes, truncated records and mismatched record sizes. Work tests retain the
32768-pixel, aggregate and joint canvas/work limits, including a one-pixel
cropped view whose charge remains the full DIB.

Windows private-memory tests check exact pixels across 1/4/8/16/24/32-bit
DIBs and both orientations. The 24-bit matrix covers scan heights one through
four and full-width, cropped and right-edge columns; every depth also checks a
two-row horizontal crop with transparent surroundings. The original 3-by-2
baseline remains and requires identical bytes from placeable and ordinary
recorded-frame WMF.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. Bounded scan bands and
horizontal crops do not complete the broader compatibility TODO for
compressed, masked or other DIB forms. Indexed forms are in
CUSTOM-ICON-WMF-INDEXED-DIB.md, and the direct-color extension is in
CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md.

Primary references: Microsoft [MS-WMF] `META_SETDIBTODEV`,
DeviceIndependentBitmap section 2.2.2.9 and BitmapInfoHeader section 2.2.2.3;
Win32 `SetDIBitsToDevice`; the installed Windows SDK `wingdi.h`; and the
existing private-memory GDI+ playback path.
