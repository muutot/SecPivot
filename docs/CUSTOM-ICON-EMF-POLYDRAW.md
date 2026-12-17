# Bounded EMF PolyDraw records

Development source, 2026-12-18. This extends the classic EMF path and
elliptical-arc batches. The existing Windows renderer and publication owners
remain unchanged; native acceptance belongs to the sole verifier.

## Official record basis

Microsoft [MS-EMF] sections 2.3.5.20 and 2.3.5.21 define EMR_POLYDRAW (56) and
EMR_POLYDRAW16 (92). Both start with the 28-byte generic record prefix: header,
16-byte RectL bounds and a point count at offset 24. The point array follows,
using 8-byte PointL entries for record 56 or 4-byte PointS entries for record
92, followed by one type byte per point and alignment to the next 4-byte record
boundary.

The Point enumeration in [MS-EMF] section 2.1.26 defines PT_LINETO (2),
PT_BEZIERTO (4) and PT_MOVETO (6); PT_CLOSEFIGURE (1) combines only with
LINETO or BEZIERTO. Bezier points occur in complete groups of three whose last
point may carry the closing flag. The Win32 PolyDraw documentation states that
the operation updates the current position, draws only with the current pen
and adds to the active BeginPath bracket.

## Admission and work

The decoder requires at least one point, exact aligned record length, bounded
RectL coordinates and a valid type sequence. A signed 16-bit Polydraw16 point
already lies within the global coordinate gate; every 32-bit Polydraw point is
checked individually. The only admitted type bytes are MOVETO (6), LINETO (2
or 3) and BEZIERTO (4 or 5). A Bezier run must be a three-byte group of the
form 4, 4, 4-or-5; a close flag on either of the first two positions or an
isolated/short Bezier point is refused. Alignment padding is accepted only as
the exact number of bytes needed to reach the next 4-byte record boundary.

MOVETO and LINETO each cost two work units, matching the existing point/line
records. Each complete Bezier group costs 96 units, matching three admitted
BezierTo points at 32 units each. The weighted amount passes through the same
path-work accumulator as MoveTo, LineTo, Polygon, Polyline, curves, arcs and
PolyLineTo, so PolyDraw inside an open BeginPath contributes to both the
aggregate ceiling and the charge later made when that path is filled, stroked
or used as a clip. The 32768 aggregate work ceiling, area product, object and
record ceilings, bounded coordinate range and full-file refusal are unchanged.

PolyDraw and PolyDraw16 are admitted inside an open supported path bracket and
outside one as direct pen drawing. They do not create a raster fallback, parse
embedded data or change the private-memory renderer. A malformed type sequence
or missing/extra alignment byte refuses the entire file before native playback.

AngleArc, text/font records, bitmap records, escapes, comments/EMF+, external
profiles, arbitrary transforms and other unsupported records remain refused.
This is a bounded compatibility extension rather than a claim of complete
GDI+ or KeePass codec parity.

## Prepared evidence

Two portable groups cover exact aligned layout, allowed/refused point-type
sequences, 32-bit point coordinates, path work accumulation and both point
widths at the 32768 aggregate boundary. One Windows group prepares private
memory GDI+ rendering for filled PolyDraw polygons and Bezier curves in both
record widths. Existing raster, path, arc, WMF, PNG publication and encrypted
KDBX fixtures are unchanged.

Root only prepared source and fixtures. The sole verifier owns formatting,
compilation, tests, native GDI+ pixels and final product acceptance. Any real
failure goes to an independent repair agent; no broad TODO is checked from this
commit.

Primary references: Microsoft Learn `[MS-EMF]` EMR_POLYDRAW (section 2.3.5.20),
EMR_POLYDRAW16 (section 2.3.5.21), Point Enumeration (section 2.1.26) and the
Win32 PolyDraw and BeginPath documentation.
