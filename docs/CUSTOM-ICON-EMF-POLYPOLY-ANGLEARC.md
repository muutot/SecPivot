# Bounded EMF PolyPoly and AngleArc records

Development source, 2026-12-18. This extends the classic EMF geometry decoder
after the prepared path, elliptical-arc and PolyDraw batches. Native acceptance
and publication ownership remain with the sole verifier and existing callers.

## Official record basis

Microsoft [MS-EMF] sections 2.3.5.28 through 2.3.5.31 define four related
records: EMR_POLYPOLYGON (8), EMR_POLYPOLYGON16 (91), EMR_POLYPOLYLINE (7) and
EMR_POLYPOLYLINE16 (90). Their 32-byte prefix contains the generic record
header, 16-byte RectL bounds, a group count at offset 24 and a total point
count at offset 28. A 32-bit count per group follows, then all points packed as
8-byte PointL entries for records 7/8 or 4-byte PointS entries for records
90/91. The record length is exactly `32 + groups * 4 + points * point_size`.

[MS-EMF] specifies at least two points for each PolyPolyline subpath. This
admission keeps the existing three-point minimum for polygons as well. The
group counts must sum exactly to the declared total, and every 32-bit PointL
passes the existing bounded-coordinate gate; PointS values already fit the
signed 16-bit range. The Win32 BeginPath documentation admits PolyPolygon and
PolyPolyline inside a path bracket.

[MS-EMF] section 2.3.5.1 defines EMR_ANGLEARC (41) as a 28-byte record:
8-byte header, 8-byte PointL center, 4-byte radius, and two IEEE-754 single
precision angles. The Win32 AngleArc documentation requires a positive radius,
defines angles in degrees and states that a sweep above 360 degrees repeats.
It also incorporates the current pen and updates the current drawing position,
and BeginPath lists AngleArc among the supported construction functions.

## Admission and work

PolyPoly records require a nonzero group count, a total point count at most the
existing 32768 ceiling, at most 16384 groups (the two-point minimum bound),
exact byte layout and matching group sums. Each 32-bit point is checked before
charging one work unit per point. The same charge enters an open path bracket
and is paid again when the completed path is painted or clipped, using the
existing weighted path owner. The record-size, file-size, canvas-area product
and aggregate-work ceilings therefore compose without a new allocation path.

AngleArc accepts only a positive radius in 1..=4096, finite start and sweep
angles within +/-3600 degrees, and bounded center coordinates. Its charge is
128 work units per started 360-degree turn, with a minimum of one turn, and it
flows through the same direct/path accumulator as elliptical arcs. Non-finite
inputs, unbounded repetition, negative/zero radii and truncated or trailing
bytes refuse the complete input before native playback. No trigonometry or
floating-point rasterization is reproduced in the admission parser.

The new records keep the existing object lifecycle, SaveDC/RestoreDC rules,
record count, maximum 4 Mi pixels, 64 Mi point-work product and
private-memory GDI+ renderer. Text, fonts, embedded images, profiles,
comments/EMF+, arbitrary transforms and unsupported records remain refused;
this is a bounded compatibility extension, not complete GDI+ or KeePass parity.

## Prepared evidence and acceptance

Two portable groups cover PolyPoly layout, exact widths, group minima, total
matching, 32-bit coordinates, path accumulation and aggregate limits, plus
AngleArc radius/angle/NaN/overflow validation and per-turn work. One Windows
group prepares private-memory pixels for both PolyPolygon widths, both
PolyPolyline widths and AngleArc endpoints. Existing path, ellipse, PolyDraw,
WMF, raster, PNG publication and KDBX fixtures remain unchanged.

Root prepares source and fixtures only. The sole verifier owns formatting,
compilation, tests, native GDI+ pixels and final product acceptance. Real
failures go to an independent repair agent; no broad compatibility TODO is
checked from this commit.

Primary references: Microsoft Learn `[MS-EMF]` EMR_POLYPOLYGON (2.3.5.28),
EMR_POLYPOLYGON16 (2.3.5.29), EMR_POLYPOLYLINE (2.3.5.30),
EMR_POLYPOLYLINE16 (2.3.5.31), EMR_ANGLEARC (2.3.5.1), and the Win32
PolyPolygon, PolyPolyline, AngleArc and BeginPath documentation.
