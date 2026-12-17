# Bounded EMF logical-palette state

Development source, 2026-12-18. This adds classic EMF logical-palette records
to the bounded admission path. The existing private-memory GDI+ renderer still
plays the original metafile; admission tracks palette lifecycle, selection and
work without reconstructing palette entries.

## Official record basis

Microsoft [MS-EMF] defines these five records:

- `EMR_SELECTPALETTE` (48) is 12 bytes and selects either an object-table
  palette index or `DEFAULT_PALETTE` (`0x8000000F`).
- `EMR_CREATEPALETTE` (49) is `16 + 4n` bytes: the record header, `ihPal`, the
  `LOGPALETTE` version and entry count, and `n` four-byte
  `LogPaletteEntry` values. The version must be `0x0300` and `n` must be in
  `1..=1024`.
- `EMR_SETPALETTEENTRIES` (50) is `20 + 4n` bytes with `ihPal`, `iStart`,
  `cEntries` and the replacement entries. The update must stay within the
  palette's current entry count.
- `EMR_RESIZEPALETTE` (51) is 16 bytes and requires a new count in
  `1..=1024`.
- `EMR_REALIZEPALETTE` (52) is 8 bytes and has no parameters. It realizes the
  palette currently selected in the metafile device context.

Each four-byte `LogPaletteEntry` payload is kept opaque and is not interpreted
as a Win32 `PALETTEENTRY` flag structure, in particular its fourth byte is not
validated as a `PE_*` flag mask. The decoder does not synthesize colors from
these bytes; native playback receives the original records.

## Admission, lifecycle and work

Palette creation requires a nonzero in-range object slot, no duplicate owner,
the exact record length derived from the entry count, and version `0x0300`.
Entry updates and resizing require an existing palette object. Resizing cannot
change a palette that is selected in the current graphics state or retained by
a saved DC state; this is deliberately more conservative than the minimum
Win32 restriction and keeps restore semantics unambiguous. Selection, save,
restore and deletion follow the existing object lifecycle. A selected or saved
palette cannot be deleted, and after restoring a state that selected it the
palette remains unavailable for deletion or resizing until another palette is
selected. The optional EMF header and `EMR_EOF` palette arrays remain required
to be empty; this slice admits the palette record lifecycle only.

`EMR_SELECTPALETTE` accepts either an existing palette object or stock
`DEFAULT_PALETTE`. The general `EMR_SELECTOBJECT` path also recognizes a palette
object and stock object 15 as the default palette. Restoring `DEFAULT_PALETTE`
clears the current custom-palette owner while preserving palette history.
Palette records 48 through 52 are rejected inside an open EMF path bracket.

Creation charges one primitive-work unit per declared entry, entry replacement
charges per updated entry, resizing charges the new entry count, and
realization charges the currently selected palette's entry count (one for the
default palette). Selection, save, restore and deletion add no explicit work.
The existing 32768-unit aggregate limit, 64 Mi-unit canvas-area-times-work
limit, 256 object slots, 64 saved states and 8 MiB input limit all apply.

The admitted `EMR_CREATEMONOBRUSH` form uses `DIB_PAL_COLORS`, so a selected
palette could change its monochrome mapping. Palette activity and
`EMR_CREATEMONOBRUSH` are therefore mutually exclusive in either order,
including after the palette object has been deleted. The packed 24-bit
`EMR_CREATEDIBPATTERNBRUSHPT` form has no palette table and remains allowed
alongside palette state. Other admitted bitmap records use packed BI_RGB data
with no palette index table, so this slice does not add palette-indexed bitmap
decoding, compressed DIBs or new bit depths.

## Prepared evidence and acceptance

Portable tests cover creation, direct and general selection, default-palette
selection, entry replacement, resize, realization, save/restore and deletion,
including selected or saved palette deletion and resize refusal. Rejection
tests cover exact sizes, version and count bounds, start-plus-count overflow,
duplicate and missing objects, wrong object types, truncation, trailing data
and open path brackets. Additional tests require both record orderings between
palette activity and `EMR_CREATEMONOBRUSH` to refuse while the packed 24-bit
pattern brush remains admissible, and verify aggregate and joint work limits.

A Windows private-memory test decodes the same red rectangle with and without
a complete palette lifecycle, both while the custom palette is selected and
after restoration to the default palette, using direct palette selection and
general selection. It requires byte-for-byte identical RGBA output.

The sole verifier owns compilation, formatting, tests, native pixels and final
acceptance. A real failure goes to an independent repair agent. This narrow
slice does not close the broad classic-record compatibility TODO.

Primary references: Microsoft [MS-EMF] sections for `EMR_SELECTPALETTE`,
`EMR_CREATEPALETTE`, `EMR_SETPALETTEENTRIES`, `EMR_RESIZEPALETTE`,
`EMR_REALIZEPALETTE` and `LogPaletteEntry`, plus the installed Windows SDK
`wingdi.h`, Win32 `CreatePalette`, `SetPaletteEntries`, `ResizePalette`,
`SelectPalette`, `RealizePalette` and the existing private-memory GDI+
playback path.
