# Bounded WMF scanline regions

Development source, 2026-12-18. This extends classic WMF object admission with
scanline Region Objects and their fill, frame, inversion, paint and clipping
records while preserving the existing record, object, work and private-memory
limits.

## Official record basis

Microsoft [MS-WMF] section 2.2.1.5 defines the Region Object: a 2-byte
nextInChain value, ObjectType 0x0006, a 4-byte ObjectCount, signed 16-bit
RegionSize, ScanCount and maxScan values, an 8-byte signed BoundingRectangle,
and aScans. Section 2.2.2.21 defines each Scan Object as an even Count word,
signed Top and Bottom scanline bounds, Count signed 16-bit x coordinates in
left/right pairs, and a trailing Count2 delimiter equal to Count.

The live Windows GDI writer places a Region Object inside META_CREATEREGION
(0x06FF). In recorded files, RegionSize equals the remaining bytes after the
4-byte RecordSize field: the 2-byte RecordFunction plus the Region Object
bytes. The decoder enforces that observed layout, requires ObjectType 6,
matches ScanCount and maxScan to the actual bands, verifies every Count2
delimiter, and rejects trailing or truncated bytes.

Microsoft [MS-WMF] sections 2.3.3.6, 2.3.3.8, 2.3.3.9 and 2.3.3.11 define
META_FILLREGION (0x0228), META_FRAMEREGION (0x0429), META_INVERTREGION
(0x012A) and META_PAINTREGION (0x012B). Sections 2.3.4.6 and 2.3.4.9 define
META_CREATEREGION and META_SELECTCLIPREGION (0x012C); META_SELECTOBJECT is
defined in section 2.3.4.10. Windows GDI records SelectClipRgn through a live
Region Object selected by META_SELECTOBJECT; GDI and GDI+ playback copy that
region into the device clip, so the source object may then be deleted.

## Admission, ownership and work

Each band must be within the bounding rectangle, have Top less than Bottom and
contain sorted non-overlapping left/right pairs with positive width. ScanCount
and the summed pair count are bounded by 1024; maxScan must be the largest band
Count; RegionSize is capped at signed-16-bit range. Empty bands, malformed
Count2 delimiters, overlapping pairs, bounds escapes and unsupported object
types refuse the complete input.

META_CREATEREGION always occupies the lowest free WMF object slot and charges
128 primitive-work units plus four per region rectangle. META_FILLREGION is 10
bytes and takes a live Region and a live or stock Brush (0x8000 mask for stock
0..5). META_FRAMEREGION is 14 bytes and additionally requires signed Height and
Width in 1..=4096. META_INVERTREGION and META_PAINTREGION are 8 bytes and need
a live Region; PaintRegion uses the current playback brush. Each use charges
128 work units.

META_SELECTCLIPREGION is 8 bytes. Region index 0 clears the clip, matching the
observed GDI/GDI+ playback contract; a nonzero index must name a live Region.
META_SELECTOBJECT may also name a live Region, matching Windows-recorded
SelectClipRgn streams. Both operations copy the region into the clip, so later
META_DELETEOBJECT is allowed; any later region-index use after deletion refuses.
Region objects cannot satisfy brush or pen handles. The existing object-slot,
saved-DC, record, coordinate, 4 Mi pixel, 64 Mi area-times-work and
private-memory limits remain authoritative.

In ordinary WMF, FillRegion, FrameRegion, InvertRegion and PaintRegion are
drawing records and therefore participate in recorded-frame stability.

## Prepared evidence and acceptance

Portable tests cover one-band and two-band region layout, extreme signed
coordinates, every header, scan, delimiter and bounds rejection, the exact 1024
rectangle boundary, object-slot allocation, deletion and copied-clip
lifetimes, every record layout, wrong and missing handles, frame-thickness
ranges, recorded-frame mapping stability and the exact 32768 work boundary. A
Windows test decodes two-band fill, framed, inverted, painted and clipped
regions in private memory, checks transparent exteriors and red or inverted
cyan interiors, verifies copy-before-delete clipping, and exercises the
META_SELECTOBJECT Region path used by the Windows GDI writer. The sole verifier
owns formatting, compilation, tests, native pixels and final acceptance;
failures go to an independent repair agent.

Primary references: Microsoft [MS-WMF] sections 2.2.1.5, 2.2.2.21, 2.3.3.6,
2.3.3.8, 2.3.3.9, 2.3.3.11, 2.3.4.6, 2.3.4.7, 2.3.4.9 and 2.3.4.10; Win32
CreateRectRgn, CreatePolygonRgn, FillRgn, FrameRgn, InvertRgn, PaintRgn,
SelectClipRgn and SelectObject; and the matching wingdi.h record constants.
