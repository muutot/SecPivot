# Bounded WMF PATBLT

Development source, 2026-12-18. This adds the classic WMF pattern-transfer
rectangle while preserving the existing record, object, coordinate, canvas and
private-memory limits.

## Official record basis

Microsoft [MS-WMF] defines META_PATBLT (0x061D) as an 18-byte record: the
4-byte RecordFunction and RecordSize header, a 32-bit RasterOperation, signed
16-bit Height and Width values, and signed 16-bit YLeft and XLeft coordinates.
The live Windows GDI writer emits Height, Width, YLeft and XLeft in that order.

The record paints the specified rectangle with the currently selected brush.
The decoder admits PATCOPY (0x00F00021), BLACKNESS (0x00000042) and WHITENESS
(0x00FF0062). PATCOPY copies the selected solid, null or bounded hatch brush
pattern into the destination rectangle. BLACKNESS writes opaque black
regardless of the brush and WHITENESS writes opaque white regardless of the
brush. Windows GDI+ playback produces those exact opaque values on both
transparent and painted private-memory canvases.

Pattern inversion, destination inversion, combination and other raster
operations are refused. Isolated Windows GDI+ decoding showed that inversion
operations on an initially transparent ARGB canvas produce dithered
non-primary colors, while the three admitted operations have stable exact
results. Restricting the operation keeps every admitted combination
deterministic.

## Admission and work

META_PATBLT must be exactly 18 bytes and its RasterOperation must be PATCOPY,
BLACKNESS or WHITENESS. Height and Width must each be in 1..=4096. XLeft and
YLeft accept the complete signed 16-bit coordinate range. The rectangle may
extend beyond the canvas or a current clip because GDI+ playback performs the
normal clipping; the existing coordinate, canvas-size and joint
area-times-work limits still apply. A missing explicit brush selection uses
the same native default brush as other admitted WMF drawing records, while
stock and created brush handles continue through the existing object-lifetime
checks for PATCOPY.

Each rectangle charges four primitive-work units, matching the existing
straight filled-rectangle accounting. Ordinary WMF treats PATBLT as visible
drawing: the explicit recorded frame must be established before the first
PATBLT and must remain stable across every PATBLT in the file.

## Prepared evidence and acceptance

Portable tests cover the exact record length, all three admitted raster
operations and rejected inversions/combinations, signed coordinate extremes,
positive and bounded dimensions, truncated and trailing data, ordinary-WMF
frame stability, aggregate work and the record limit. A Windows test decodes
red-brush PATCOPY, BLACKNESS and WHITENESS rectangles in private memory and
checks their exact opaque interior colors and transparent exteriors. The sole
verifier owns formatting, compilation, tests, native pixels and final
acceptance; real failures go to an independent repair agent.

Primary references: Microsoft [MS-WMF] META_PATBLT (section 2.3.3.12),
TernaryRasterOperation (section 2.1.1.31), PatBlt and the wingdi.h PATCOPY,
BLACKNESS and WHITENESS raster-operation values.
