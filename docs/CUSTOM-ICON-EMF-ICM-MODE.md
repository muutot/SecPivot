# Bounded EMF Image Color Management state

Development source, 2026-12-19. This admits all four bounded EMR_SETICMMODE
values while keeping profile selection, color matching and color-transform
records outside the supported subset.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.14 defines EMR_SETICMMODE (98) as a 12-byte
record containing the 8-byte EMR header and a 32-bit ICMMode value. The ICMMode
enumeration defines ICM_OFF (1), ICM_ON (2), ICM_QUERY (3) and
ICM_DONE_OUTSIDEDC (4). Win32 SetICMMode gives the same values. ICM_OFF disables
color management, ICM_QUERY only asks for its current state, and
ICM_DONE_OUTSIDEDC disables color management because it is managed outside the
device context. ICM_ON enables color matching for later graphics operations.

## Admission and work

The record must be exactly 12 bytes. Admission accepts ICM_OFF (1),
ICM_ON (2), ICM_QUERY (3) and ICM_DONE_OUTSIDEDC (4); zero and unknown values
are refused. The record is refused inside an open path bracket because it is
not a BeginPath drawing function.

EMR_SETICMPROFILEA/W and EMR_COLORMATCHTOTARGETW remain refused: minimal
Windows probes produced GDI playback failures while GDI+ either ignored the
record or changed output. With those profile-changing records excluded,
EMR_SETICMMODE is neutral for the admitted subset. A Windows probe confirmed
byte-identical GDI and GDI+ private-memory output with and without ICM_ON for
solid vector shapes, 24-bit DIB transfers, AlphaBlend, TransparentBlt and text.
The accepted records neither draw nor allocate native resources, and retain
the existing minimum state-record work of one unit and all record, coordinate,
object, canvas and joint area-times-work limits.

## Prepared evidence and acceptance

Portable tests cover all four accepted modes, zero, unknown values, truncation,
trailing data and path-bracket refusal. A Windows test applies each accepted
mode before a vector rectangle, an AlphaBlend DIB and SmallTextOut text, and
requires every RGBA buffer to match the untouched control. The sole verifier
owns formatting, compilation, tests, native pixels and final acceptance;
failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.18 and 2.3.11.14, Win32
SetICMMode, and the ICM mode constants in wingdi.h.
