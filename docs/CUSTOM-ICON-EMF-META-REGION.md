# Bounded EMF metaregion clipping

Development source, 2026-12-18. This extends classic EMF clipping admission
with EMR_SETMETARGN while preserving the existing clip-edit, path, work and
private-memory raster limits.

## Official record basis

Microsoft [MS-EMF] section 2.3.2 defines the clipping record family.
EMR_SETMETARGN has record type 0x0000001C (28), is exactly 8 bytes and carries
no parameters. When the current metaregion is null, it becomes the current
clipping region; otherwise it is intersected with the current clipping region.
After the operation, the current clipping region is set to null. Drawing is
limited to the intersection of the metaregion and the current clipping region.

## Admission and work

EMR_SETMETARGN must contain only its 8-byte Type and Size header. Truncated
records and any trailing parameters refuse the complete input. The operation
charges 128 primitive-work units, matching the existing rectangular clip edits
and bounded region clip changes. It is refused inside an open path bracket
because SetMetaRgn is not one of the drawing functions allowed between
BeginPath and EndPath.

The parser validates layout, path placement and cumulative work before native
playback. GDI+ owns metaregion creation, intersection and subsequent clipping;
the decoder does not approximate those operations. The existing record,
coordinate, 4 Mi pixel, 64 Mi area-times-work and private-memory limits remain
authoritative.

## Prepared evidence and acceptance

Portable tests cover the exact 8-byte record, extra and truncated data, refusal
inside a path bracket and the exact 32768 aggregate work boundary. One Windows
test intersects the clip to a bounded rectangle, saves it as the metaregion
with EMR_SETMETARGN, replaces the current clip with a full-canvas
ExtSelectClipRgn(RGN_COPY), and fills the canvas. It checks in private memory
that only pixels inside the saved metaregion become red and that exterior
pixels remain transparent. The sole verifier owns formatting, compilation,
tests, native pixels and final acceptance; failures go to an independent
repair agent.

Primary references: Microsoft [MS-EMF] section 2.3.2 (Clipping Record Types),
the EMR_SETMETARGN declaration in wingdi.h, and Win32 SetMetaRgn.
