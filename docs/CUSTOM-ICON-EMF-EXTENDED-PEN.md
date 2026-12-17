# Bounded EMF extended pens

Development source, 2026-12-19. This extends classic EMF object admission with
EMR_EXTCREATEPEN, including the padded records emitted by Windows GDI+,
geometric DIB pattern pens, and their bounded work and lifecycle rules.

## Official record basis

Microsoft [MS-EMF] section 2.3.7.9 defines EMR_EXTCREATEPEN (95). After the
generic header it carries the ihPen object index, four optional DIB
offset/length fields and a LogPenEx object. Section 2.2.20 defines LogPenEx as
PenStyle, Width, BrushStyle, ColorRef, BrushHatch and NumStyleEntries followed
by that many 32-bit StyleEntry values. The fixed fields through
NumStyleEntries total 52 bytes; each StyleEntry adds four bytes.

`offBmi` and `offBits` are offsets from the start of the record. When a bitmap
is present, `offBits` points to `BitsSrc` immediately after the DIB header at
`offBmi`; `record.len()` must equal `offBits + cbBits`. The specification
permits an optional ignored `UndefinedSpace` between the LogPenEx style array
and `BmiSrc`, so `offBmi` may be any position at or after the exact end of the
style array.

Windows GDI+ emits a four-byte ignored padding slot after LogPenEx even when
no DIB is present. A zero-entry solid pen is therefore 56 bytes with
`offBmi = offBits = 56` and `cbBmi = cbBits = 0`; a user-style pen has the
same extra slot after its style entries. The decoder accepts both this padded
Windows layout and the canonical unpadded layout whose DIB fields are all zero
and whose record ends immediately after the style entries. Trailing bytes whose
offsets do not end at the record boundary still refuse the complete record.

Section 2.1.25 defines the PenStyle bit fields: line style 0..8 in the low
nibble, end cap 0x000/0x100/0x200, join 0x0000/0x1000/0x2000 and pen type
PS_COSMETIC (0) or PS_GEOMETRIC (0x10000). PS_ALTERNATE (8) applies only to a
cosmetic pen. A cosmetic pen requires width 1 and no end-cap or join flags; a
geometric pen width is bounded to 0..=4096. Section 2.1.17 extends the WMF
HatchStyle values to 0..=11.

## Brush styles and DIB patterns

Microsoft [MS-WMF] section 2.1.1.4 defines BrushStyle. BS_SOLID (0),
BS_NULL (1), BS_HATCHED (2), BS_DIBPATTERN (5) and BS_DIBPATTERNPT (6) are
admitted with the following rules:

- BS_SOLID is accepted for any admitted pen style.
- BS_NULL is accepted only for geometric pens with the PS_NULL (5) line style.
- BS_HATCHED is accepted only for geometric pens and requires BrushHatch in
  0..=11.
- BS_DIBPATTERN and BS_DIBPATTERNPT are accepted only for geometric pens. The
  Windows GDI+ private-memory playback verified below requires this geometric
  form. ColorRef must be the complete zero DIB_RGB_COLORS value; BrushHatch is
  ignored as specified. BS_PATTERN (3) remains refused.

The optional bitmap buffer uses the same bounded DIB rules as
EMR_CREATEDIBPATTERNBRUSHPT. BmiSrc is a 40-byte BITMAPINFOHEADER with one
plane, BI_RGB compression, zero ClrImportant, a positive width and nonzero
height. Indexed 1/4/8-bit forms require exactly the complete 2/16/256-entry
inline palette, while ClrUsed may be zero or that exact count. Direct-color
16/24/32-bit forms require zero ClrUsed and no palette. Every palette entry
must fit 0x00RRGGBB. Rows use the standard four-byte-aligned DIB stride;
cbBits must equal the complete padded pixel byte count and biSizeImage must
be zero or that same count. `cbBmi` must equal 40 plus the complete palette
bytes. Compressed, bitfield and other bit depths refuse the input.

## Admission, work and ownership

Reserved PenStyle bits, unsupported line styles, end caps, joins or pen types,
geometric PS_ALTERNATE and invalid widths refuse the complete input. PS_USERSTYLE
(7) requires one to 16 positive StyleEntry values, matching Win32
ExtCreatePen's style-count limit, each no greater than the bounded-coordinate
limit. Every other line style requires NumStyleEntries to be zero.

Without a DIB, cbBmi and cbBits must be zero. Either all four DIB fields are
zero and the record ends exactly after the style entries, or both offsets
equal the record length and point at or after the style entries. This second
form admits the Windows-emitted padded record and any alignment bytes explicitly
accounted for by those offsets; trailing bytes whose offsets do not end at the
record boundary refuse the complete input.

With a DIB, offBmi must be at or after the exact end of the style entries,
cbBmi must be at least 40, offBits must equal offBmi + cbBmi, and the record
must end exactly at offBits + cbBits. The gap before offBmi is ignored; any
missing, overlapping or trailing bytes refuse the complete input.

ihPen must be a nonzero in-range slot with no existing object. Created pens
join the existing EMF object table, so selection, SaveDC/RestoreDC ownership
and the rule that selected or saved objects cannot be deleted all apply.
Creation is refused inside an open path bracket by the existing path
allowlist. Each DIB pattern pen charges one primitive-work unit per tile
pixel, so the existing 32768-unit aggregate work limit and 64 Mi-unit
canvas-area-times-work limit apply even when the pen is never selected.
GDI+ private-memory playback owns mapping, caps, joins, tiling and dashing;
the parser does not reconstruct or resample the pattern.

## Playback evidence

Windows GDI and GDI+ probes compared 1/4/8/16/24/32-bit BI_RGB pattern pens in
both BS_DIBPATTERN and BS_DIBPATTERNPT forms. Bottom-up and top-down rows,
zero and four-byte UndefinedSpace gaps, geometric styles with square caps and
bevel joins, and PS_USERSTYLE pens produced identical tile colors and phase
across the interior stroke bands. Only the same one-pixel stroke-edge and
alpha differences already present for solid GDI/GDI+ geometric strokes
remained. Direct Windows ExtCreatePen recording on this host instead left
uninitialized bytes in its undefined slot and wrote a malformed DIB header
for the no-entry form; neither GDI nor GDI+ reliably replayed those records,
so malformed Windows-emitted DIB records remain refused.

## Prepared evidence and acceptance

Portable tests cover Windows padded solid and user-style pens, both DIB
pattern brush styles, 1/4/8/16/24/32-bit rows, bottom-up and top-down
orientation, indexed and direct-color palettes, zero and four-byte ignored
gaps, user styles, tile-pixel work, aggregate and joint work limits, object
ownership, deletion, path brackets, malformed DIB headers, bad offsets,
unsupported brush styles, non-RGB ColorRef values, trailing bytes and
truncation. A Windows test decodes a four-color pattern pen with a geometric
stroke and checks its exact interior tile cells, transparent center and
surroundings for both row orientations and both gap layouts. The sole
verifier owns compilation, formatting, tests, native pixels and final
acceptance; real failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.17, 2.1.25, 2.2.20,
2.2.3.2 and 2.3.7.9; Microsoft [MS-WMF] sections 2.1.1.4, 2.1.1.6 and
2.2.2.8; the EMREXTCREATEPEN, EXTLOGPEN32, BitmapInfoHeader and
`PS_*`/`BS_*` declarations in wingdi.h.
