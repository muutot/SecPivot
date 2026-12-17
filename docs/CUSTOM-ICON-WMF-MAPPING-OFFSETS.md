# Bounded placeable-WMF origin offsets

Development source, 2026-12-18. This extends placeable WMF mapping-state
admission with the two relative origin-offset records.

## Official record basis

Microsoft [MS-WMF] section 2.3.5.7 defines META_OFFSETWINDOWORG (0x020f) and
section 2.3.5.6 defines META_OFFSETVIEWPORTORG (0x0211) as ten-byte records.
After the six-byte generic header, each record carries signed 16-bit YOffset
and XOffset values in that order. Both records update the corresponding origin
by adding the recorded offset.

The record constants and field order match wingdi.h and the Win32
OffsetWindowOrgEx and OffsetViewportOrgEx functions. Zero is a valid no-op
offset; every nonzero signed 16-bit value is bounded by the record format.

## Admission and work

Both records require their exact ten-byte layout. They are admitted only when
a placeable WMF header already fixes the physical frame. They cost no
primitive work and leave object ownership, clipping, drawing bounds and canvas
allocation unchanged. GDI+ private-memory playback owns the accumulated
mapping arithmetic.

Ordinary WMF without a placeable header continues to refuse both relative
origin records. Its frame must remain provable from the explicitly recorded
absolute window mapping before native playback, without assuming how a
device-dependent accumulated offset would map to the private bitmap.

## Prepared evidence and acceptance

Portable tests cover zero, positive and 16-bit endpoint offsets, exact ten-byte
layouts for both records, and refusal in an ordinary-WMF recorded frame. A
Windows test decodes the same red rectangle with no offset and after each
offset record in a placeable MM_ANISOTROPIC metafile, requiring identical
bitmap dimensions, visible red output and byte-wise different results from
the baseline. The sole verifier owns formatting, compilation, tests, native
pixels and final acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-WMF] sections 2.3.5.6 and 2.3.5.7, Win32
OffsetWindowOrgEx and OffsetViewportOrgEx, and wingdi.h.
