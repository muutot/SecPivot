# Bounded EMF text justification state

Development source, 2026-12-18. This admits EMR_SETTEXTJUSTIFICATION as a
bounded state record for the classic EMF vector and text subset.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.27 defines EMR_SETTEXTJUSTIFICATION (120).
The 16-byte record carries the generic Type and Size fields, a signed
nBreakExtra value followed by a signed nBreakCount value. The specification
notes that implementations should instead use EMR_EXTTEXTOUTW for this
function, but the standalone state record remains part of classic EMF.

## Admission and effect

The record must be exactly 16 bytes. nBreakExtra must fit
`-1_000_000..=1_000_000` and nBreakCount must fit `0..=1_000_000`. Truncated,
padded or trailing bytes and out-of-range values refuse the complete input.
The record adds no primitive work and is refused inside an open path bracket
by the existing state-record rule.

The decoder also admits bounded EMF font, `EMR_EXTTEXTOUT`,
`EMR_POLYTEXTOUT`, and `EMR_SMALLTEXTOUT` records. Justification state is passed
to GDI+ in sequence
with those records; admission neither synthesizes justification nor
approximates glyph spacing. The record itself adds no primitive work, while
any following text carries its ordinary per-character charge.

## Prepared evidence and acceptance

Portable tests cover zero, signed and maximum bounded values, out-of-range
extra spacing, negative and oversized break counts, truncated and trailing
layouts and path-bracket refusal. A Windows test applies valid justification
state before a red rectangle and requires byte-identical RGBA output against
the baseline. A second Windows test renders `EMR_SMALLTEXTOUT` with live
justification: positive extra spacing widens the glyph extent, a negative value
tightens it, zero or excessive break counts leave the baseline unchanged, text
without a break character is unaffected, and `SaveDC`/`RestoreDC` restores the
byte-identical RGBA baseline. The sole verifier owns formatting, compilation,
tests, native pixels and final acceptance; failures go to an independent repair
agent.

Primary references: Microsoft [MS-EMF] section 2.3.11.27 and the
EMRSETTEXTJUSTIFICATION declaration in wingdi.h.
