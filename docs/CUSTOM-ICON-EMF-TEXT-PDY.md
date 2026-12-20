# Bounded EMF ETO_PDY paired text advances

Development source, 2026-12-19. This extends the admitted
`EMR_EXTTEXTOUTA/W` and `EMR_POLYTEXTOUTA/W` records with the `ETO_PDY`
interleaved `(dx, dy)` character-origin advance form. Native decoding
continues to play the original metafile with private-memory GDI+; application
code does not shape, measure or rasterize glyphs.

## Official record basis

Microsoft [MS-EMF] `EmrText` and `ExtTextOutOptions` define `ETO_PDY`
(`0x2000`). Without `ETO_PDY`, `offDx` addresses one signed 32-bit horizontal
advance per string code unit. With `ETO_PDY`, `OutputDx` instead contains
interleaved signed 32-bit `(dx, dy)` pairs for every code unit.
`EMR_POLYTEXTOUT` entries use the same `EmrText` structure, so a batch can mix
ordinary and `ETO_PDY` entries.

The character origin for code unit zero is the entry reference point. Under
EMF `MM_TEXT`, each following origin is the preceding origin plus `(dx, -dy)`
from the preceding pair. The final pair does not advance another character,
though all of its fields still belong to the record and are validated.
Positive `dy` therefore moves subsequent glyphs upward on the logical page. A
single-character `ETO_PDY` record still carries one complete pair.

`rcl` is ignored by Windows unless `ETO_OPAQUE` (`0x0002`) or `ETO_CLIPPED`
(`0x0004`) is set. When neither flag is set, `(0, 0, -1, -1)`, four negative
ones, an inverted rectangle, a nonempty rectangle and extreme coordinates all
produce the same playback. Windows `ExtTextOutW` recording writes
`(0, 0, -1, -1)` in that case. Admission accordingly ignores the 16 rectangle
bytes when neither flag is present and demands a bounded nonempty rectangle
when either flag is set. Existing `Bounds`, graphics mode, scale, reference
point, option-mask, encoding, string and coordinate rules remain unchanged.

## Admission and layout

`ETO_PDY` can be used alone or combined with `ETO_OPAQUE`, `ETO_CLIPPED` or
both. All other option bits remain refused. Every `dx` and `dy` component must
be a signed 32-bit integer in `-4096..=4096`; incomplete pairs, misaligned
`offDx`, overlaps and payloads inside the fixed prefix or table refuse the
complete metafile. Disjoint payloads may be reordered with arbitrary gaps or
trailing bytes as described in
[CUSTOM-ICON-EMF-TEXT-PLACEMENT.md](CUSTOM-ICON-EMF-TEXT-PLACEMENT.md).

For `EMR_EXTTEXTOUTA/W`, the string is addressed by `offString` after the
76-byte prefix, and the advance array by `offDx` as either `4 * count` bytes
for an ordinary entry or `8 * count` bytes for an `ETO_PDY` entry. For
`EMR_POLYTEXTOUTA/W`, each entry independently addresses its string and
advance array after the complete `EmrText` table; each ordinary entry
contributes one signed 32-bit value per code unit and each `ETO_PDY` entry
contributes two, regardless of whether canonical order or arbitrary disjoint
placement is used.

The primitive-work charge is unchanged: eight units plus four per character.
The paired-array parser is bounded by the existing 4096 code-unit maximum per
record and therefore does not need a separate work multiplier. Aggregate and
joint canvas/work limits, object limits and input-size limits remain
authoritative. `EMR_SMALLTEXTOUT` has no `OutputDx` array and continues to
refuse `ETO_PDY` and `ETO_PDY | ETO_OPAQUE`.

## GDI and GDI+ evidence

Live probes on 2026-12-19 combined 38 handcrafted metafiles with five
`ETO_PDY` records captured from Windows GDI. They covered Unicode and ANSI
`EMR_EXTTEXTOUT`, Unicode and ANSI `EMR_POLYTEXTOUT`, constant and mixed signed
`dy`, upward and downward stacks, zero steps, arbitrary unused final pairs,
single-character records, transparent text, opaque rectangles, clipping, and
varied rectangle shapes. Comparisons used GDI playback, transparent GDI+
private-memory playback and white-background GDI+ playback.

Paired records matched metafiles that located each character explicitly with
separate ordinary records: GDI, transparent GDI+ and white-background GDI+
each reported zero differing pixels for constant steps, vertical stacks,
negative steps, mixed batches, ANSI records, clipping, single characters and
ordinary `PolyTextOut`. Cases with intentionally overlapping glyphs differed
by only three to five antialias pixels in GDI and five to nine in GDI+ while
preserving the same geometry and visible rows. Rectangles at
`(0, 0, -1, -1)`, all-negative, nonempty, inverted and extreme coordinates
reported zero differences in all three renderers.

Probe sources and fixtures are retained in
`B:/Cache/admin-codex/worktrees/search-group-scopes/SecPivot/.workbuddy/emf-etext-pdy-probe-20261219`.

## Prepared tests

Portable tests cover both encodings and all admitted option combinations;
minimum and maximum pair counts; signed endpoint values and out-of-range
components; single-character pairs; ignored and required rectangles;
alignment; truncation, extra data and shifted offsets; maximum-record work;
repeated-record rejection; mixed ordinary and `ETO_PDY` PolyTextOut entries;
and continued `EMR_SMALLTEXTOUT` rejection.

Windows private-memory tests compare Unicode, ANSI, clipped and
`PolyTextOut` `ETO_PDY` playback against explicit-position records and require
visible foreground glyphs. The sole verifier owns formatting, compilation,
tests and final acceptance; real failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] `EMR_EXTTEXTOUTA`,
`EMR_EXTTEXTOUTW`, `EMR_POLYTEXTOUTA`, `EMR_POLYTEXTOUTW`, `EmrText`,
`ExtTextOutOptions` and `RectL Object`; Win32 `ExtTextOutA/W` and
`PolyTextOutA/W`; plus Windows-emitted records and live GDI/GDI+ playback
probes.
