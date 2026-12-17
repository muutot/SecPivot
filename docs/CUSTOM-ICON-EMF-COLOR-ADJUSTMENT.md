# Bounded EMF color-adjustment state

Development source, 2026-12-19. This extends classic EMF state admission with
the color-adjustment record used by the admitted bitmap-transfer subset.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.13 defines EMR_SETCOLORADJUSTMENT (23) as a
32-byte record whose ColorAdjustment object occupies the 24 bytes after the
record header. Section 2.2.2 defines its fields: Size (0x18), Values (NULL or a
combination of the section 2.1.5 flags CA_NEGATIVE 0x0001 and CA_LOG_FILTER
0x0002), IlluminantIndex (section 2.1.19 values 0 through 8),
RedGamma/GreenGamma/BlueGamma in 2,500 to 65,000, ReferenceBlack in 0 to
4,000, ReferenceWhite in 6,000 to 10,000, and Contrast, Brightness,
Colorfulness and RedGreenTint in -100 to 100.

The specification scopes these values to the source bitmap of EMR_STRETCHBLT
and EMR_STRETCHDIBITS when STRETCH_HALFTONE is selected. Windows GDI and GDI+
do not agree on every other interaction; the admission rules below encode the
observed boundary rather than accepting output divergence.

## Admission and work

The record requires its exact 32-byte layout and every documented field range
above. Unknown Value bits, an out-of-range illuminant or gamma, reversed
reference black/white bounds and out-of-range signed adjustments refuse the
complete file. The record changes no primitive work and is refused inside an
open path bracket because BeginPath's drawing-function list excludes this
state change.

The parser classifies the adjustment as neutral only when Values is 0,
IlluminantIndex is 0, all three gamma fields are 10,000, ReferenceBlack is 0,
ReferenceWhite is 10,000 and all four signed adjustments are 0. State is saved
and restored by SaveDC and RestoreDC together with the stretch mode.

- EMR_STRETCHBLT and EMR_STRETCHDIBITS admit a non-neutral adjustment only when
  the current stretch mode is HALFTONE (4), where GDI and GDI+ both apply it.
  Modes 1 through 3 refuse because GDI ignores the adjustment while GDI+ still
  applies it.
- EMR_BITBLT refuses every non-neutral adjustment, including in HALFTONE mode:
  GDI ignores the state for BitBlt while GDI+ applies it.
- EMR_SETDIBITSTODEVICE, EMR_ALPHABLEND and EMR_TRANSPARENTBLT remain admitted
  under every stretch mode because both playback paths ignore the adjustment.
- A neutral adjustment remains admitted under every stretch mode.

The complete input remains subject to the existing record, canvas and joint
area-times-work limits. GDI+ private-memory playback remains the sole raster
owner; the parser neither approximates nor rewrites the adjustment.

## Prepared evidence and acceptance

Portable tests cover a neutral record, an extreme boundary record, every
documented validation range, every neutral/non-neutral classification field,
the full bitmap-state matrix across stretch modes, reset to neutral, and
SaveDC/RestoreDC restoration. Windows tests render a red rectangle baseline
and the same rectangle after the extreme valid adjustment, requiring equal
dimensions, a visible red center pixel and byte-identical RGBA output.

Windows GDI and GDI+ private-memory probes compared neutral and non-neutral
adjustments across modes 1 through 4 for EMR_BITBLT, EMR_STRETCHBLT,
EMR_STRETCHDIBITS, EMR_SETDIBITSTODEVICE, EMR_ALPHABLEND and
EMR_TRANSPARENTBLT, plus SaveDC/RestoreDC state recovery. The comparisons
established the coupling above and showed that GDI/GDI+ agree at HALFTONE for
StretchBlt/StretchDIBits and for the three unaffected bitmap records.

The sole verifier owns formatting, compilation, tests, native pixels and final
acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.5, 2.1.19, 2.2.2,
2.3.11 and 2.3.11.13; Win32 COLORADJUSTMENT and SetColorAdjustment; GDI+
metafile playback.
