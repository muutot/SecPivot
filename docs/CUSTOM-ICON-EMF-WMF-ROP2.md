# Bounded deterministic EMF/WMF ROP2 state

Development source, 2026-12-18. This expands the existing COPYPEN-only raster
operation state with the constant and no-operation modes whose GDI+ playback
results are exact on the decoder's private transparent ARGB canvas.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.23 defines EMR_SETROP2 (20) as a 12-byte
record with the common 8-byte header followed by a 32-bit ROP2Mode.
Microsoft [MS-WMF] section 2.3.5.22 defines META_SETROP2 (0x0104) as an 8-byte
record with the common 6-byte WMF header followed by a 16-bit Binary
RasterOperation value. The operation chooses how GDI combines the selected
pen and filled-object foreground with the destination.

The decoder admits four modes:

- R2_BLACK (1) writes black.
- R2_NOTCOPYPEN (4) writes the bitwise complement of the selected foreground.
- R2_NOP (11) leaves the destination unchanged and therefore suppresses the
  affected stroke or fill.
- R2_COPYPEN (13) writes the selected pen or brush foreground.
- R2_WHITE (16) writes white.

Windows GDI+ private-memory playback produces exact opaque black, complement,
selected pen color and opaque white for the non-operation modes, including
over a transparent ARGB destination; a red pen produces opaque cyan for
R2_NOTCOPYPEN. R2_NOP produces no changed pixels. Destination-dependent
inversion and combination modes, including R2_NOT (6) and R2_XORPEN (7),
produced dithered non-primary colors on the same transparent canvas and are
refused.

## Admission and coupling

EMR_SETROP2 must be exactly 12 bytes and META_SETROP2 exactly 8 bytes. Their
mode must be one of the five values above; zero, unknown values and all other
documented R2 modes refuse the complete input. The mode is replayed by GDI+
for subsequently admitted pen and brush drawing; admission does not
approximate the raster operation itself.

Both state records have no object handles, do not modify the validator's
object, path, clip or mapping ownership, and add no primitive-work units.
They remain subject to the existing record, coordinate, canvas and
area-times-work limits. As with other state records, they are refused inside
an open EMF path bracket.

## Prepared evidence and acceptance

Portable tests cover both exact layouts for all five admitted modes, zero and
other R2 values, truncated and trailing records, and unchanged work
accounting. A Windows test renders a red three-unit outline with a null brush
through both EMF and WMF playback and checks exact opaque black, selected red,
opaque cyan, opaque white and fully unchanged transparent results. The sole verifier owns
formatting, compilation, tests, native pixels and final acceptance; real
failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] section 2.3.11.23, [MS-WMF] sections
2.1.1.2 and 2.3.5.22, and the wingdi.h R2_BLACK, R2_NOTCOPYPEN, R2_NOP,
R2_COPYPEN and R2_WHITE values.
