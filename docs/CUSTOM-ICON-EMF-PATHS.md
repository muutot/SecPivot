# Bounded EMF path records

Development source, 2026-12-18. This extends the classic EMF icon decoder.
Native execution, the renderer owners and the broad compatibility TODO remain
unchanged until the sole verifier completes this batch.

## Official record basis

Microsoft [MS-EMF] section 2.3.10 defines the 8-byte path-bracket records:
`EMR_BEGINPATH` (59), `EMR_ENDPATH` (60), `EMR_CLOSEFIGURE` (61),
`EMR_FLATTENPATH` (65), `EMR_WIDENPATH` (66) and `EMR_ABORTPATH` (68). It
requires an open bracket to be closed by EndPath or AbortPath and forbids a
second BeginPath while a bracket is open. The BeginPath API documentation limits
construction to the documented drawing functions; the supported subset here is
MoveToEx, LineTo, polygon/polyline, rectangle/ellipse, rounded rectangle and
the four admitted cubic-curve records.

`EMR_FILLPATH` (62), `EMR_STROKEANDFILLPATH` (63) and `EMR_STROKEPATH` (64)
carry the 16-byte `RectL` bounds described in [MS-EMF] sections 2.3.5.9,
2.3.5.38 and 2.3.5.39. `EMR_SELECTCLIPPATH` (67) is the generic 12-byte clipping
record carrying one RegionMode; section 2.1.29 defines RGN_AND, RGN_OR,
RGN_XOR, RGN_DIFF and RGN_COPY as values 1 through 5.

The admission rule follows those primary definitions rather than inferring
record widths from the GDI+ implementation. WidenPath additionally follows the
documented pen rule: only a supported created pen with logical width greater
than one is eligible. Stock pens, width zero/one and geometric pens outside the
existing object admission cannot enter this branch.

## Admission and ownership

One DC path is tracked through none, open and closed states. Drawing records
outside an open bracket retain their existing direct-output meaning. While a
bracket is open, only the supported geometry records, CloseFigure, AbortPath and
EndPath are admitted; object selection, DC state changes and paint/clip records
cannot interleave with construction. A second BeginPath, CloseFigure/EndPath
without an open bracket, EOF with an open bracket, or paint/modify/clip without
a closed path refuses the complete file.

BeginPath discards a previous closed path. FillPath, StrokePath and
StrokeAndFillPath consume the closed path after validating exact layout and
bounded bounds. SelectClipPath validates the exact record and RegionMode 1..5,
then consumes the path. FlattenPath and WidenPath replace the closed path in
place. AbortPath discards either state. SaveDC/RestoreDC remain disallowed while
any current path exists, so an older saved DC cannot restore a path outside this
single-state model. A closed path may remain at EOF because its bracket is
properly closed and the metafile simply does not paint it.

The existing object lifecycle gains pen width only to check the WidenPath rule.
No raster, file, stream, device-context or external resource owner is added.
The native renderer still receives only the already bounded in-memory EMF and
plays it into the private ARGB scan surface.

## Aggregate work

Geometry uses the existing coordinate, point, curve, record, object, canvas and
area-times-work bounds. Path construction is charged once when the geometry
arrives and its charge is stored as the closed path's size. Painting that path
charges its size again for fill, twice for stroke and three times for
stroke-and-fill; a supported wide pen uses a 64-times charge for stroke work.
SelectClipPath charges four times the path size, FlattenPath charges one path
size, and WidenPath grows the tracked size by 64 times while charging only the
new delta. Repeated operations therefore accumulate against the existing 32768
work ceiling instead of replaying an uncharged path.

These rules bound admitted record work; they are not a CPU deadline or a claim
of complete GDI+ path, pen or region parity. Text, arcs/chords/pies,
polyline-to, embedded images, profiles, comments/EMF+, transforms inside a
bracket and unknown path operations remain refused.

## Prepared evidence

Two portable groups cover exact record layout and state ordering plus weighted
fill/stroke/clip/flatten/widen accounting with aggregate and repeated-operation
boundaries. One Windows group prepares private-memory pixels for a filled path
and RGN_COPY clipping. Existing vectors, raster codecs, PNG publication,
repository/session and KDBX fixtures are unchanged.

Root only prepared source and fixtures. The sole verifier owns compilation,
formatting, tests, native GDI+ pixels and final product acceptance. A real
failure goes to an independent repair agent; no broad TODO is checked from this
development commit.

Primary references: Microsoft Learn `[MS-EMF]` Path Bracket Record Types
(section 2.3.10), EMR_FILLPATH (2.3.5.9), EMR_STROKEANDFILLPATH (2.3.5.38),
EMR_STROKEPATH (2.3.5.39), EMR_SELECTCLIPPATH (2.3.2.5), RegionMode (2.1.29),
and Win32 BeginPath/EndPath/FillPath/StrokePath/FlattenPath/WidenPath/
SelectClipPath/AbortPath documentation.
