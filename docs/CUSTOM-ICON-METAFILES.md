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
88/108-byte headers without descriptions, header-embedded palette data,
header pixel-format data or OpenGL.
Placeable WMF requires a valid checksum, explicit positive bounds/inch and a
consistent 18-byte standard header. Ordinary WMF without an explicit admissible
recorded frame is refused; the later recorded-frame path shares this complete
standard-header and record admission.

Supported records are mapping/background/fill/bounded ROP2 state, single-pixel
writes, exclude/intersect rectangular clip-region edits, EMR_SETMETARGN
metaregion state and bounded rectangular ExtSelectClipRgn region edits
including the empty RGN_COPY reset form,
bounded rectangular region fills, frames,
inversions and paint, bounded world-transform replacement, identity reset and
checked left/right composition,
brush-origin and text color/alignment/justification state,
default EMF/WMF layout state,
bounded EMF ICM disable/query state,
bounded EMF logical color-space object lifecycle for empty-profile sRGB and
Windows color spaces,
bounded output-neutral EMF UniversalFontId mapping and linked-font state,
bounded private EMR_COMMENT data,
bounded playback-neutral EMF `EMR_DRAWESCAPE`/`EMR_EXTESCAPE`/`EMR_NAMEDESCAPE`
escapes and bounded `EMR_COLORCORRECTPALETTE` palette correction,
bounded mapper, stretch, miter and color-adjustment state with bitmap
parity guards described in CUSTOM-ICON-EMF-COLOR-ADJUSTMENT.md and
CUSTOM-ICON-EMF-MAPPER-STRETCH-MITER.md, bounded
window/viewport extent scaling,
point/line,
rectangle/ellipse, EMF rounded rectangles/cubic Bézier curves, bounded EMF
rectangle/triangle gradient fills, bounded 4/8/24/32-bit EMR_BITBLT,
EMR_STRETCHBLT and EMR_STRETCHDIBITS direct-color and complete-palette
transfers (the stretch records also admit signed destination mirrors), bounded
1/4/8/16/24/32-bit EMR_SETDIBITSTODEVICE transfers with scan bands and
horizontal source crops,
32-bit BI_RGB/BI_BITFIELDS EMR_ALPHABLEND transfers with binary premultiplied
alpha or opaque source copies, top-left source crops and bounded scaling,
bounded indexed/direct-color EMR_TRANSPARENTBLT transfers with positive
top-left source extents and independent destination-size scaling within the
shared DIB limits, bounded
direct-color and indexed
META_SETDIBTODEV transfers with scan bands and horizontal source crops, and
bounded
EMR_PIXELFORMAT state, bounded extended
flood fill,
polygon/polyline
(including EMF 16-bit points), PolyLineTo, elliptical Arc/ArcTo/Chord/Pie with
bounded arc direction, PolyDraw/PolyDraw16, EMF path brackets
(BeginPath/EndPath/CloseFigure, PolyPolygon/PolyPolyline in both point widths,
AngleArc),
fill/stroke, clip, flatten, widen and abort), simple and bounded extended pen
creation with padded Windows records and 1/4/8/16/24/32-bit DIB pattern pens,
solid/null/hatch brush creation, bounded
1/4/8/16/24/32-bit EMF and 1/4/8/24-bit WMF pattern-brush creation, bounded
META_CREATEPATTERNBRUSH, bounded EMF
and WMF logical-palette creation, selection, entry updates, resize and
realization plus WMF `META_ANIMATEPALETTE` entry animation,
playback-neutral WMF `META_ESCAPE` comments and fixed-size state/query escapes,
selection/deletion, bounded EMF/WMF stock-font selection 10..17, and bounded
nested SaveDC with stack-relative negative RestoreDC depths. Only brush/pen
stock objects 0..8 and
those EMF/WMF font stock objects are admitted. Bounded EMF font creation across
short `LogFont`, fixed `LogFontPanose` and variable-axis `LogFontExDv`
records, selection, bounded ANSI and Unicode text with optional `ETO_PDY`
paired advances and disjoint arbitrary payload placement, `EMR_POLYTEXTOUTA/W`
batches, and `EMR_SMALLTEXTOUT` are admitted as described in
CUSTOM-ICON-EMF-TEXT.md, CUSTOM-ICON-EMF-POLYTEXT.md, and
CUSTOM-ICON-EMF-SMALLTEXT.md, with paired-advance details in
CUSTOM-ICON-EMF-TEXT-PDY.md and payload-placement details in
CUSTOM-ICON-EMF-TEXT-PLACEMENT.md.
Selected or saved objects cannot be deleted. EMF resizing refuses a selected or
saved palette; WMF `META_RESIZEPALETTE` resizes the currently selected custom
palette and restored state observes that shared object. Missing, duplicate and
out-of-range owners refuse the complete file. In EMF, palette activity and
`EMR_CREATEMONOBRUSH` are mutually exclusive because the monochrome form uses
`DIB_PAL_COLORS`; packed and indexed DIB pattern-brush and pattern-pen forms
remain independent.
WMF DIB pattern brushes and indexed EMF pattern brushes embed their own explicit
palette and remain independent of logical palette selection.
META_CREATEPATTERNBRUSH maps its monochrome bits to the current background and
text colors and also permits logical palette selection.
Embedded bitmap records
outside the bounded WMF packed 24-bit and indexed forms, bounded EMF 24-bit
forms, 1/4/8/16/24/32-bit EMR_SETDIBITSTODEVICE forms and bounded EMF
32-bit alpha-blend and color-key forms below, the
bounded WMF and EMF text forms below, unsupported EMF text/font records,
device-bearing or drawing escapes, predefined comment records/EMF+, external
profiles and embedded profile data,
non-finite/out-of-range or composing transforms, unknown records and
unsupported vector operations refuse before native parsing.
EMR_OFFSETCLIPRGN is refused because GDI+ private-memory playback ignores it.
Positive WMF META_RESTOREDC values are refused because GDI+ restores a different
saved state than GDI. EMR_PLGBLT is refused because the previously admitted
identity record leaves the private canvas unchanged under Windows GDI and GDI+
playback.
There is no unrestricted fallback.

