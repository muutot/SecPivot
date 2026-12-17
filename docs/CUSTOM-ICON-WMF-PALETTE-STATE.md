# Bounded WMF logical-palette state

Development source, 2026-12-18; `META_ANIMATEPALETTE` added 2026-12-19. This
adds classic WMF logical-palette records to the bounded admission path. The
existing private-memory GDI+ renderer still plays the original metafile;
admission tracks palette lifecycle, selection and work without reconstructing
palette entries.

## Official record basis

Microsoft [MS-WMF] defines these state and object records:

- `META_CREATEPALETTE` (`0x00F7`) is `10 + 4n` bytes: the six-byte record
  header followed by a Palette Object with `Start` fixed to `0x0300`, a
  16-bit entry count `n` in `1..=1024`, and `n` four-byte `PaletteEntry`
  values. The palette receives the lowest available WMF Object Table index.
- `META_SELECTPALETTE` (`0x0234`) is eight bytes and selects one created
  Palette Object by its 16-bit WMF Object Table index.
- `META_SETPALENTRIES` (`0x0037`) is `10 + 4n` bytes and contains a Palette
  Object whose `Start` is the entry offset, `NumberOfEntries` is `n`, and
  whose remaining bytes are replacement entries. A custom palette must already
  be selected, and `Start + n` must fit its current entry count.
- `META_ANIMATEPALETTE` (`0x0436`) is `10 + 4n` bytes and uses the same
  Palette Object layout as `META_SETPALENTRIES`: `Start`, `NumberOfEntries`
  and `n` four-byte replacement entries. A custom palette must already be
  selected, and `Start + n` must fit its current entry count.
- `META_RESIZEPALETTE` (`0x0139`) is eight bytes: its only parameter is the new
  16-bit entry count in `1..=1024`. It resizes the custom palette currently
  selected in the playback device context; the record has no palette index.
- `META_REALIZEPALETTE` (`0x0035`) is six bytes with no parameters and maps
  the current logical palette to the system palette.

Each four-byte `PaletteEntry` payload is kept opaque and is not interpreted as
a Win32 `PALETTEENTRY` flag structure, in particular its fourth byte is not
validated as a `PE_*` flag mask. This applies to both replacement and animated
entries, so flags such as `PC_RESERVED` never trigger a decoder-side color
update. The decoder does not synthesize colors from these bytes; native
playback receives the original records.

## Admission, lifecycle and work

Palette creation requires the exact record length derived from the declared
entry count and a count in `1..=1024`. WMF object indexes start at zero, so
index zero is a valid palette owner. Creation uses the lowest free slot in the
header-bounded object table, and a deleted palette's slot can be reused.

Created Palette Objects can only be selected through `META_SELECTPALETTE`;
`META_SELECTOBJECT` refuses a created palette because MS-WMF requires the
dedicated palette record when replacing the palette object type. The existing
stock-object path retains stock object 15 as the default palette and clears
the current custom-palette owner.

Entry updates (`META_SETPALENTRIES` and `META_ANIMATEPALETTE`) and resizing
require a selected custom palette. Entry updates must fit the palette's
current count. Resizing updates the shared Palette Object even when a saved
device-context state also references it, so restoring that state observes the
resized count. Selection, save, restore and deletion follow the existing
object lifecycle. A selected or saved palette cannot be deleted. After
selecting the default palette, an unreferenced custom palette may be deleted,
and its object-table slot can be reused.

Creation charges one primitive-work unit per declared entry, entry replacement
and `META_ANIMATEPALETTE` animation each charge one unit per updated entry,
resizing charges the new entry count, and realization charges the selected
palette's entry count (one for the default palette). Selection, save, restore
and deletion add no explicit work. The existing 32768-unit aggregate limit,
64 Mi-unit canvas-area-times-work limit, 256 object slots, 64 saved states and
8 MiB input limit all apply.

The admitted WMF pattern-brush forms embed their own explicit monochrome
palette or packed 24-bit pixels, so they remain independent of the
device-context logical palette. The other admitted WMF drawing records use
explicit colors or device-context text and background colors, so animating a
palette's entries leaves decoded pixels unchanged. This slice does not add
palette-indexed bitmap decoding, compressed DIBs or new bit depths; any later
palette-indexed record must re-audit this independence first.

## Prepared evidence and acceptance

Portable tests cover palette creation at index zero, direct selection, entry
replacement, entry animation, resize, realization, save/restore,
default-palette realization, selected and saved deletion refusal, deletion,
slot reuse, ordinary recorded frame WMF admission and work limits. Rejection
tests cover exact sizes, version and count bounds, start-plus-count overflow,
missing or wrong object types, generic selection of a created palette,
deleted-palette selection, truncation, trailing data and object-table
exhaustion. Animation rejection tests cover a missing selected custom palette
(including after stock default-palette selection), zero counts, truncated and
trailing payloads, a `u16::MAX` start, a range beyond the current extent and a
resized palette whose reduced extent rejects the old range. A positive case
also resizes a palette retained by a saved device-context state before
restore.

A Windows private-memory test decodes the same red rectangle with and without
a complete create/select/update/animate/realize/resize/update/animate/realize
palette lifecycle and requires byte-for-byte identical RGBA output.

The sole verifier owns compilation, formatting, tests, native pixels and final
acceptance. A real failure goes to an independent repair agent. This narrow
slice does not close the broad classic-record compatibility TODO.

Primary references: Microsoft [MS-WMF] records for `META_CREATEPALETTE`,
`META_SELECTPALETTE`, `META_SETPALENTRIES`, `META_ANIMATEPALETTE`,
`META_RESIZEPALETTE`, `META_REALIZEPALETTE` and `Palette Object`; the WMF
Object Table; Win32 `CreatePalette`, `SetPaletteEntries`, `AnimatePalette`,
`ResizePalette`, `SelectPalette`, `RealizePalette` and the existing
private-memory GDI+ playback path.
