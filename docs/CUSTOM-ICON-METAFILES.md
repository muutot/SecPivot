# Bounded Windows custom-icon metafiles (development, unverified)

Windows imports admit a classic EMF/placeable WMF vector subset by content.
Later ordinary WMF with an explicit stable recorded logical frame is developed
in CUSTOM-ICON-ORDINARY-WMF.md; that later composition remains unverified.
The existing import, preview and original-size PNG export functions route these
inputs through private GDI+ raster storage, then retain their existing PNG
normalization and geometry policies. The seven raster codecs remain unchanged.
No filename extension, remote URL, file/stream decoder or external codec is used
by this decoder. Existing native file reads and the single icon worker/session
publication remain the owners of acquisition and vault mutation.

The picker queries `custom_icon_metafile_supported() -> bool`; only an exact
native `true` adds emf/wmf to its image filter. Failure or an invalid response
keeps the raster picker available. Android retains its SAF picker, and other
native platforms explicitly refuse metafile decoding. This reports the compiled
Windows branch, not an executed interoperability or system-picker guarantee.

## Admission and resource ownership

Before any Windows drawing call, the parser validates the entire input (8 MiB),
header, declared file/record sizes, EOF and object lifecycle. EMF accepts only
88/108-byte headers without descriptions, palettes, pixel-format data or OpenGL.
Placeable WMF requires a valid checksum, explicit positive bounds/inch and a
consistent 18-byte standard header. Ordinary WMF without an explicit admissible
recorded frame is refused; the later recorded-frame path shares this complete
standard-header and record admission.

Supported records are mapping/background/fill/COPYPEN state, point/line,
rectangle/ellipse, EMF rounded rectangles/cubic Bézier curves, polygon/polyline
(including EMF 16-bit points), simple
pen/solid/null/hatch brush creation, selection/deletion, and bounded SaveDC with
relative RestoreDC(-1). Only brush/pen stock objects 0..8 are admitted. Selected
or saved objects cannot be deleted; missing, duplicate and out-of-range owners
refuse the complete file. Embedded bitmaps, text/fonts, escapes, comments/EMF+,
external profiles, arbitrary transforms, unknown records and unsupported vector
operations refuse before native parsing. There is no unrestricted fallback.

Limits are 4096 records, 256 object slots, 64 saved DC states, 32768 aggregate
primitive-work units, bounded coordinates and viewport extents. Cubic points
cost 32 units each and rounded rectangles cost 32; straight primitives retain
their original charges. See CUSTOM-ICON-EMF-CURVES.md. Header bounds and
nominal physical dimensions are checked; actual GDI+ dimensions are checked again
before raster allocation (4096 per side, at most 4 Mi pixels).
Each nominal/actual canvas also passes a conservative area-times-primitive-work
budget of 64 Mi units, preventing the maximum canvas and point bounds from
being multiplied without a joint limit. This accounting is not elapsed time.
The caller owns
the aligned ARGB scan buffer and a bounded RGBA conversion buffer. Startup,
native metafile, GDI+ image/bitmap and graphics use RAII; graphics and bitmap are
disposed before accessing or releasing their scan storage. Synchronous flush
precedes conversion. No screen/device HDC or OS input target is acquired.

These are input, owned-buffer and record-work bounds. They are not a deadline,
whole-process heap cap, protection against all native codec defects or complete
GDI+/KeePass pixel/color/codec parity. Icons can have unsupported classic records;
the broad compatibility TODO remains partial.

## Prepared evidence and next composition

`custom_icon_metafile_tests.rs` prepares six portable admission groups plus two
Windows groups for actual in-memory red-pixel decoding, geometry, PNG output and
encrypted temporary KDBX reopen. Other platforms prepare one refusal group.
Three added complete IO picker groups cover strict native capability, failed
capability fallback and Android SAF; all original picker groups remain intact.
Existing complete raster and transaction fixtures are unchanged.

Root performs source/Git review and prepares fixtures only, with no tests,
compiler, formatter, build or product UI. The sole verifier receives this unit
with the later 1PIF composition after complete entry-exchange acceptance. Any
real failure goes to an independent repair agent. No broad TODO is checked from
this source commit, and no real vault/provider/shared clipboard/input is used.

Primary format/API references: Microsoft [MS-EMF] and [MS-WMF] specifications,
GDI+ Metafile constructors, PixelFormat32bppARGB and GdiplusStartupInput; API
signatures are matched to the locked windows-sys 0.59 source. The new GdiPlus
feature uses the existing dependency and lock, without a new crate version.

Later common WMF rounded-rectangle admission and current-frame observation are
prepared separately in docs/CUSTOM-ICON-WMF-ROUNDRECT.md. The existing native
renderer and all prior test bodies stay intact; combined acceptance is pending.
