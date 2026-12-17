# Bounded EMF brush-origin and text-state records

Development source, 2026-12-18. This extends classic EMF state admission for
supported vector and horizontal text records.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.12 defines EMR_SETBRUSHORGEX (13) as a
16-byte record containing a PointL origin in logical units. It changes the
alignment of the current brush pattern, including the hatch brushes already
admitted by this decoder.

Section 2.3.11.25 defines EMR_SETTEXTALIGN (22) as a 12-byte record containing
a TextAlignmentMode flag mask. Section 2.3.11.26 defines EMR_SETTEXTCOLOR (24)
as a 12-byte record containing a ColorRef. These records update state for the
bounded `EMR_EXTTEXTOUTA/W`, `EMR_POLYTEXTOUTA/W`, and `EMR_SMALLTEXTOUT` text
subset as well as for
supported vector operations.

## Admission and work

SetBrushOrgEx requires exactly 16 bytes and both coordinates within the existing
bounded coordinate range. Brush-origin state costs no primitive work, matching
the other mapping and state records. It is refused inside an open path bracket
because BeginPath's drawing-function list does not include SetBrushOrgEx.

SetTextAlign requires exactly 12 bytes and admits only the documented
TextAlignmentMode bits: update-position, left/right/center, top/bottom/baseline
and right-to-left reading. It rejects unknown or mutually inconsistent bit
combinations. SetTextColor requires exactly 12 bytes and the same three-byte
ColorRef range as existing color records. Neither text state record changes
work accounting or is allowed inside an open path bracket.

The complete input remains subject to the existing record, coordinate, object,
canvas and joint area-times-work limits. Hatch alignment itself is replayed by
GDI+ and is not approximated in admission.

## Prepared evidence and acceptance

Portable tests cover exact layout, coordinate bounds and path-bracket refusal.
A Windows test renders the same admitted hatch brush with the default and
`(4,4)` origins, requires visible red hatch pixels and requires the two decoded
pixel buffers to differ. A second Windows test confirms valid text alignment
and color state leave a red solid-brush rectangle byte-for-byte unchanged. The
sole verifier owns formatting, compilation, tests, native pixels and final
acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.3.11, 2.3.11.12, 2.3.11.25
and 2.3.11.26; [MS-WMF] section 2.1.2.3; and the Win32 BeginPath
drawing-function list.
