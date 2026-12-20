# Bounded EMF PolyTextOut records

Development source, 2026-12-18. This admits a deterministic subset of
`EMR_POLYTEXTOUTA` and `EMR_POLYTEXTOUTW` as batches of horizontal or
`ETO_PDY`-advanced text entries. The native decoder continues to play the
original EMF with private-memory GDI+; application code does not measure,
shape or rasterize glyphs.

## Official record basis

Microsoft [MS-EMF] section 2.3.5.32 defines `EMR_POLYTEXTOUTA` (type 96) and
section 2.3.5.33 defines `EMR_POLYTEXTOUTW` (type 97). Both records begin with
the generic Type and Size fields, a 16-byte logical `Bounds` rectangle, the
graphics mode and its two scales, and a four-byte string count. The variable
`aEmrText` array starts at record offset 40. Each entry is the 40-byte `EmrText`
object from MS-EMF section 2.2.5: reference point, character count,
`offString`, options, rectangle, and `offDx`.

The product behavior notes record that Windows NT 3.1 emitted the
`PolyTextOut` record types and later Windows versions normally emulate the
operation with `EMR_EXTTEXTOUTW`. A current Windows GDI+ in-memory probe still
plays handcrafted type 96 and type 97 records, so the combination offers useful
compatibility value while retaining the same conservative record rules.

## Admission and canonical layout

The fixed prefix is exactly 40 bytes. `Bounds` must be bounded and nonempty;
the graphics mode must be `GM_COMPATIBLE` with both scales finite and in
`0.01..=64.0`. `cStrings` must be one through 64.

Every `EmrText` entry uses the same constraints as `EMR_EXTTEXTOUTA/W` in
[CUSTOM-ICON-EMF-TEXT.md](CUSTOM-ICON-EMF-TEXT.md): bounded reference point,
one through 4096 code units, options drawn from zero and combinations of
`ETO_OPAQUE`, `ETO_CLIPPED` and `ETO_PDY`, and a bounded nonempty rectangle
whenever `ETO_OPAQUE` or `ETO_CLIPPED` is present. Otherwise the rectangle
bytes are ignored, as in native Windows playback. `offString` must satisfy the
encoding alignment and `offDx` must be 32-bit aligned.

The fixed header and all `EmrText` structures occupy `40 + 40 * cStrings`
bytes. The prepared subset admits arbitrary disjoint payload placement after
that table: each `offString` and `offDx` must start at or after the table end,
satisfy its existing alignment, stay inside the record and identify a nonempty
region; all string and advance regions must be pairwise disjoint. Payloads may
appear in any order, including interleaved entry payloads, with unconstrained
UndefinedSpace gaps and trailing bytes. Buffers placed inside the fixed header
or table, or overlapping each other, are refused. Canonical Windows packing
follows the table with strings in entry order and then advance arrays in entry
order, one signed 32-bit horizontal advance per code unit for ordinary entries
and one interleaved signed 32-bit `(dx, dy)` pair per code unit for `ETO_PDY`
entries. Placement rules and tests are detailed in
[CUSTOM-ICON-EMF-TEXT-PLACEMENT.md](CUSTOM-ICON-EMF-TEXT-PLACEMENT.md).

ANSI strings accept the same high-bit bytes as the single-string subset and
refuse NUL and ASCII control bytes. Unicode strings refuse unpaired surrogates
and control characters while accepting valid surrogate pairs as two UTF-16
code units. Advances must lie in `-4096..=4096`. The total number of code units
across all entries in one record is at most 4096; this bounds both the parsed
text and the validated advance arrays. Paired-advance geometry is detailed in
[CUSTOM-ICON-EMF-TEXT-PDY.md](CUSTOM-ICON-EMF-TEXT-PDY.md).

The selected font and the existing text color, alignment, background and
justification state remain authoritative. GDI+ receives each original record
and entry rectangle in sequence; admission does not approximate text metrics.

## Work and prepared evidence

A `PolyTextOut` record charges eight primitive-work units plus four units per
code unit across all entries. A 64-entry, one-character batch therefore costs
264 units, and a 4096-unit maximum batch costs 16392. Repeated records remain
subject to the aggregate 32768-unit work bound and the joint
canvas-area-times-work limit, along with the existing 4096-record, 256-object,
64-saved-DC and 8 MiB input bounds.

A Windows GDI+ probe on 2026-12-18 decoded canonical records with two entries
for both type 96 and type 97 and produced foreground pixels for both entries.
It also rendered an odd-length ANSI entry followed by another entry and an
opaque second entry with an exact background rectangle while leaving pixels
outside that rectangle transparent. The portable tests cover both encodings,
the exact 144-byte two-entry Unicode layout and 140-byte ANSI layout, odd ANSI
packing, high-bit bytes, surrogate pairs, all admitted option forms, signed
reference and advance extremes, padding, the 64-entry and 4096-unit limits,
paired advances and mixed `ETO_PDY`/ordinary entries, invalid tables and
offsets, and aggregate and joint work limits. The Windows tests repeat the
transparent two-entry case, the mixed transparent/opaque case, and mixed paired
advance batches in private memory.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This subset admits arbitrary
disjoint `UndefinedSpace` payload placement as detailed in
[CUSTOM-ICON-EMF-TEXT-PLACEMENT.md](CUSTOM-ICON-EMF-TEXT-PLACEMENT.md) but
does not admit advance encodings other than `ETO_PDY`, right-to-left reading,
glyph indices, rotated fonts, EMF+ text, `EMR_SMALLTEXTOUT`, or other text
escape forms.

Primary references: Microsoft [MS-EMF] sections 2.2.5, 2.3.5.32 and 2.3.5.33;
the `EMRPOLYTEXTOUTA/W`, `EMRTEXT` and `PolyTextOutA/W` declarations in
`wingdi.h`; and the Win32 `PolyTextOutW` documentation. The shared
`ETO_PDY` semantics and rectangle compatibility are in
[CUSTOM-ICON-EMF-TEXT-PDY.md](CUSTOM-ICON-EMF-TEXT-PDY.md).
