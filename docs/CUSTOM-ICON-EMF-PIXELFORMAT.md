# Bounded EMF pixel-format state

Development source, 2026-12-18. This adds the bounded EMR_PIXELFORMAT state
record without admitting OpenGL record bodies, driver escapes or an external
display surface.

## Official record basis

Microsoft [MS-EMF] defines EMR_PIXELFORMAT as record type 0x00000068 (104).
The complete record is 48 bytes: the 8-byte EMF record header and a 40-byte
PIXELFORMATDESCRIPTOR. The descriptor identifies overlay/main-plane layout,
pixel color and accumulation depths, visibility masks and known PFD flags.
It is state only; EMR_GLSRECORD (102), EMR_GLSBOUNDEDRECORD (103),
EMR_DRAWESCAPE (105) and EMR_EXTESCAPE (106) remain unsupported.

## Admission and work

The record must be exactly 48 bytes. The descriptor must declare its own size
40 and version 1. dwFlags may contain only the known
`0xE0009FFF` PFD bit set, excluding obsolete DirectDraw/Direct3D and unknown
bits. iPixelType is PFD_TYPE_RGBA (0) or PFD_TYPE_COLORINDEX (1), while
drawing-surface and swap flags remain within the admitted PFD mask. Color,
depth and stencil depths are bounded to 32 bits; accumulation depth is bounded
to 64 bits and each accumulation channel cannot exceed it. Each color channel
has at most 32 bits, a shift of at most 31 and a bit interval ending within a
32-bit pixel.

iLayerType and bReserved must be zero, as must dwLayerMask, dwVisibleMask and
dwDamageMask. Those restrictions keep the record on the main plane with no
overlay or underlay selection. The record costs no primitive work, retains the
existing minimum state-record work of one unit and is refused inside an open
path bracket because it is not a BeginPath drawing function.

Admission does not interpret the descriptor as a device capability grant and
does not admit later OpenGL or escape records. Windows private-memory playback
must render the same pixels with and without the admitted descriptor before
this state can be treated as pixel-neutral; that native regression is part of
the prepared test set and is owned by the sole verifier.

## Prepared evidence and acceptance

Portable tests cover exact layout, all known flag positions, channel
width/shift boundaries, accumulation bounds, zero/unknown descriptor values,
layer and visibility masks, truncation, trailing bytes and path-bracket
refusal. A Windows test decodes the same red rectangle with and without the
descriptor and requires identical RGBA output locally. The sole verifier owns
compilation, formatting, tests, native pixels and final acceptance; real
failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] EMR_PIXELFORMAT and
PIXELFORMATDESCRIPTOR, Win32 DescribePixelFormat/SetPixelFormat constants, and
the private-memory GDI+ metafile playback path.