EMR_SETDIBITSTODEVICE admits 1/4/8/16/24/32-bit BI_RGB DIBs, with a complete
inline 2/16/256-entry palette for indexed depths, and selects an initial scan
band and horizontal source crop with ySrc and iStartScan zero and cScans equal
to cySrc, as described in CUSTOM-ICON-EMF-SETDIBITSTODEVICE.md.

Placeable and recorded-frame WMF additionally admit META_SETRELABS,
META_SETSTRETCHBLTMODE, META_SETTEXTCHAREXTRA, META_SETTEXTALIGN,
META_SETTEXTJUSTIFICATION,
META_SETTEXTCOLOR, META_SETMAPPERFLAGS, META_EXCLUDECLIPRECT,
META_INTERSECTCLIPRECT, META_OFFSETCLIPRGN, META_SETPIXEL, META_ARC, META_CHORD,
META_PIE, META_PATBLT, bounded META_DIBBITBLT, META_STRETCHDIB with 1:1
signed destination mirrors, META_DIBSTRETCHBLT with 1:1 signed destination
mirrors and full uncropped top-down DIBs, constant no-bitmap META_DIBBITBLT and
META_DIBSTRETCHBLT,
META_POLYPOLYGON, bounded META_DIBCREATEPATTERNBRUSH and
META_CREATEPATTERNBRUSH, bounded no-bitmap META_BITBLT and META_STRETCHBLT,
bounded META_CREATEFONTINDIRECT, META_TEXTOUT and META_EXTTEXTOUT including
its optional Dx advance arrays, bounded WMF
scanline-region creation, fill, frame, inversion,
paint and clip selection, plus META_FLOODFILL and META_EXTFLOODFILL under the bounds in
CUSTOM-ICON-WMF-ARCS-PIXELS-CLIPS.md, CUSTOM-ICON-WMF-POLYPOLYGON.md,
CUSTOM-ICON-WMF-EXTFLOODFILL.md, CUSTOM-ICON-WMF-TEXT-SPACING.md and
CUSTOM-ICON-WMF-SCANLINE-REGIONS.md. WMF text-spacing state is live:
META_SETTEXTCHAREXTRA and META_SETTEXTJUSTIFICATION change admitted text
output rather than being placeholders. These bitmap transfers admit a packed
opaque 24-bit BI_RGB DIB, or in WMF a 4/8-bit indexed BI_RGB DIB with a complete
inline palette; 1-bit indexed DIBs are admitted only for META_SETDIBTODEV.
META_SETDIBTODEV additionally admits 16/32-bit direct-color rows and both
bottom-up and top-down orientation as described in
CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md. Bounded scan bands and horizontal source
crops at every admitted depth follow CUSTOM-ICON-WMF-SETDIBTODEV.md.
Source rectangles remain bounded and placement remains 1:1 SRCCOPY, as
described in CUSTOM-ICON-WMF-DIB.md and CUSTOM-ICON-WMF-INDEXED-DIB.md.
`META_STRETCHDIB` additionally accepts signed destination extents whose
magnitudes equal the source extents for horizontal or vertical mirroring.
META_PATBLT is limited to deterministic
PATCOPY, BLACKNESS and WHITENESS operations as described in
CUSTOM-ICON-WMF-PATBLT.md. Ordinary
WMF without a placeable header still requires the explicit stable recorded
frame.

