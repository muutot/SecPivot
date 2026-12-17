# Bounded EMF extended flood fills

Development source, 2026-12-18. This extends classic EMF drawing admission
with EMR_EXTFLOODFILL while preserving the existing record, work and
private-memory raster limits.

## Official record basis

Microsoft [MS-EMF] section 2.3.5.6 defines EMR_EXTFLOODFILL (53). The 24-byte
record carries the generic Type and Size fields, a Start PointL, a ColorRef
and a FloodFillMode. Section 2.1.13 defines FLOODFILLBORDER (0) as filling
until the specified boundary color is met and FLOODFILLSURFACE (1) as filling
outward through pixels matching the specified surface color. Microsoft
[MS-WMF] section 2.2.2.8 defines the 0x00RRGGBB ColorRef gate.

## Admission and work

The record must be exactly 24 bytes. Start coordinates pass the existing
bounded-coordinate gate, Color must fit 0x00RRGGBB and FloodFillMode must be
zero or one. Truncated, padded or trailing bytes refuse the complete input.
Admission charges 128 work units for each flood fill, so the existing
aggregate work ceiling and the raster-area-times-work ceiling bound repeated
or full-canvas fills before native playback.

EMR_EXTFLOODFILL is a direct drawing record and is refused inside an open path
bracket. It creates no object and needs no additional native allocation,
mapping state, bitmap source or external resource. GDI+ private-memory
playback owns the actual fill walk, boundary comparison and current-brush
rendering; the parser does not approximate them.

## Prepared evidence and acceptance

Portable tests cover both modes, bounded Start coordinates, invalid modes,
out-of-gamut colors, coordinate overflow, truncated and trailing layouts,
path-bracket refusal and the exact aggregate work boundary. A Windows test
decodes a blue three-pixel border with an interior red FLOODFILLBORDER result
and a white rectangle converted by FLOODFILLSURFACE to blue, checking
dimensions, filled pixels and transparent exterior pixels. The sole verifier
owns formatting, compilation, tests, native pixels and final acceptance;
failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.13 and 2.3.5.6;
Microsoft [MS-WMF] section 2.2.2.8; the EMREXTFLOODFILL, FLOODFILLBORDER and
FLOODFILLSURFACE declarations in wingdi.h.
