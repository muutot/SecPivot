# Bounded EMF private comments

Development source, 2026-12-18. This adds only private `EMR_COMMENT` data. It
does not admit EMF+, EMFSPOOL, public commands, embedded metafiles, escapes or
other vendor-specific playback behavior.

## Official record basis

Microsoft [MS-EMF] section 2.3.3 defines the comment record type as
`0x00000046` (70). Its 12-byte header contains the record type, a 4-byte size
and a `DataSize` that excludes alignment padding. The record size is a multiple
of four, and up to three alignment bytes are ignored.

Section 2.3.3 reserves the first 32-bit data value `0x00000000` for
EMR_COMMENT_EMFSPOOL, `0x2B464D45` for EMR_COMMENT_EMFPLUS and `0x43494447`
for EMR_COMMENT_PUBLIC. A record whose first value is none of those identifiers
is private application data and may be ignored during playback. Short data that
does not contain a complete 32-bit identifier cannot select a predefined
comment type.

## Admission and work

The parser requires an exact four-byte-aligned record size matching
`DataSize`. Each comment may contain at most 65,535 data bytes; the existing
8 MiB file and 4,096-record limits remain authoritative. Both empty and
arbitrary private byte payloads are admitted, and the alignment padding bytes
are ignored as required by the format.

Any comment whose first 32-bit value is one of the three predefined identifiers
is refused, even when the remaining bytes look private. This keeps EMF+,
EMFSPOOL and public GDI comment behavior outside the admitted subset. The
existing path-bracket restriction also refuses `EMR_COMMENT` between
`EMR_BEGINPATH` and `EMR_ENDPATH`.

Comments perform no drawing and charge no primitive work. Entering the parser
still consumes the bounded file, record, size and lifetime gates shared by all
admitted records.

## Prepared evidence and acceptance

Portable tests cover empty, short and arbitrary private data, ignored nonzero
alignment padding, all three predefined identifiers, the exact 65,535/65,536
byte boundary, mismatched `DataSize`, truncated headers and path-bracket
refusal. A Windows test decodes the same red rectangle with and without a
private comment and requires identical dimensions and RGBA pixels.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. Broader predefined comments,
EMF+, embedded metafiles, escapes and vendor-defined commands remain
unsupported, so the broad custom-icon compatibility TODO remains partial.

Primary references: Microsoft [MS-EMF] sections 2.3.3, 2.3.3.1 and the
Comment Record Types identifier table, plus Windows private-memory GDI+
metafile playback.
