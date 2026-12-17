# Ordinary WMF with an explicit recorded frame

Development source, December 5, 2026; combined acceptance is pending. This unit
is outside the frozen import/icons/layout v2 candidate. The queued LastPass
composition has not yet started and does not cover these new source bytes.

The icon decoder previously recognized only EMF and placeable WMF. A standard
WMF file now reaches the same complete WMF admission and private memory renderer
when its content header has type 1 or 2, header size 9 WORDs and version 0x0100 or
0x0300. Extension alone grants no admission, and raster signatures remain on the
existing raster path. No new command, persisted setting, dependency, picker
filter, component, markup or CSS is introduced.

An ordinary WMF lacks the placeable header's physical rectangle. This unit
requires explicitly recorded `META_SETMAPMODE(8)`, `META_SETWINDOWORG` and positive
`META_SETWINDOWEXT` before its first admitted primitive. Every primitive must use
the same logical rectangle. The frame observer preserves the complete mapping
state through at most 64 nested SaveDC entries and stack-relative negative
RestoreDC depths, so a temporary
non-drawing change followed by restoration does not lose the original frame.
Missing mappings, drawing before the frame, a different drawing frame, viewport
mapping records, non-anisotropic modes, negative/zero extents, signed endpoint
overflow and unbalanced DC states refuse. A framed blank image is admissible;
an image with no recorded frame is not.

One logical frame unit is deliberately rendered as one pixel at nominal 96 DPI.
This is a deterministic icon canvas, not an inference of missing physical units
or a claim of identical GDI+/KeePass default dimensions. Bounds retain signed
origins. Both sides must be at most 4096, and area must be at most 4 Mi pixels.
The existing area-times-primitive-work bound of 64 Mi units also applies.
Remaining ordinary WMF mapping modes, reversed axes, viewport transforms and
files without a reliable frame remain compatibility work.

The frame pass has the same 4096-record and checked record-byte bounds as the
complete parser. Its success always enters the entire original standard-header,
declared length/maximum record, EOF, object lifecycle, pen/brush, point and record
allowlist. Unknown records, text/fonts, escapes, bitmaps and other unsupported
operations still refuse before a Windows API is called. Shared record validation
is extracted intact from the placeable path; existing EMF and placeable WMF
header/raster behavior remains unchanged.

The private Windows renderer passes the complete ordinary standard body to
`SetMetaFileBitsEx` and supplies a synthetic placeable rectangle derived solely
from the admitted recorded frame, with a valid header checksum and Inch=96.
It uses the same GDI+ memory image, caller-owned ARGB/RGBA buffers, actual-size
and joint-work checks, synchronous flush and RAII release. No screen/device HDC,
file/stream decoder, external codec, clipboard, credential or OS input target is
used. Acquisition and candidate publication remain owned by the existing icon
file worker/session. These limits are not elapsed-time, native-codec defect or
whole-process heap guarantees.

Import retains the existing exact 128x128 policy only when an actual side is
larger than 128. Preview preserves aspect, and PNG export retains the decoded
canvas. This change does not reinterpret the original size of already stored
raster icons or replace an existing custom-icon UUID.

Four portable complete groups are prepared for header/version/content identity,
mapping/dimension/refusal gates, stable mapping SaveDC/RestoreDC ownership and
complete header/object/record/point/joint-budget preservation. Two Windows groups
are prepared for exact red pixels/dimensions, full comparison against an explicit
placeable control, small/large import-preview-export geometry, one candidate
publication and complete PNG values after encrypted temporary KDBX reopening.
Other platforms prepare one explicit native refusal group. Every original test
body remains byte-identical; the old stripped-placeable refusal still lacks an
explicit origin and includes viewport mapping, so it remains a valid refusal.

Root develops, reviews source/Git and prepares these fixtures without executing
tests, parsers/compilers, formatters, builds or product UI. The sole verifier will
accept the later complete composition, including ordinary/native/command decoder
regressions and formatting. Actual failures go to a separate repair agent; the
current freeze and successful checks do not move or rerun. All test data is public
synthetic data, and no real client/provider or physical-size interoperability is
claimed. The broad custom-icon compatibility TODO remains partial.

Builtin inverse review reconstructs the entire original 21,865-byte admission
module (SHA256 e3d3c9c41969ad83aa04821c53ffefb156a4b06edf70edb0b79abed05e46a8b3)
and the entire original native renderer after only the scoped extraction/new
frame changes are removed. All 20,615 original metafile fixture bytes
(SHA256 592f4c60bb7dac915bdc265627559f563085ad9f4c50add7a60606262e8e42bc)
remain an exact prefix. These are source preservation checks, not executed
product acceptance.
