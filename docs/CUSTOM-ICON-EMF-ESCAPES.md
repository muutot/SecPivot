# Bounded playback-neutral EMF escapes

Development source, 2026-12-20. This extends classic EMF admission with a
closed allowlist of `EMR_DRAWESCAPE`, `EMR_EXTESCAPE` and `EMR_NAMEDESCAPE`
records whose Windows GDI and GDI+ private-memory playback is output-neutral:
comments, fixed-size printer and line state, and payload-free queries. This
mirrors the WMF `META_ESCAPE` allowlist in CUSTOM-ICON-WMF-ESCAPE.md. Drawing,
device, path and unknown escapes remain refused. Native decoding continues to
play the original metafile.

## Official record basis

Microsoft [MS-EMF] section 2.3.6 defines the escape record family:

- `EMR_DRAWESCAPE` (`0x69`, 105) and `EMR_EXTESCAPE` (`0x6A`, 106) contain the
  generic eight-byte record header, a 32-bit `iEscape` and a 32-bit `cjIn`
  followed by `cjIn` `Data` bytes.
- `EMR_NAMEDESCAPE` (`0x6E`, 110) contains the generic header, `iEscape`, a
  32-bit `cjDriver` that must be even, a 32-bit `cjIn`, a null-terminated
  Unicode `DriverName` of `cjDriver` bytes and `cjIn` `Data` bytes.
- Every escape record has a `Size` that is a multiple of four. An optional
  `AlignmentPadding` of up to three bytes completes the record and must be
  ignored.
- `iEscape` must be a value from the `MetafileEscapes` enumeration ([MS-WMF]
  section 2.1.1.17).

The record descriptions identify the payload as opaque information passed to a
printer driver. Native playback receives the original records; admission does
not interpret the payload bytes.

## Admitted functions

| `iEscape` | Name                | Playback effect in private memory |
| --------- | ------------------- | --------------------------------- |
| 8         | `QUERYESCSUPPORT`   | ignored                           |
| 14        | `GETSCALINGFACTOR`  | ignored                           |
| 15        | `MFCOMMENT`         | ignored                           |
| 17        | `SETCOPYCOUNT`      | ignored                           |
| 21        | `SETLINECAP`        | ignored                           |
| 22        | `SETLINEJOIN`       | ignored                           |
| 23        | `SETMITERLIMIT`     | ignored                           |
| 32        | `SETDIBSCALING`     | ignored                           |
| 33        | `EPSPRINTING`       | ignored                           |
| 38        | `POSTSCRIPT_IGNORE` | ignored                           |
| 39        | `MOUSETRAILS`       | ignored                           |

These are the same escape functions admitted for WMF `META_ESCAPE`. Unlike the
16-bit WMF record, the EMF escape payload length is a 32-bit byte count, so
admission accepts opaque `Data` of any length from 0 through 65,535 bytes for
every allowlisted function. Live GDI+ private-memory playback produced
identical pixels for empty, odd, multi-byte and multi-kilobyte payloads, and
GDI playback matched for the probed empty, odd and multi-byte payloads. No
admitted escape changes pixels, and no payload value selects a decoder-side
behavior.

## Refusals and work

All other escape functions refuse, including unknown values, `DRAWPATTERNRECT`
(25), banding and print-document lifecycle escapes, device and PostScript data
passes, path and CTM escapes and arbitrary printer-driver functions. Private
memory probes also ignored several values outside the allowlist, but they remain
refused to keep the closed subset aligned with the documented WMF allowlist.

For `EMR_DRAWESCAPE` and `EMR_EXTESCAPE`, the record must contain at least the
16-byte header and have an exact size of `round_up_to_four(16 + cjIn)`.
`EMR_NAMEDESCAPE` must contain at least the 20-byte header. Its `cjDriver` must
be even and at least 4 bytes: the driver name is a non-empty UTF-16LE string
ending in a null code unit, and the preceding bytes must decode as Unicode
without control characters or unpaired surrogates, so interior nulls and empty
names refuse. `cjDriver` and `cjIn` are each bounded to 65,535 bytes, and the
record size must equal `round_up_to_four(20 + cjDriver + cjIn)`. Any alignment
padding bytes are ignored and may be nonzero.

Admitted escapes draw nothing and charge no primitive work. They are refused
inside an open EMF path bracket because they are not `BeginPath` drawing
functions. The existing 8 MiB file, 4,096-record, object, coordinate, canvas
and joint area-times-work limits still apply.

## Prepared evidence and acceptance

Windows private-memory probes played the reference red rectangle with
`EMR_DRAWESCAPE`, `EMR_EXTESCAPE` and `EMR_NAMEDESCAPE` records placed before,
between and after the drawing records. GDI+ `DrawImage` and GDI
`PlayEnhMetaFile` playback produced control-identical pixels for
`EMR_DRAWESCAPE` with functions 8, 15, 17, 21, 22, 23, 32, 33, 38 and 39,
`EMR_EXTESCAPE` with functions 8 and 15, and `EMR_NAMEDESCAPE` with functions
8 and 15 for the `WINSPOOL`, `PSCRIPT5.DLL` and `NO_SUCH_DRIVER` drivers.
Payload lengths 0, 1, 2, 3, 4, 5, 31, 255, 1024 and 4096 bytes, a 255-character
driver name and nonzero alignment padding were also exercised in GDI+. The
remaining allowlisted function 14 (`GETSCALINGFACTOR`, payload-free in WMF)
uses the same opaque layout and is exercised by the prepared tests. A GDI
`CreateEnhMetaFile`/`ExtEscape` recording probe could not emit escape records
on a display DC, so playback probes rather than recorded files are the
evidence.

Portable tests cover every admitted function for all three record kinds, empty,
odd and maximum-size payloads, nonzero alignment padding, Unicode driver names,
the exact 65,535/65,536 boundary, unknown functions, short headers, declared
size and declared-length mismatches, invalid driver names, truncated records,
unchanged primitive work and path-bracket refusal. A Windows test decodes the
red rectangle with neutral escapes before, between and after the drawing
records and requires identical dimensions and RGBA pixels.

The sole verifier owns compilation, formatting, tests, native pixels and final
acceptance; real failures go to an independent repair agent. Drawing, device,
path and vendor-specific escapes remain unsupported, so the broad custom-icon
compatibility TODO remains partial.

Primary references: Microsoft [MS-EMF] sections 2.3.6, 2.3.6.1, 2.3.6.2 and
2.3.6.3, [MS-WMF] section 2.1.1.17 (`MetafileEscapes`), `wingdi.h` escape
definitions, and private-memory GDI/GDI+ metafile playback.
