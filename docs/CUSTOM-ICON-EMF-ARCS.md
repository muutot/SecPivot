# Bounded EMF elliptical arcs and PolyLineTo

Development source, 2026-12-18. This extends the classic EMF icon decoder on
top of the prepared path-record batch. Native execution and final acceptance
remain with the sole verifier.

## Official record basis

Microsoft [MS-EMF] sections 2.3.5.2, 2.3.5.3, 2.3.5.4 and 2.3.5.15 define
EMR_ARC (45), EMR_ARCTO (55), EMR_CHORD (46) and EMR_PIE (47). Each is an
8-byte record header followed by a 16-byte inclusive RectL box and two PointL
radial vectors, for an exact 40-byte record. ArcTo resets the current drawing
position; Arc, Chord and Pie do not. An equal start/end vector for Chord is
defined as a complete ellipse. Section 2.3.11.9 defines the 12-byte
EMR_SETARCDIRECTION record with AD_COUNTERCLOCKWISE (1) or AD_CLOCKWISE (2).

Sections 2.3.5.26 and 2.3.5.27 define EMR_POLYLINETO (6) and
EMR_POLYLINETO16 (89). Both carry the generic 16-byte bounds and a point count
at offset 24, followed by that many PointL (8-byte) or PointS (4-byte) entries.
One point already draws from the current position to that point; zero points
are not admitted. Both begin with the existing 28-byte record prefix.

The BeginPath API documentation admits Arc, ArcTo, Chord, Pie and PolyLineTo
inside a path bracket. The existing bounded pen, brush, coordinate and object
rules apply unchanged. SetArcDirection is admitted only outside an open bracket
because BeginPath's documented construction set does not include state-mode
changes.

## Admission and work

Arc-like records validate the exact 40-byte width, all four box coordinates
and both radial vectors through the existing bounded-coordinate gate. They
enter both direct drawing and the existing path state. Each costs 128 work
units: the conservative equivalent of four cubic curve segments for a full
ellipse. PolyLineTo validates the exact declared point width and count before
charging one unit per point. A count of one is valid for the "...To" form;
ordinary Polyline and Polygon retain their two-/three-point minima.

The two PolyLineTo records are also admitted inside the prepared EMF path
bracket, share its construction and paint accounting, and commit no coordinates
from 16-bit points outside the existing signed range. Arc-like records retain
their direct drawing meaning outside a bracket; inside an open bracket they add
the same recorded work to the closed path used by the path-record batch. The
existing aggregate 32768 work ceiling, canvas-area product, 4096 record
ceiling, object lifecycle and full-file refusal remain in force.

SetArcDirection accepts only values 1 and 2 and costs no primitive work. The
admission model does not try to reproduce a display-list or CPU deadline. A
closed path may still remain at EOF, while an open bracket is refused.

AngleArc, PolyDraw/PolyDraw16, general arc-direction effects outside these
records, arbitrary transforms, text and all previously unsupported records
remain refused. This is a bounded extension, not complete GDI+ or KeePass
codec parity.

## Prepared evidence

Two portable groups cover exact arc/box/vector layout, direction values,
path-bracket placement and the 128-unit aggregate boundary; PolyLineTo covers
one- and multi-point forms, both point widths, truncation/trailing bytes, path
construction and the point ceiling. One Windows group prepares private-memory
pixels for Arc, ArcTo, Chord, Pie and both PolyLineTo widths, using only the
existing in-memory metafile/ARGB renderer. Existing path, curve, WMF, codec,
publication and KDBX fixtures are unchanged.

Root only prepared source and fixtures. The sole verifier owns compilation,
formatting, tests, native GDI+ pixels and final product acceptance. Real
failures go to an independent repair agent; no broad TODO is checked from this
commit.

Primary references: Microsoft Learn `[MS-EMF]` sections 2.3.5.2, 2.3.5.3,
2.3.5.4, 2.3.5.15, 2.3.5.26, 2.3.5.27, 2.3.11.9 and the Win32 BeginPath,
Arc, ArcTo, Chord, Pie, PolyLineTo and SetArcDirection documentation.
