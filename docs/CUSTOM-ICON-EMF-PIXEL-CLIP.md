# Bounded EMF pixel and rectangular clip records

Development source, 2026-12-18. This extends the bounded classic EMF decoder
after the prepared path, arc, PolyDraw, PolyPoly and AngleArc records.

## Official record basis

Microsoft [MS-EMF] section 2.3.5.36 defines EMR_SETPIXELV (15) as a 20-byte
record containing a PointL pixel coordinate and a ColorRef value. It writes one
pixel in logical coordinates without using a selected pen or brush.

Sections 2.3.2.1 and 2.3.2.3 define EMR_EXCLUDECLIPRECT (29) and
EMR_INTERSECTCLIPRECT (30) as 24-byte records containing a RectL clip rectangle.
These records subtract from or intersect the playback device clipping region;
their half-open lower/right-edge behavior is owned by GDI+ during controlled
playback.

Section 2.3.2.4 defines EMR_OFFSETCLIPRGN (26) as a 16-byte record containing a
PointL offset. Windows GDI+ private-memory playback through
GdipCreateMetafileFromEmf and GdipDrawImageRectI ignores this record: observed
pixels for both positive and negative offsets are identical to unclipped
output. The decoder therefore refuses record 26 instead of rendering the file
without the requested clip offset.

## Admission and work

SetPixelV requires exactly 20 bytes, both coordinates within the existing
bounded coordinate range, and the high byte of its ColorRef to be zero. It
charges one primitive-work unit. It is refused inside an open path bracket
because SetPixelV is not one of the drawing functions allowed between BeginPath
and EndPath.

ExcludeClipRect and IntersectClipRect require exactly 24 bytes and a bounded
RectL. Each accepted clip-region edit charges 128 aggregate work units, bounding
the number of complex clipping operations before a 32768-work limit is reached.
Clip records remain refused inside an open path bracket. EMR_OFFSETCLIPRGN (26)
is unsupported: the decoder does not admit this record, so a file containing it
fails admission rather than being drawn with a missing clip.

These rules add no allocation path, native handle or geometry approximation.
The existing record/file/coordinate/canvas limits, 4 Mi pixel cap, 64 Mi
area-times-work budget and private-memory GDI+ playback remain authoritative.
Text, fonts, embedded images, comments/EMF+, arbitrary transforms, complex
region records and unknown drawing records remain refused.

## Prepared evidence and acceptance

Portable groups cover exact lengths, coordinate/color bounds, offset refusal,
path-bracket refusal and the 32768 aggregate clip-work boundary. One Windows
group prepares private-memory pixels for SetPixelV plus exclusion and
intersection clip edits over a solid rectangle, including half-open boundary
pixels, and asserts that an EMF containing OffsetClipRgn is refused. The sole
verifier owns formatting, compilation, all tests, native pixel playback and
final acceptance; real failures go to an independent repair agent. No broad
compatibility TODO is checked by this source batch.

Primary references: Microsoft [MS-EMF] sections 2.3.5.36, 2.3.2.1, 2.3.2.3 and
2.3.2.4, plus the Win32 BeginPath list of path-bracket drawing functions.
