# Bounded EMF window and viewport extent scaling

Development source, 2026-12-18. This extends classic EMF mapping-state
admission with the two relative extent-scaling records.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.7 defines EMR_SCALEVIEWPORTEXTEX (31) and
section 2.3.11.8 defines EMR_SCALEWINDOWEXTEX (32). Both are 24-byte records
laid out as Type, Size, xNum, xDenom, yNum and yDenom. The four operands are
signed integers and MUST NOT be zero. The old extent is multiplied by the
corresponding numerator and divided by its denominator
(`xNew = xOld * xNum / xDenom`). Section 2.3.11 requires the extent to remain
unchanged when the current mapping mode is fixed scale; only MM_ISOTROPIC (7)
and MM_ANISOTROPIC (8) are not fixed scale.

## Admission and work

Each record requires its exact 24-byte layout. Every operand must lie within
the existing balanced coordinate range `-1_000_000..=1_000_000` and must be
nonzero. The records change no primitive work and are refused inside an open
path bracket because BeginPath's drawing-function list excludes mapping-state
changes.

The decoder intentionally does not model the accumulated window or viewport
extent, matching the existing SetWindowExtEx/SetViewportExtEx admission.
GDI+ private-memory playback owns the mapping arithmetic and substitution for
fixed-scale modes; the operand bounds above keep every record well formed
without approximating playback. The final native canvas remains checked at
most 4096 per side and 4 Mi pixels before scan allocation, and the complete
input remains subject to the record, canvas and joint area-times-work limits.

## Prepared evidence and acceptance

Portable tests cover valid positive, negative and boundary operands, zero or
out-of-range refusal, exact layout and path-bracket refusal for both records.
A Windows test sets MM_ANISOTROPIC with matching 96-by-96 window and viewport
extents, draws the same red rectangle with no scale record, with
EMR_SCALEVIEWPORTEXTEX(2, 1, 1, 1) and with
EMR_SCALEWINDOWEXTEX(2, 1, 1, 1), and requires equal dimensions, visible red
pixels and byte-wise different output from the baseline. The sole verifier
owns formatting, compilation, tests, native pixels and final acceptance;
failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.21, 2.3.11, 2.3.11.7 and
2.3.11.8; Win32 SetMapMode, SetWindowExtEx, SetViewportExtEx,
ScaleWindowExtEx and ScaleViewportExtEx.
