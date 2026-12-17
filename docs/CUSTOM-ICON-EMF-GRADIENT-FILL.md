# Bounded EMF gradient fills

Development source, 2026-12-18. This extends classic EMF drawing admission
with rectangular and triangular gradient fills while preserving the existing
record, work and private-memory raster limits.

## Official record basis

Microsoft [MS-EMF] section 2.3.5.12 defines EMR_GRADIENTFILL (118). After the
generic header, a record carries a 16-byte RectL bounds value, the nVer vertex
count, the nTri mesh count, the GradientFill mode, an array of TriVertex
objects, and the mesh data.

Section 2.2.26 defines each TriVertex as a signed 32-bit x and y coordinate
followed by 16-bit Red, Green, Blue and Alpha channels. Section 2.2.7 defines
each GradientRectangle as two 32-bit vertex indexes. Each rectangle is
followed by four ignored padding bytes, so every rectangle mesh consumes 12
bytes overall. Section 2.2.8 defines each GradientTriangle as three 32-bit
vertex indexes, also 12 bytes.

The GradientFill enumeration assigns zero to GRADIENT_FILL_RECT_H, one to
GRADIENT_FILL_RECT_V and two to GRADIENT_FILL_TRIANGLE. The EMR_GRADIENTFILL
specification requires Alpha to be ignored and ignores the optional rectangle
padding values.

## Admission and work

The record must contain all three supported modes exactly. Rectangle modes
require at least two vertices and triangle mode requires at least three;
zero meshes, more than 32768 vertices or more than 32768 mesh objects are
refused. All four bounds coordinates and every vertex position pass the
existing bounded-coordinate gate. Each mesh index must be smaller than the
vertex count.

The exact byte length is `36 + vertices * 16 + meshes * 12`, including the
ignored rectangle padding. Truncated data, missing padding and trailing bytes
refuse the complete input. Admission charges one work unit per vertex plus 16
per filled rectangle or triangle through the existing aggregate ceiling.
Color channels and ignored alpha/padding values are not approximated in the
parser; GDI+ private-memory playback owns interpolation and dithering.

EMR_GRADIENTFILL is a direct drawing record and is refused inside an open path
bracket. It creates no object and needs no additional native allocation,
mapping state, image source or external resource.

## Prepared evidence and acceptance

Portable tests cover both rectangle modes, triangle mode, ignored padding,
invalid modes and indexes, undersized and empty arrays, bounded coordinates,
truncated and trailing layouts, path-bracket refusal and the exact aggregate
work boundary. A Windows test decodes horizontal and vertical rectangles and
a three-color triangle through private-memory GDI+, checking dimensions and
dominant red, green and blue output near the expected gradient endpoints. The
sole verifier owns formatting, compilation, tests, native pixels and final
acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.15, 2.2.7, 2.2.8, 2.2.26
and 2.3.5.12; Win32 GradientFill and the EMRGRADIENTFILL, GRADIENT_RECT,
GRADIENT_TRIANGLE and TRIVERTEX declarations in wingdi.h.