Placeable WMF alone also admits META_SCALEWINDOWEXT, META_SCALEVIEWPORTEXT,
META_OFFSETWINDOWORG and META_OFFSETVIEWPORTORG under
CUSTOM-ICON-WMF-SCALE-EXTENTS.md and CUSTOM-ICON-WMF-MAPPING-OFFSETS.md.
Their relative mapping arithmetic is left to native playback, and ordinary
WMF continues to refuse them so its device-independent frame remains provable
from absolute records.

Limits are 4096 records, 256 object slots, 64 saved DC states, 32768 aggregate
primitive-work units, bounded coordinates and viewport extents. Cubic points
cost 32 units each and rounded rectangles cost 32; straight primitives retain
their original charges; SetPixelV costs one, each clip-region edit or metaregion
save costs 128,
and elliptical arc records cost 128; META_POLYPOLYGON costs one unit per
vertex; EMF gradient fills cost one unit per vertex plus 16 per rectangle or
triangle; EMR_EXTFLOODFILL and region drawing records cost 128 plus four per
region rectangle; WMF region creation charges 128 plus four per rectangle and
each region use costs 128; META_FLOODFILL and META_EXTFLOODFILL cost 128;
META_PATBLT and the admitted constant no-bitmap META_BITBLT/META_STRETCHBLT
forms cost four units per rectangle, as do the constant no-bitmap
META_DIBBITBLT/META_DIBSTRETCHBLT forms; each admitted embedded-DIB
META_DIBBITBLT, META_STRETCHDIB, META_SETDIBTODEV, EMR_BITBLT, EMR_STRETCHBLT,
EMR_STRETCHDIBITS or
EMR_SETDIBITSTODEVICE, EMR_ALPHABLEND, EMR_TRANSPARENTBLT or
META_DIBSTRETCHBLT costs one unit per DIB pixel; EMR_COMMENT,
EMR_PIXELFORMAT, admitted WMF `META_ESCAPE` and admitted EMF escape records
cost no primitive work;
each
admitted EMF or WMF pattern-brush creation and EMF DIB pattern-pen creation
costs one unit per tile pixel; EMF and WMF palette creation charge per entry,
entry replacement, `EMR_COLORCORRECTPALETTE` correction and WMF
`META_ANIMATEPALETTE` animation per updated entry,
resizing the new entry count and realization the selected palette's entry
count (one for the default palette);
each EMF or
WMF font creation costs eight units
and each EMF logical color-space creation costs eight units; each EMF or WMF
text record costs eight plus four per character byte or
UTF-16 code unit; an EMF `PolyTextOut` record combines all its entries into one
such charge. Path construction,
paint, clip and modification keep the cumulative charge described in
CUSTOM-ICON-EMF-PATHS.md, and PolyLineTo follows the current-position rules in
CUSTOM-ICON-EMF-ARCS.md; PolyDraw charges and type rules are in
CUSTOM-ICON-EMF-POLYDRAW.md, and PolyPoly/AngleArc bounds are in
CUSTOM-ICON-EMF-POLYPOLY-ANGLEARC.md; single-pixel and plain clip bounds are in
CUSTOM-ICON-EMF-PIXEL-CLIP.md, and bounded world-transform matrices are in
CUSTOM-ICON-EMF-WORLD-TRANSFORMS.md; state-record bounds are in
CUSTOM-ICON-EMF-STATE-RECORDS.md, CUSTOM-ICON-EMF-WMF-LAYOUT.md,
CUSTOM-ICON-EMF-ICM-MODE.md and CUSTOM-ICON-EMF-MAPPER-STRETCH-MITER.md.
CUSTOM-ICON-EMF-COLOR-SPACE.md documents logical color-space lifecycle.
Metaregion clipping is in CUSTOM-ICON-EMF-META-REGION.md. Nested saved states
and relative restore depths are in CUSTOM-ICON-NESTED-RESTORE-DC.md.
UniversalFontId mapping state is in CUSTOM-ICON-EMF-UFI-STATE.md.
Raster-operation state is in CUSTOM-ICON-EMF-WMF-ROP2.md.
Extent-scaling bounds are in CUSTOM-ICON-EMF-SCALE-EXTENTS.md. See
CUSTOM-ICON-EMF-CURVES.md; rectangular ExtSelectClipRgn bounds are in
CUSTOM-ICON-EMF-EXTSELECT-CLIP.md. Color-adjustment bounds are in
CUSTOM-ICON-EMF-COLOR-ADJUSTMENT.md. Gradient-fill bounds are in
CUSTOM-ICON-EMF-GRADIENT-FILL.md. Bounded EMF embedded bitmap transfers are
in CUSTOM-ICON-EMF-BITBLT.md, CUSTOM-ICON-EMF-STRETCHBLT.md,
CUSTOM-ICON-EMF-STRETCHDIBITS.md, CUSTOM-ICON-EMF-SETDIBITSTODEVICE.md and
CUSTOM-ICON-EMF-ALPHA-BLEND.md, the bounded color-key slice is in
CUSTOM-ICON-EMF-TRANSPARENT-BLT.md, bounded pixel-format state is in
CUSTOM-ICON-EMF-PIXELFORMAT.md, and private EMF comments are in
CUSTOM-ICON-EMF-COMMENTS.md. The earlier EMR_PLGBLT candidate is recorded as a
refusal in CUSTOM-ICON-EMF-PLGBLT.md. Bounded embedded WMF DIB transfers are
in CUSTOM-ICON-WMF-DIB.md, CUSTOM-ICON-WMF-DIBSTRETCHBLT.md and
CUSTOM-ICON-WMF-SETDIBTODEV.md; indexed forms are in
CUSTOM-ICON-WMF-INDEXED-DIB.md.
Classic EMF monochrome, direct-color 16/24/32-bit and indexed DIB pattern
brushes are in CUSTOM-ICON-EMF-PATTERN-BRUSH.md. Bounded palette records and
their isolation
from the monochrome form are in CUSTOM-ICON-EMF-PALETTE-STATE.md. The WMF
palette lifecycle, including `META_ANIMATEPALETTE` entry animation, is in
CUSTOM-ICON-WMF-PALETTE-STATE.md. `EMR_COLORCORRECTPALETTE` palette correction
is in CUSTOM-ICON-EMF-COLOR-CORRECT-PALETTE.md. The playback-neutral WMF escape
allowlist is in CUSTOM-ICON-WMF-ESCAPE.md, and the playback-neutral EMF escape
allowlist is in CUSTOM-ICON-EMF-ESCAPES.md. The WMF pattern brush record and
its explicit monochrome palette are in
CUSTOM-ICON-WMF-PATTERN-BRUSH.md. The legacy monochrome DDB pattern-brush and
SETRELABS records are in CUSTOM-ICON-WMF-CREATEPATTERNBRUSH.md. The bounded WMF
font creation, selection and horizontal text records are in
CUSTOM-ICON-WMF-TEXT.md, and optional `META_EXTTEXTOUT` Dx arrays are in
CUSTOM-ICON-WMF-TEXT-DX.md; the constant no-bitmap BLT forms are in
CUSTOM-ICON-WMF-CONSTANT-BLT.md. Their EMF counterparts are in
CUSTOM-ICON-EMF-TEXT.md,
batched EMF text is in CUSTOM-ICON-EMF-POLYTEXT.md, and compact EMF text is in
CUSTOM-ICON-EMF-SMALLTEXT.md. Paired `ETO_PDY` advances and ignored
absent-option rectangles are in CUSTOM-ICON-EMF-TEXT-PDY.md. Bounded arbitrary
disjoint EMF text payload placement is in CUSTOM-ICON-EMF-TEXT-PLACEMENT.md.
EMR_BITBLT admits full-height horizontal source crops. EMR_STRETCHBLT admits
bounded 1:1 source rectangles with only vertically centered top-down bands,
while EMR_STRETCHDIBITS admits bounded 1:1 source rectangles with ySrc > 0 or
full height for top-down DIBs. Both stretch records accept signed destination
extents with equal magnitudes for horizontal or vertical mirroring; EMR_BITBLT
retains positive destination extents. All three accept complete 4/8-bit
palettes and 24/32-bit BI_RGB rows; 1/16-bit sources refuse because Windows GDI
and GDI+ pixels differ. EMR_TRANSPARENTBLT admits color-key transfers with
complete 4/8-bit palettes or direct 24/32-bit BI_RGB rows, an optional positive
top-left source subrectangle and independent positive destination-size scaling
across every admitted DIB height; all six bitmap transfers charge the full DIB
pixel count.
Extended-pen bounds, padded Windows records and bounded DIB pattern pens are
in CUSTOM-ICON-EMF-EXTENDED-PEN.md. Flood-fill bounds are in
CUSTOM-ICON-EMF-EXTFLOODFILL.md and CUSTOM-ICON-WMF-EXTFLOODFILL.md. Text
justification bounds are in
CUSTOM-ICON-EMF-TEXT-JUSTIFICATION.md. Region drawing bounds are in
CUSTOM-ICON-EMF-REGION-DRAWING.md and clip offsets are in
CUSTOM-ICON-WMF-CLIP-OFFSET.md. Header
bounds and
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
The admission policy for future complex text, embedded-bitmap and raster
operations is in CUSTOM-ICON-METAFILE-COMPLEX-BOUNDARIES.md; it does not widen
the currently admitted subset.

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

