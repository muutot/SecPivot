# Bounded EMF text payload placement

Development source, 2026-12-20. This extends the admitted
`EMR_EXTTEXTOUTA/W` and `EMR_POLYTEXTOUTA/W` records to accept arbitrary
disjoint placement of their string and advance arrays after the fixed header
and `EmrText` table. The native decoder continues to play the original metafile
with private-memory GDI+; application code does not measure, shape or
rasterize glyphs.

## Official record basis

Microsoft [MS-EMF] defines `EmrText.offString` and `EmrText.offDx` as offsets
from the start of the record, not as implicit sequential positions. The
`UndefinedSpace` convention permits unused or padding bytes anywhere between
structures. Windows writers normally emit the canonical order in which strings
follow the `EmrText` table and advance arrays follow all strings, but other
classic writers may reorder payloads, leave larger gaps or append trailing
padding.

## Admission and layout

The fixed prefix remains unchanged: 76 bytes for `EMR_EXTTEXTOUTA` (83) and
`EMR_EXTTEXTOUTW` (84), or the 40-byte prefix plus the `40 * cStrings`
`EmrText` table for `EMR_POLYTEXTOUTA` (96) and `EMR_POLYTEXTOUTW` (97).
Existing `Bounds`, graphics mode, scale, reference-point, count, option,
rectangle, string and advance validation remains authoritative.

Every payload region must lie at or after the fixed header and table, stay
inside the record, be non-empty and be pairwise disjoint from every other
payload region. ANSI strings have one-byte alignment and UTF-16 strings have
two-byte alignment through their existing `offString` checks; every `offDx`
remains four-byte aligned. String regions cover `count` ANSI bytes or UTF-16
code units. Advance regions cover `count` signed 32-bit values without
`ETO_PDY`, or `count` interleaved signed 32-bit `(dx, dy)` pairs with
`ETO_PDY`. Regions may be adjacent or separated by arbitrary `UndefinedSpace`
bytes, and trailing bytes after the last region are ignored.

Strings and advance arrays may appear in any order, including interleaved
entry payloads in a `PolyTextOut` batch. Bytes in gaps and trailing space are
unconstrained. Buffers placed inside the fixed prefix or table, overlapping
each other, misaligned, truncated or extending past the record continue to
refuse the complete metafile. Existing string control/surrogate rules,
advance bounds in `-4096..=4096`, total 4096 code-unit batch limit, 64-entry
batch limit, work charges and aggregate/joint limits are unchanged.

`EMR_SMALLTEXTOUT` (108) has no `offString` or `offDx` fields and is not
affected by this extension.

## Prepared tests

Portable tests admit reordered, gapped and trailing-payload forms for Unicode
and ANSI `EMR_EXTTEXTOUT`, paired `ETO_PDY` advances, and Unicode and ANSI
`EMR_POLYTEXTOUT` batches; they also reject payloads inside the fixed prefix or
table, overlapping string and advance regions, alignment violations and
truncation.

A Windows private-memory test renders reordered, gapped and trailing-payload
`EMR_EXTTEXTOUTW` and `EMR_POLYTEXTOUTW` records and requires their pixels to
equal the canonical-layout baseline with visible glyphs. The sole verifier owns
formatting, compilation, tests and final acceptance; real failures go to an
independent repair agent. No new record type, renderer, IPC, picker or
persistence contract is introduced, and no broad TODO is closed.

Primary references: Microsoft [MS-EMF] `EMR_EXTTEXTOUTA`, `EMR_EXTTEXTOUTW`,
`EMR_POLYTEXTOUTA`, `EMR_POLYTEXTOUTW`, `EmrText`, `ExtTextOutOptions` and
`UndefinedSpace`; companion details are in
[CUSTOM-ICON-EMF-TEXT.md](CUSTOM-ICON-EMF-TEXT.md),
[CUSTOM-ICON-EMF-POLYTEXT.md](CUSTOM-ICON-EMF-POLYTEXT.md) and
[CUSTOM-ICON-EMF-TEXT-PDY.md](CUSTOM-ICON-EMF-TEXT-PDY.md).
