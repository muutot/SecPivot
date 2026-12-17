# Bounded rectangular EMR_EXTSELECTCLIPRGN regions

Development source, 2026-12-18. This extends the existing rectangular clip
edits (ExcludeClipRect and IntersectClipRect) with region-data clipping while
keeping non-rectangular region encodings outside the admitted subset.

## Official record basis

Microsoft [MS-EMF] section 2.3.2.2 defines EMR_EXTSELECTCLIPRGN (75) with the
fields Type, Size, RgnDataSize, RegionMode and RgnData. Section 2.1.29 defines
the RegionMode values: RGN_AND (1), RGN_OR (2), RGN_XOR (3), RGN_DIFF (4) and
RGN_COPY (5). Section 2.2.24 defines RegionData as a 32-byte RegionDataHeader
followed by RectL rectangles. Section 2.2.25 fixes the header fields: Size is
0x20, Type is 0x1 for rectangle data, CountRects and RgnSize describe the
rectangle buffer, and Bounds is the bounding RectL.

## Admission and work

The record must be exactly `16 + RgnDataSize` bytes with a RegionMode in
`1..=5`. Empty RgnData is admitted only for RGN_COPY (5), where MS-EMF
section 2.3.2.2 permits the data to be omitted and playback resets the clipping
region to the default region. Empty RgnData remains refused for RGN_AND,
RGN_OR, RGN_XOR and RGN_DIFF. Non-empty RegionData must contain a
RegionDataHeader declaring Size 0x20 and Type 1, between 1 and 1024 rectangles,
and an RgnSize equal to `CountRects * 16` inside the exact record length.
Bounds must be a non-degenerate rectangle inside the balanced coordinate range,
and every RectL must be non-degenerate and lie within Bounds.

Each record costs 128 work units plus 4 per rectangle, so an empty RGN_COPY
reset costs 128. The record limit,
1024-rectangle cap, 32768 aggregate work bound and joint area-times-work budget
therefore all bound region processing; a 1024-rectangle record costs 4224
units. The record is refused inside an open path bracket because BeginPath's
drawing-function list excludes clip-region changes. GDI+ private-memory
playback remains the sole owner of region combination; admission neither
approximates nor rewrites the rectangle list.

## Prepared evidence and acceptance

Portable tests cover accepted modes, work charges, path-bracket refusal,
malformed headers and sizes, empty-region admission only for RGN_COPY,
degenerate and out-of-bounds rectangles, the 1024/1025 rectangle boundary and
the aggregate work ceiling. Windows tests render the red filled canvas clipped
through RGN_COPY, RGN_AND and RGN_DIFF, restore the excluded rectangle through
RGN_OR and RGN_XOR, and replace an excluded clip through both explicit and
empty RGN_COPY forms, checking interior and exterior pixels for each.
The sole verifier owns formatting, compilation, tests, native pixels and final
acceptance; failures go to an independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.1.29, 2.2.2.19, 2.2.24,
2.2.25, 2.3.2 and 2.3.2.2; Win32 ExtSelectClipRgn, RGNDATA and RECTL.
