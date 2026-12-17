# Bounded EMF mapper, stretch, miter and color-adjustment state

Development source, 2026-12-19. This extends classic EMF state admission with
four state records whose effects can be observed by the admitted text,
geometric-pen and bitmap subset.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.20 defines EMR_SETMAPPERFLAGS (16) as a
12-byte record whose Flags field is 0 (the font mapper is not limited to
matching the device aspect ratio) or 1 (only matching fonts are selected).
Section 2.3.11.24 defines EMR_SETSTRETCHBLTMODE (21) as a 12-byte record whose
StretchMode is one of the four StretchMode enumerators: BLACKONWHITE (1),
WHITEONBLACK (2), COLORONCOLOR (3) or HALFTONE (4). Section 2.3.11.13 defines
EMR_SETCOLORADJUSTMENT (23), and section 2.3.11.21 defines
EMR_SETMITERLIMIT (58).

MS-EMF defines the EMR_SETMITERLIMIT MiterLimit field as a 32-bit unsigned
integer. The Win32 SetMiterLimit API accepts a FLOAT, but the Windows GDI EMF
recorder stores the truncated integer field: 1.5 becomes 1, 2.5 becomes 2 and
10.0 becomes 10. Treating the record bytes as an f32 therefore rejects real
Windows output and interprets FLOAT bit patterns as enormous integer limits.

## Admission and work

SetMapperFlags accepts only 0 or 1 in its exact 12-byte layout. Bounded EMF
font creation and horizontal text are admitted, and Windows GDI/GDI+ probes
with Arial, ExtTextOut, anisotropic mapping and explicit font width produced
identical pixels for flags 0 and 1. The state is therefore replay-neutral for
the admitted subset.

SetStretchBltMode accepts 1 through 4 in its exact 12-byte layout. Stretch mode
and the color-adjustment flag from CUSTOM-ICON-EMF-COLOR-ADJUSTMENT.md are
saved and restored by SaveDC/RestoreDC. Non-neutral color adjustment is
refused for EMR_BITBLT at every mode and for EMR_STRETCHBLT/EMR_STRETCHDIBITS
outside HALFTONE (4); it remains admitted under HALFTONE.
EMR_SETDIBITSTODEVICE, EMR_ALPHABLEND and EMR_TRANSPARENTBLT are unaffected on
both playback paths.

SetMiterLimit requires its exact 12-byte layout and accepts the unsigned
integer range 0..=65,535. Zero is a no-op that preserves the previous limit.
For an acute geometric-pen join, 1 through 3 selects a bevel and 4 through
65,535 selects a miter. Windows GDI and GDI+ agree for the tested values up to
1,000,000, but GDI fails once the stored integer reaches 16,777,216. The
bounded 16-bit ceiling deliberately refuses those oversized values and every
FLOAT bit pattern (for example 1.0f is 0x3f800000) while covering ordinary
recorded limits. EMR_EXTCREATEPEN geometric joins are admitted, so this state
is observable rather than dead input.

Each of these four records changes no primitive work and is refused inside an
open path bracket because BeginPath's drawing-function list excludes these
state changes. The complete input remains subject to the existing record,
coordinate, object, canvas and joint area-times-work limits. GDI+
private-memory playback remains the sole raster owner; each setting is neither
approximated nor interpreted in admission.

## Prepared evidence and acceptance

Portable tests cover exact layouts, accepted and refused values, path-bracket
refusal, integer miter limits, rejection of FLOAT bit patterns, the complete
color-adjustment/stretch-mode bitmap matrix, and SaveDC/RestoreDC recovery. A
Windows rectangle test renders a red rectangle baseline and the same rectangle
after valid SetMapperFlags(1), SetStretchBltMode(4) and SetMiterLimit(1)
records, requiring equal dimensions, a visible red center pixel and
byte-identical RGBA output. A geometric-pen polyline test renders limit 1,
limit 10 and limit 0: limit 0 matches the default, 1 produces a bevel, 10
produces a miter, a later 0 preserves 1, and a later 10 overrides it.

Windows GDI/GDI+ private-memory probes also verified the mapper state with the
admitted font/text subset, integer miter behavior across 0..1,000,000, GDI's
failure at 16,777,216, and the color-adjustment bitmap-state coupling described
above. The sole verifier owns formatting, compilation, tests, native pixels
and final acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.2.2, 2.3.11, 2.3.11.13,
2.3.11.20, 2.3.11.21 and 2.3.11.24; Win32 SetMiterLimit, CreatePenIndirect,
ExtCreatePen, SetMapperFlags and SetStretchBltMode; GDI cosmetic and geometric
pens and GDI+ metafile playback.