The later EMR_SETDIBITSTODEVICE bounded initial scan-band, horizontal
source-crop, indexed-color and 16/32-bit direct-color extension is prepared in
docs/CUSTOM-ICON-EMF-SETDIBITSTODEVICE.md; combined acceptance is pending.

Later common WMF rounded-rectangle admission and current-frame observation are
prepared separately in docs/CUSTOM-ICON-WMF-ROUNDRECT.md. The existing native
renderer and all prior test bodies stay intact; combined acceptance is pending.
The later legacy `META_CREATEPATTERNBRUSH` and exact empty `META_SETRELABS`
admission is prepared in docs/CUSTOM-ICON-WMF-CREATEPATTERNBRUSH.md without
reconstructing the original metafile; combined acceptance is pending.
The later constant no-bitmap `META_BITBLT`/`META_STRETCHBLT` forms are prepared
in docs/CUSTOM-ICON-WMF-CONSTANT-BLT.md; combined acceptance is pending.
The later constant no-bitmap `META_DIBBITBLT`/`META_DIBSTRETCHBLT` forms are
prepared in docs/CUSTOM-ICON-WMF-CONSTANT-DIB-BLT.md; combined acceptance is
pending.
The later WMF `META_ANIMATEPALETTE` entry-animation state is prepared in
docs/CUSTOM-ICON-WMF-PALETTE-STATE.md; combined acceptance is pending.
The later playback-neutral WMF `META_ESCAPE` allowlist is prepared in
docs/CUSTOM-ICON-WMF-ESCAPE.md; combined acceptance is pending.
The later WMF 4/8-bit indexed DIB transfers and 1-bit `META_SETDIBTODEV` form
are prepared in docs/CUSTOM-ICON-WMF-INDEXED-DIB.md; combined acceptance is
pending.
The later 16/32-bit direct-color and top-down `META_SETDIBTODEV` extension is
prepared in docs/CUSTOM-ICON-WMF-DIRECT-COLOR-DIB.md; combined acceptance is
pending.
The later WMF `META_DIBSTRETCHBLT` mirror and full top-down-source extension is
documented in docs/CUSTOM-ICON-WMF-DIBSTRETCHBLT.md; combined acceptance is
pending.
The later WMF `META_EXTTEXTOUT` optional `Dx` advance-array extension is
prepared in docs/CUSTOM-ICON-WMF-TEXT-DX.md; combined acceptance is pending.
The later WMF `META_SETDIBTODEV` bounded scan-band and horizontal source-crop
extension is prepared in docs/CUSTOM-ICON-WMF-SETDIBTODEV.md; combined
acceptance is pending.
The later WMF `META_STRETCHDIB` signed-destination mirror extension is
documented in docs/CUSTOM-ICON-WMF-DIB.md and
docs/CUSTOM-ICON-WMF-INDEXED-DIB.md; combined acceptance is pending.
The later bounded arbitrary disjoint EMF text payload placement extension is
prepared in docs/CUSTOM-ICON-EMF-TEXT-PLACEMENT.md; combined acceptance is
pending.
