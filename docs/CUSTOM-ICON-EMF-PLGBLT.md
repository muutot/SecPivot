# EMR_PLGBLT playback refusal

Status, 2026-12-18. EMR_PLGBLT (record type 79, or 0x0000004F) is refused
before native playback. An earlier identity 1:1 implementation for a packed
24-bit source DIB and packed one-bit mask DIB was withdrawn after the unified
Windows verification showed that accepting the record silently produced an
empty icon.

## Observed playback gap

The portable admission fixture used a bottom-up 4x4 source DIB, a one-plane
one-bit mask DIB with explicit two-entry palette and `ColorUsed` /
`ColorImportant` set to two, identity `XformSrc`, `DIB_RGB_COLORS`,
`SRCCOPY`, zero mask origin and an axis-aligned destination rectangle. The
previously admitted `real_emf_plgblt_renders_axis_aligned_pixels_and_masks`
test reached native private-memory decoding but read `[0, 0, 0, 0]` at a
destination pixel whose source color was `[30, 40, 200, 255]`.

A repair-time Win32 control also played the same metafile through
`SetEnhMetaFileBits` and `PlayEnhMetaFile` into a private top-down 32-bit DIB.
Playback reported success while the destination pixel again remained
`[0, 0, 0, 0]` BGRX. A red `EMR_RECTANGLE` control in the same private-memory
harness produced `[0, 0, 255, 0]` BGRX, isolating the missing result to the
PLGBLT playback path.

## Current admission

The EMF parser no longer has an `EMR_PLGBLT` arm, mask-DIB validation, source
and mask work accounting, or a matching primitive-work charge. A record of type
79 therefore falls through to the existing unknown-record refusal before any
Windows handle, HDC or private raster allocation is created. Other admitted
bitmap records, including `EMR_PIXELFORMAT` and `EMR_ALPHABLEND`, and the WMF
DIB transfer records are unchanged.

The portable regression
`emf_plgblt_is_refused_even_for_canonical_identity_pair` retains the
well-formed 24-bit source plus one-bit mask fixture and asserts that complete
EMF inspection returns an error. Re-admitting the record requires new
evidence that both the production GDI+ private-memory path and a valid render
oracle produce the expected pixels.

This refusal closes neither transformed or scaled parallelogram transfers nor
the broader custom-icon compatibility TODO. The earlier MS-EMF structure,
source and mask formats, identity crop and work-accounting analysis remain
useful preparation if a safe playback implementation becomes available.

Primary references: Microsoft [MS-EMF] section 2.3.1.5, [MS-WMF] sections
2.2.2.3 and 2.2.2.9, the Win32 PlgBlt and MaskBlt operations, and the
repair-time Windows GDI/GDI+ private-memory controls recorded above.
