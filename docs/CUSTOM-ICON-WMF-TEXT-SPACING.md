# Bounded WMF text spacing state

Development source, 2026-12-19. This adds two classic WMF text-spacing state
records whose effects are observable through admitted text output.

## Official record basis

Microsoft [MS-WMF] section 2.3.5.25 defines META_SETTEXTCHAREXTRA (0x0108) as
an eight-byte record: the six-byte generic header followed by a 16-bit
unsigned CharExtra value. It defines inter-character spacing in logical units
for justified text.

Microsoft [MS-WMF] section 2.3.5.27 defines META_SETTEXTJUSTIFICATION (0x020a)
as a ten-byte record: the six-byte generic header followed by 16-bit unsigned
BreakCount and BreakExtra values. It records the number of spaces and the
additional space to distribute in a justified line.

Both record function values are confirmed by wingdi.h. Their fields occupy the
complete unsigned 16-bit domain, so admission requires the exact documented
byte length without imposing an artificial value ceiling. Truncated records
and records with extra words are refused.

## Admission and work

META_SETTEXTCHAREXTRA and META_SETTEXTJUSTIFICATION are admitted for placeable
WMF and ordinary WMF with an explicit admissible frame. They neither draw nor
change geometry, objects, clipping or mapping, and introduce no charge beyond
the existing minimum state-record work of one unit.

Their state is observable by the admitted text records.
META_SETTEXTCHAREXTRA changes inter-character spacing for META_TEXTOUT and
META_EXTTEXTOUT, including ExtTextOut with explicit Dx advances and an opaque
background. META_SETTEXTJUSTIFICATION distributes BreakExtra across BreakCount
break characters for META_TEXTOUT. When a later ExtTextOut supplies Dx
advances, those advances control glyph positions and the stored
justification state causes no additional output change on Windows; the record
remains valid state retained for later playback.

## Prepared evidence and acceptance

Portable tests check zero, interior and maximum 16-bit values plus truncated
and trailing-word layouts for both records. The Windows state-preservation
test decodes a red rectangle with both values applied and requires the result
to remain byte-identical to the untouched control.

A Windows pixel test compares a META_TEXTOUT baseline with CharExtra 5,
SetTextJustification(3, 12) and both records combined; each output changes
while retaining visible red text. A second group composes the spacing state
with META_EXTTEXTOUT, an explicit Dx advance array, an opaque green background
rectangle and clipping: CharExtra changes the text pixels while the opaque
fill, transparent exterior and red glyphs remain intact. Windows GDI and GDI+
private-memory probes produced identical pixels for these spacing combinations.

The sole verifier owns formatting, compilation, tests, native pixels and final
acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-WMF] sections 2.3.5.25 and 2.3.5.27 and the
Windows SDK wingdi.h WMF record constants.
