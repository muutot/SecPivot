# Bounded EMF and WMF layout state

Development source, 2026-12-18. This admits the default left-to-right layout
record in both classic metafile families while leaving right-to-left mirroring
outside the supported subset.

## Official record basis

Microsoft [MS-EMF] defines EMR_SETLAYOUT (115) as a 12-byte record containing
the 8-byte EMR header and a 32-bit LayoutMode value. Microsoft [MS-WMF] defines
META_SETLAYOUT (0x0149) as a 10-byte record containing the 6-byte WMF header, a
16-bit layout value and a 16-bit reserved field that the specification requires
playback to ignore. The wingdi.h declarations identify both record functions.
The EMF and WMF layout enumerations include LAYOUT_LTR (0), LAYOUT_RTL (1) and
LAYOUT_BITMAPORIENTATIONPRESERVED (8).

## Admission and work

The EMF record must be exactly 12 bytes and the WMF record exactly 10 bytes.
Admission requires LAYOUT_LTR (0), which is the default device-context layout.
LAYOUT_RTL (1), the bitmap-orientation-preserved flag (8), combinations,
unknown values, truncation and trailing bytes refuse the complete input. The
WMF reserved 16-bit field may contain any value and is ignored as required by
the specification. The EMF record is refused inside an open path bracket
because it is not a BeginPath drawing function.

Both records update state without drawing, allocating native resources or
changing the mapping frame. Since only the default layout is admitted, accepted
vector output remains byte-for-byte unchanged and no geometry is approximated
in the parser. The existing minimum state-record work of one unit and all
record, coordinate, object, canvas and joint area-times-work limits remain in
force.

## Prepared evidence and acceptance

Portable tests cover the exact EMF and WMF layouts, LAYOUT_LTR, right-to-left
and bitmap-orientation-preserved values, combinations, truncation, trailing
data and EMF path bracket refusal. A Windows test decodes a red EMF rectangle
and a red WMF rectangle with and without the corresponding layout record and
requires the pixel buffers to match the untouched controls. The sole verifier
owns formatting, compilation, tests, native pixels and final acceptance;
failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] section 2.3.11.17 EMR_SETLAYOUT,
[MS-WMF] sections 2.1.1.13 and 2.3.5.16, Win32 SetLayout, and the layout and
record constants in wingdi.h.
