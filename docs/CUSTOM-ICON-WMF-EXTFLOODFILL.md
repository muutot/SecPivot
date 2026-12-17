# Bounded WMF flood fills

Development source, 2026-12-18. This extends classic WMF drawing admission
with both documented META_EXTFLOODFILL modes and the legacy META_FLOODFILL
record while retaining the existing mapping, work and private-memory raster
limits.

## Official record basis

Microsoft [MS-WMF] section 2.3.3.4 defines META_EXTFLOODFILL (0x0548) as a
16-byte record: a 4-byte RecordSize, 2-byte RecordFunction, 2-byte Mode, a
32-bit ColorRef, and signed 16-bit Y and X coordinates. The FloodFill
enumeration defines FLOODFILLBORDER (0) and FLOODFILLSURFACE (1). ColorRef
follows the existing 0x00RRGGBB gate.

Microsoft [MS-WMF] section 2.3.3.7 defines META_FLOODFILL (0x0419) as a
14-byte record: the 6-byte record header, a 32-bit ColorRef and signed 16-bit
YStart and XStart coordinates. The specification states that this record uses
FLOODFILLBORDER semantics and the brush selected in the playback device context.

## Admission and work

META_EXTFLOODFILL must be exactly 16 bytes and META_FLOODFILL exactly 14 bytes.
Extended mode must be FLOODFILLBORDER or FLOODFILLSURFACE. Every ColorRef must
fit 0x00RRGGBB, and every signed 16-bit coordinate is accepted because the
complete i16 range lies inside the existing bounded-coordinate contract.
Unknown modes, invalid colors, truncation and trailing words refuse the
complete input.

Both records are admitted in placeable WMF and in ordinary WMF once an explicit
admissible recorded frame is present. They draw directly with the already
selected brush and each charges 128 primitive-work units, matching the EMF
extended flood-fill record and bounded WMF clip edits. Ordinary-WMF frame
tracking includes both drawing functions, so changing the logical mapping
between them before another drawing record refuses the complete file. The
existing record/file/object, mapping, 4 Mi pixel, 64 Mi area-times-work and
private-memory GDI+ limits remain authoritative. GDI+ owns fill traversal,
boundary matching and mapping; admission does not approximate them.

## Prepared evidence and acceptance

Portable tests cover both extended modes, legacy border fill, extreme signed
coordinates, invalid colors and modes, truncation, trailing data, recorded-frame
mapping stability and the exact 32768 aggregate work boundary. A Windows test
decodes extended FLOODFILLBORDER and legacy META_FLOODFILL over a blue rectangle
boundary into red interiors, and FLOODFILLSURFACE over a white rectangle into a
blue interior, checking private-memory dimensions, interior pixels and
transparent exterior pixels. The sole verifier owns formatting, compilation,
tests, native pixels and final acceptance; failures go to an independent repair
agent.

Primary references: Microsoft [MS-WMF] sections 2.1.1.9, 2.2.2.8, 2.3.3.4 and
2.3.3.7, Win32 FloodFill and ExtFloodFill, and the META_FLOODFILL,
META_EXTFLOODFILL and FLOODFILL constants in wingdi.h.
