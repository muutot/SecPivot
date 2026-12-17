# Bounded EMF SmallTextOut records

Development source, 2026-12-18. This admits a bounded `EMR_SMALLTEXTOUT`
record with an explicit rectangle or the record's no-rectangle form, using
Windows UTF-16 or the compact low-byte character form. The native decoder plays
the original EMF with private-memory GDI+ and does not measure or rasterize
glyphs itself.

## Official record basis

Microsoft [MS-EMF] section 2.3.5.37 defines `EMR_SMALLTEXTOUT` (type 108).
The 36-byte fixed prefix contains the signed reference point at offsets 8 and
12, a 32-bit character count at offset 16, options at offset 20, the graphics
mode at offset 24, and X/Y scales at offsets 28 and 32. When
`ETO_NO_RECT` (`0x0100`) is clear, a 16-byte `Bounds` rectangle follows at
offset 36 and the string starts at offset 52. When that flag is set, the
rectangle is absent and the string starts at offset 36.

The allowed option mask is `ETO_OPAQUE` (`0x0002`), `ETO_CLIPPED` (`0x0004`),
`ETO_NO_RECT` (`0x0100`), and `ETO_SMALL_CHARS` (`0x0200`). A no-rectangle
record cannot also request opaque filling or clipping. Records with a
rectangle require it to be bounded and nonempty. Every other option, including
glyph indices, right-to-left reading, locale digits, vertical advances, and the
reserved reverse-index flag, refuses the complete input.

## Strings, padding, and work

`cChars` must be one through 4096. Without `ETO_SMALL_CHARS`, the string is
UTF-16LE with two bytes per character; unpaired surrogates and Unicode control
characters are refused. With `ETO_SMALL_CHARS`, the string has one byte per
character representing the low byte of a Unicode code unit whose high byte is
zero. Bytes `0x20..=0x7e` and `0xa0..=0xff` are admitted; C0, DEL, and C1
control code points are refused. This matches the specification's Unicode
low-byte representation rather than an ANSI code page.

The record may end with zero through three alignment bytes after the string so
its declared size is DWORD aligned. Bytes after the string are ignored, and the
record must end exactly at that padded offset. Truncation, trailing DWORDs, an
absent required rectangle, or a rectangle present with `ETO_NO_RECT` is
refused. The selected font and existing text color, background, alignment, and
justification state remain authoritative.

Each validated record charges eight primitive-work units plus four per
character, so a 4096-character record costs 16392. Records share the existing
4096-record, 32768-unit aggregate work, 64 Mi-unit joint
canvas-area-times-work, coordinate, object and 8 MiB input bounds. GDI+ owns
font selection, shaping, fallback, clipping, and opaque fill during playback.

## Prepared evidence

A Windows GDI+ probe on 2026-12-18 rendered all four layout families: Unicode
with a rectangle, Unicode without a rectangle, small characters with a
rectangle, and small characters without a rectangle. It also produced an exact
opaque green rectangle for `ETO_OPAQUE | ETO_SMALL_CHARS` while leaving pixels
outside that rectangle transparent. Portable tests cover all admitted option
combinations, the exact padded layouts, surrogate pairs, valid high small
characters, invalid C0/DEL/C1 controls, bounds, scales, references, string
truncation and trailing data, and aggregate and joint work limits. Windows
tests repeat the four rendered layout families and the opaque small-character
case in private memory.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This subset does not admit
variable text gaps, nonempty trailing DWORDs, glyph indices, right-to-left or
numeric options, EMF+ text, or other text escape forms.

Primary references: Microsoft [MS-EMF] sections 2.3.5.37 and 2.1.11,
`ExtTextOutOptions`, the `EMRSMALLTEXTOUT` declaration in `wingdi.h`, and Win32
text-output options documentation.
