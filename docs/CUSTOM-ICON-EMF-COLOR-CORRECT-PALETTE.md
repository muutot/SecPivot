# Bounded EMF palette color correction

Development source, 2026-12-20. This adds classic `EMR_COLORCORRECTPALETTE`
(111) admission to the bounded EMF path. The record modifies a logical palette
using the Windows Color System; Windows GDI+ private-memory playback ignores it,
and no admitted drawing record observes palette entries, so it is admitted as a
bounded maintenance record with palette-activity isolation and entry work.

## Official record basis

Microsoft [MS-EMF] defines `EMR_COLORCORRECTPALETTE` with record type
`0x0000006F` (111) and an exact size of `0x00000018` (24) bytes:

- `ihPalette` is the index of a logical palette object in the EMF object table.
- `nFirstEntry` is the index of the first entry to correct.
- `nPalEntries` is the number of palette entries to correct.
- `nReserved` is undefined and unused.

The record belongs to the object-manipulation group in section 2.3.8. The
corrected entries are the `nPalEntries` entries starting at `nFirstEntry` of the
palette object selected by `ihPalette`.

## Admission, lifecycle and work

The record must be exactly 24 bytes. `ihPalette` must identify an existing
logical palette object created by `EMR_CREATEPALETTE`; the palette does not need
to be the currently selected palette, and it must not have been deleted.
`nFirstEntry + nPalEntries` must fit the palette's current entry count, using
checked arithmetic, and `nPalEntries` must not exceed the existing 1,024-entry
palette bound. A zero entry count is accepted when `nFirstEntry` is at most the
current entry count, matching the range check of a no-op correction.
`nReserved` is ignored.

Palette resizing and deletion follow the existing palette lifecycle. Because
correction does not change the palette's entry count or selection, a later
`EMR_RESIZEPALETTE` or deletion remains governed by the existing selected and
saved-state rules, and later corrections validate against the resized count.
The record is refused inside an open EMF path bracket because it is not a
`BeginPath` drawing function.

Correction sets the existing palette-activity flag, so like the other palette
records it refuses any later `EMR_CREATEMONOBRUSH`, including after the palette
is deleted; any palette record after an existing monochrome pattern brush
refuses through the shared palette-record gate, while the packed 24-bit
`EMR_CREATEDIBPATTERNBRUSHPT` form remains allowed.
Each corrected entry charges one primitive-work unit, matching entry replacement;
a zero-entry record charges no additional work while still counting toward the
existing record and file gates and the minimum state-record work of one unit at
finish. The 32,768-unit aggregate limit and 64 Mi-unit canvas-area-times-work
limit still apply. Palette entry bytes remain opaque and are not interpreted.

## Probe evidence and remaining refusals

A Windows GDI+ private-memory probe rendered the reference red rectangle with a
two-entry red/blue palette and `EMR_COLORCORRECTPALETTE` records covering the
whole palette, a partial range, zero entries, a nonzero reserved field, an
unknown palette index and an out-of-range correction. GDI+ ignored every
correction and produced pixels identical to the untouched control with no
error. A companion GDI `PlayEnhMetaFile` probe on the same palette sequences
reported palette errors even for the palette-control sequence because that
harness does not realize logical palettes, so GDI+ private-memory playback is
the playback oracle for this record.

`EMR_MASKBLT` (78) remains refused: a fresh Windows probe of a canonical
24-bit source plus 1-bit mask record showed GDI playback failure and different
GDI+ pixels. `EMR_PLGBLT` (79) stays refused per
CUSTOM-ICON-EMF-PLGBLT.md, and `EMR_SETICMPROFILEA/W` plus
`EMR_COLORMATCHTOTARGETW` stay refused per CUSTOM-ICON-EMF-ICM-MODE.md.

## Prepared evidence and acceptance

Portable tests cover exact layouts, full and partial ranges, the zero-entry and
1,024-entry boundaries, ignored reserved values, selection independence,
per-entry work charges, the aggregate work boundary, missing, deleted and
wrong-type palette objects, out-of-range and overflow ranges, path-bracket
refusal, refusal of a later `EMR_CREATEMONOBRUSH` after a correction (including
after palette deletion), and the packed 24-bit pattern brush remaining
admissible before and after palette records.

A Windows test decodes the reference red rectangle with and without a complete
palette lifecycle containing several corrections, a resize followed by another
correction, and palette/object deletion, using direct palette selection and
general selection; it requires byte-for-byte identical RGBA output.

The sole verifier owns compilation, formatting, tests, native pixels and final
acceptance; real failures go to an independent repair agent. This narrow slice
does not close the broad classic-record compatibility TODO.

Primary references: Microsoft [MS-EMF] `EMR_COLORCORRECTPALETTE` (section
2.3.8), the logical palette object description in section 2.2.17 and the
`EMR_CREATEPALETTE` role in the EMF object table, plus private-memory GDI+
metafile playback.
