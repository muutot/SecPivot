# Bounded WMF PolyPolygon records

Development source, 2026-12-18. This extends the classic WMF subset with
META_POLYPOLYGON while retaining the existing record, work and native playback
boundaries.

## Official record basis

Microsoft [MS-WMF] section 2.3.3.16 defines META_POLYPOLYGON (0x0538) as a
variable-size drawing record. Its six-byte generic header is followed by the
PolyPolygon Object from section 2.2.2.17: a 16-bit polygon count, an array of
16-bit point counts with one entry per polygon, and then all polygon vertices
as PointS objects. The exact record length is
`8 + polygon_count * 2 + total_points * 4` bytes. Each PointS coordinate is a
signed 16-bit value.

The Win32 PolyPolygon documentation requires at least two points in each
polygon and permits the polygons to overlap. META_POLYPOLYGON automatically
closes every polygon, outlines it with the current pen, and fills it with the
current brush and polygon fill mode. It neither reads nor updates the current
position.

## Admission and work

META_POLYPOLYGON requires a nonzero polygon count and at least two points in
every polygon. The polygon count is capped at 16384 by the existing 32768-point
budget, which also caps the sum of all per-polygon counts. Every count and the
total sum use checked arithmetic. The complete byte length must match the
layout above, with no truncated count, missing vertex, or trailing word.

Each admitted vertex charges one work unit through the existing geometry
accountant. That charge shares the aggregate 32768-unit ceiling with every
other primitive in the icon. PointS coordinates already fit the signed
16-bit range, so no wider coordinate conversion occurs before native playback.
No new object, mapping, path, allocation or renderer is introduced.

Placeable WMF and ordinary WMF with an explicit stable recorded frame both
admit the record. For ordinary WMF, META_POLYPOLYGON is a drawing record for
frame observation: it establishes the frame when it is the first drawing
record, and a later drawing record must still observe the same origin and
extent. Text, fonts, embedded images, paths and unsupported records remain
refused.

## Prepared evidence and acceptance

Portable tests cover valid grouped polygons, the documented two-point minimum,
zero and undersized groups, count/length mismatches, truncation, trailing
words, the 32768-point boundary, aggregate work exhaustion, and ordinary-WMF
frame observation. A Windows test decodes two disjoint polygons through the
real private-memory renderer and checks both filled interiors and the
transparent gap. The sole verifier owns formatting, compilation, tests, native
pixels and final acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-WMF] sections 2.3.3.16 and 2.2.2.17 and the
Win32 PolyPolygon documentation.
