# Bounded playback-neutral WMF escapes

Development source, 2026-12-19. This extends classic WMF admission with a
closed allowlist of `META_ESCAPE` records whose Windows GDI and GDI+ private
memory playback is output-neutral: comments, fixed-size printer and line state,
and payload-free queries. Drawing, device, path and unknown escapes remain
refused. Native decoding continues to play the original metafile.

## Record layout

Microsoft [MS-WMF] defines `META_ESCAPE` (`0x0626`) as a 10-byte header followed
by `ByteCount` payload bytes:

- `EscapeFunction` (2 bytes) selects the escape.
- `ByteCount` (2 bytes) is the payload length in bytes.
- `EscapeData` (variable) is the payload.

Admission requires an exact record length of `10 + ByteCount` bytes; truncation,
trailing data and an odd payload (which cannot equal a whole-number-of-WORDs
record size) refuse. A live Windows GDI `Escape` recording session emitted every
admitted shape below into a metafile with the exact payload bytes written to
this record.

## Admitted functions

| `EscapeFunction` | Name                | Payload                      | Private-memory playback |
| ---------------- | ------------------- | ---------------------------- | ----------------------- |
| 8                | `QUERYESCSUPPORT`   | 2 bytes                      | ignored                 |
| 14               | `GETSCALINGFACTOR`  | empty                        | ignored                 |
| 15               | `MFCOMMENT`         | opaque even bytes, 0..=65534 | ignored                 |
| 17               | `SETCOPYCOUNT`      | 2 bytes                      | ignored                 |
| 21               | `SETLINECAP`        | 2 bytes                      | ignored                 |
| 22               | `SETLINEJOIN`       | 2 bytes                      | ignored                 |
| 23               | `SETMITERLIMIT`     | 2 bytes                      | ignored                 |
| 32               | `SETDIBSCALING`     | 2 bytes                      | ignored                 |
| 33               | `EPSPRINTING`       | 2 bytes                      | ignored                 |
| 38               | `POSTSCRIPT_IGNORE` | 2 bytes                      | ignored                 |
| 39               | `MOUSETRAILS`       | 2 bytes                      | ignored                 |

`MFCOMMENT` payload bytes are kept opaque and may be empty, ASCII,
NUL-terminated or arbitrary; the 16-bit `ByteCount` already bounds them. The
two-byte payloads are kept opaque as well: live GDI and GDI+ private-memory
playback produced byte-identical pixels for writer-emitted values and for
`0x0000` or `0xFFFF`, including thick polylines with miter joins. No admitted
escape changes pixels, and no payload value selects a decoder-side behavior.

## Refusals and work

All other escape functions refuse, including `DRAWPATTERNRECT` (25), banding and
print-document lifecycle escapes, device and PostScript data passes, path and
CTM escapes and unknown values. In a live probe `DRAWPATTERNRECT` produced no
pixels in private-memory GDI or GDI+ playback, so accepting it would silently
drop a device-dependent drawing operation rather than reproduce it.

Admitted escapes draw nothing and charge no primitive work. The existing record,
input-size, object, area and 4,096-record limits still apply. The records are
admitted in placeable WMF and in ordinary WMF with an explicit recorded frame;
they neither establish nor move that frame.

## Prepared evidence and acceptance

Portable tests cover every admitted function, empty and NUL-containing comments,
the exact 65,534-byte maximum comment, both WMF frame contracts, unchanged
primitive work and rejection of unknown or drawing functions, wrong payload
sizes, declared-count mismatches, truncation and trailing data. A Windows test
decodes the reference red rectangle and a thick miter-joined polyline with and
without the escapes and requires byte-for-byte identical RGBA output.

Root prepares this unit without running tests, compiler, formatter, build or
product UI. The sole verifier owns the next composed check; any real failure
goes to an independent repair agent. The broad custom-icon compatibility TODO
remains partial.

Primary references: Microsoft [MS-WMF] `META_ESCAPE`, the Win32
`Escape`/`ExtEscape` escape-function table and `wingdi.h` definitions,
`DRAWPATRECT`, and private-memory GDI/GDI+ metafile playback.
