# Bounded EMF logical color-space records

Development source, 2026-12-19. This admits the replay-neutral object
lifecycle for classic EMF logical color spaces while keeping profile loading
and color-management activation outside the supported subset.

## Official record basis

Microsoft [MS-EMF] defines `EMR_CREATECOLORSPACE` (99),
`EMR_SETCOLORSPACE` (100), `EMR_DELETECOLORSPACE` (101) and
`EMR_CREATECOLORSPACEW` (122). The ANSI creation record carries an object
handle and a 328-byte `LogColorSpace` object, for an exact length of 340
bytes. The Unicode creation record carries an object handle, a 588-byte
`LogColorSpaceW` object, `dwFlags` and `cbData`, for a minimum length of 608
bytes. Selection and deletion are 12-byte records carrying one object handle.
MS-WMF defines the shared logical color-space layout: the `PSOC` signature
`0x50534f43`, version `0x00000400`, embedded object size, color-space type,
gamut-mapping intent, endpoints, gamma values and profile filename.

The admitted color-space types are `LCS_sRGB` (`0x73524742`) and
`LCS_WINDOWS_COLOR_SPACE` (`0x57696e20`). Admitted intents are the four
defined values: business `1`, graphics `2`, images `4` and absolute
colorimetric `8`.

## Admission, lifecycle and work

Creation must match the exact ANSI or Unicode record length, have a nonzero
in-range object handle and no existing object in that slot, and carry the
`PSOC` signature, required version, exact 328/588-byte metadata size, admitted
color-space type and admitted intent. Endpoints and gamma fields are ignored
by Windows for the two admitted types. Every filename byte must be zero, and
the Unicode extension requires both `dwFlags` and `cbData` to be zero.
Calibrated RGB, attached or flagged profile data, nonempty filenames, unknown
types or intents, duplicate handles and malformed lengths refuse the complete
input.

`EMR_SETCOLORSPACE` selects an existing logical color-space object.
`EMR_DELETECOLORSPACE` deletes only a dedicated color-space object and refuses
an object selected in the current or a saved device-context state. General
`EMR_SELECTOBJECT` and `EMR_DELETEOBJECT` continue to refuse color-space
objects; save/restore retains the selected color-space owner with the rest of
the graphics state. Missing, out-of-range or wrong-kind handles refuse the
input. All four records are refused inside an open path bracket.

Creation charges eight primitive-work units, matching the fixed font-object
charge; selection, deletion, save and restore add no explicit work. The
output-neutral records add no drawing. Existing record, object, canvas and
joint area-times-work limits remain authoritative.

## Prepared evidence and acceptance

Portable tests cover ANSI and Unicode creation, both admitted types, all four
intents, selection, deletion, restore then deletion, duplicate and missing
objects, wrong-kind selection/deletion, truncated/trailing layouts, invalid
metadata, profile-bearing Unicode shapes and open-path refusal. A Windows
test applies admitted creation, selection, unused deletion and save/restore
states before a red rectangle and requires byte-identical RGBA output against
the untouched control.

A Windows GDI/GDI+ probe confirmed identical rendered pixels for the admitted
ANSI and Unicode forms and the Windows color-space type. It also found that a
missing profile filename can make GDI reject the metafile while GDI+ silently
accepts it; the empty-filename boundary above deliberately excludes that
divergent case. The sole verifier owns formatting, compilation, tests, native
pixels and final acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.3.7.2, 2.3.7.3 and 2.3.8.7
for creation and selection, its `EMR_DELETECOLORSPACE` and ColorSpace
enumeration definitions; Microsoft [MS-WMF] sections 2.2.2.11, 2.2.2.12,
2.1.1.11 and 2.1.1.14; and the `EMRCREATECOLORSPACE`,
`EMRCREATECOLORSPACEW`, `EMRSETCOLORSPACE` and `LOGCOLORSPACE` declarations
in wingdi.h.
