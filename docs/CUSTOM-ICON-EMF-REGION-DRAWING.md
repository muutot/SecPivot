# Bounded EMF region drawing

Development source, 2026-12-18. This extends classic EMF drawing admission
with rectangular-region fill, frame, inversion and paint records while
preserving the existing region, object, work and private-memory raster limits.

## Official record basis

Microsoft [MS-EMF] section 2.3.5.10 defines EMR_FILLRGN (71), section 2.3.5.11
defines EMR_FRAMERGN (72), section 2.3.5.13 defines EMR_INVERTRGN (73) and
section 2.3.5.14 defines EMR_PAINTRGN (74).
Each record starts with Type, Size, a RectL Bounds value and RgnDataSize
followed by a RegionData object (section 2.2.24). EMR_FILLRGN and
EMR_FRAMERGN additionally carry ihBrush before the region data; EMR_FRAMERGN
also carries signed Width and Height stroke values that Win32 FrameRgn defines
as the thickness of vertical and horizontal brush strokes. EMR_INVERTRGN
inverts the colors in the specified region. EMR_PAINTRGN uses the current brush
and carries no explicit brush handle.

The fixed header is 32 bytes for EMR_FILLRGN, 40 bytes for EMR_FRAMERGN and 28
bytes for both EMR_INVERTRGN and EMR_PAINTRGN. RegionData starts with a 32-byte
RegionDataHeader: rdhSize 32, type 1 (rectangles), count, data size and a
16-byte RectL bounds followed by 16-byte RectL entries.

## Admission and work

The record length must equal its header plus RgnDataSize, and the region data
must pass the existing bounded rectangular RGNDATA check: a 32-byte header,
type 1, one to 1024 positive rectangles, exact data length and every rectangle
inside the region-data bounds. Outer RectL bounds pass the bounded-coordinate
gate. Empty, truncated, padded or trailing region data refuses the input.

EMR_FILLRGN and EMR_FRAMERGN require ihBrush to name either a stock brush 0..5
with the 0x80000000 stock mask or a live Object::Brush in the EMF object table.
Missing, deleted, out-of-range, pen-typed and other invalid handles refuse the
complete file. EMR_FRAMERGN requires both stroke dimensions in 1..=4096.
EMR_INVERTRGN and EMR_PAINTRGN rely on device-context state and carry no
explicit brush handle.

These are direct drawing records and are refused inside an open path bracket.
Each record charges 128 work units plus four per region rectangle, matching
the bounded ExtSelectClipRgn accounting. GDI+ private-memory playback owns
region rasterization, frame construction and clipping; the parser does not
approximate them.

## Prepared evidence and acceptance

Portable tests cover created and stock brush handles, inversion without a brush,
multiple rectangles, invalid and deleted brushes, wrong object types, stroke
bounds, corrupt RGNDATA headers and bounds, outer coordinate overflow,
truncation, trailing data, path-bracket refusal and the exact aggregate work
boundary. A Windows test decodes a blue EMR_FILLRGN rectangle, a blue four-pixel
EMR_FRAMERGN border with transparent interior, an EMR_INVERTRGN rectangle that
turns a red canvas cyan inside its region, and a red EMR_PAINTRGN rectangle
drawn with the selected current brush, checking private-memory dimensions and
transparent exterior pixels. The sole verifier owns formatting, compilation,
tests, native pixels and final acceptance; failures go to an independent
repair agent.

Primary references: Microsoft [MS-EMF] sections 2.2.24, 2.3.5.10 through
2.3.5.11, 2.3.5.13 and 2.3.5.14; Win32 FillRgn, FrameRgn, InvertRgn and
PaintRgn; the EMRFILLRGN, EMRFRAMERGN, EMRINVERTRGN and EMRPAINTRGN
declarations in wingdi.h.
