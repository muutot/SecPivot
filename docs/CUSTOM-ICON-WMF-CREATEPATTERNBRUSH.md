# Bounded WMF legacy pattern brush and SETRELABS records

Development source, 2026-12-18. This extends the classic WMF admission subset
with `META_CREATEPATTERNBRUSH` and the reserved empty `META_SETRELABS` record.
Native decoding continues to play the original metafile through private-memory
GDI+; application code does not reconstruct or resample either record.

## Windows pattern-brush layout

Microsoft [MS-WMF] defines `META_CREATEPATTERNBRUSH` as record function
`0x01F9` with a partial `Bitmap16`, reserved bytes and a variable pattern.
Live Windows GDI and GDI+ playback probes show that the effective layout differs
from the specification:

| Record offset | Size                  | Field                               |
| ------------- | --------------------- | ----------------------------------- |
| 6             | 2                     | `Bitmap16.Type`                     |
| 8             | 2                     | `Width`                             |
| 10            | 2                     | `Height`                            |
| 12            | 2                     | `WidthBytes`                        |
| 14            | 1                     | `Planes`                            |
| 15            | 1                     | `BitsPixel`                         |
| 16            | 4                     | `Bits`, ignored by Windows playback |
| 20            | 22                    | Ignored reserved bytes              |
| 42            | `WidthBytes * Height` | Pattern bytes                       |

MS-WMF places the pattern at offset 38 after the four-byte `Bits` field and 18
reserved bytes. Windows instead begins reading at offset 42. Admission therefore
requires the exact Windows layout, rejects a specification-layout record ending
at offset `38 + pattern length`, and does not accept trailing or truncated
pattern bytes.

The record requires `Type = 0`, positive bounded `Width` and `Height`,
`Planes = 1` and `BitsPixel = 1`. `WidthBytes` must be positive, even and at
least the 16-bit-aligned minimum row span
`ceil(Width / 16) * 2`. Unlike the MS-WMF pattern-length formula, Windows reads
and requires the complete `WidthBytes * Height` pattern payload, including any
extra bytes per row. The ignored `Bits` and reserved bytes may have arbitrary
values because Windows playback does not inspect them.

Pattern bit `1` uses the current background color and bit `0` uses the current
text color. Selected logical palettes do not alter those colors and remain
available around this brush. This record therefore does not set the palette
isolation used by palette-indexed monochrome pattern forms.

## Ownership and limits

Each valid creation allocates the next free slot in the existing object table as
a brush. Existing selection, saved-state and deletion rules then apply: a
selected or saved brush cannot be deleted, and a full object table refuses
another creation.

Tiles are limited to 4096 pixels per side and 32768 pixels in total. Each
successfully validated creation charges one primitive-work unit per tile pixel.
The aggregate 32768-unit work limit and the 64 Mi-unit canvas-area-times-work
limit therefore also bound a pattern that is unused or only partly visible.

## META_SETRELABS

Microsoft [MS-WMF] defines `META_SETRELABS` as record function `0x0105`, marked
reserved and unsupported, with no payload. Windows GDI and GDI+ accept and ignore
the six-byte record. Admission accepts only that exact empty record in both
placeable WMF and ordinary WMF with an explicit stable recorded frame. It
changes no graphic state and charges no primitive work. Extra bytes and malformed
record sizes refuse the complete file.

## Prepared evidence

Portable tests cover the exact Windows offset, alignment and parity rules,
1-plane/1-bit restrictions, both WMF frame contracts, selection and deletion,
aggregate and joint work limits, and exact empty `SETRELABS` size. Windows tests
prepare private-memory GDI+ baselines for all-zero, all-one and alternating
pattern bits, a wider-than-minimum row stride, a selected logical palette and
unchanged pixels around `SETRELABS`.

Root performs source/Git review and prepares these groups without running
tests, compiler, formatter, build or product UI. The sole verifier owns the next
composed check; any real failure goes to an independent repair agent. The broad
custom-icon compatibility TODO remains partial.

Primary references: Microsoft [MS-WMF] sections 2.3.4.4
`META_CREATEPATTERNBRUSH`, 2.3.5.21 `META_SETRELABS` and 2.2.2.1 `Bitmap16`,
Win32 `SetMetaFileBitsEx`/`PlayMetaFile`, and GDI+ private-memory `Metafile`
playback.
