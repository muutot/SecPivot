# Bounded WMF clip offset

Development source, 2026-12-18. This extends classic WMF clip admission with
META_OFFSETCLIPRGN while preserving the existing mapping, work and
private-memory raster limits.

## Official record basis

Microsoft [MS-WMF] section 2.3.5.5 defines META_OFFSETCLIPRGN (0x0220) as an
10-byte record: a 4-byte RecordSize, a 2-byte RecordFunction, a signed 16-bit
YOffset and a signed 16-bit XOffset. The record moves the playback device
context clipping region by those logical-unit offsets.

## Admission and work

META_OFFSETCLIPRGN must be exactly 10 bytes. Both offset words cover the full
signed 16-bit range already inside the decoder's bounded-coordinate contract;
truncated words and trailing data refuse the complete input. The operation
charges 128 primitive-work units, matching the bounded WMF clip edits.

Both placeable WMF and ordinary WMF with an explicit stable recorded frame
admit the record. The parser validates the complete record stream and
cumulative work before native playback; GDI+ owns logical-unit mapping and
moving the active clip. The existing record, object, 4 Mi pixel, 64 Mi
area-times-work and private-memory limits remain authoritative.

## Prepared evidence and acceptance

Portable tests cover the exact layout, truncated and trailing records, extreme
signed offsets, both WMF frame contracts and the exact 32768 aggregate work
boundary. One Windows test first intersects the clip to [8, 8, 40, 32), offsets
it by 8 logical units in both axes, then fills the full canvas in private
memory. It checks that the moved [16, 16, 48, 40) clip is red while pixels in
the old clip and outside the moved clip remain transparent. The sole verifier
owns formatting, compilation, tests, native pixels and final acceptance;
failures go to an independent repair agent.

Primary references: Microsoft [MS-WMF] sections 2.3.5.5 and 2.3.5, Win32
OffsetClipRgn, and the META_OFFSETCLIPRGN declaration in wingdi.h.
