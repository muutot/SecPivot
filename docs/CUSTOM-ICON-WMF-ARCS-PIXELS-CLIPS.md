# Bounded WMF arcs, pixels, clips and text/bitmap state

Development source, 2026-12-18. This extends the classic WMF record subset with
elliptical arcs, single-pixel writes, rectangular clip edits and four state
records whose effects belong to text or bitmap operations outside the admitted
drawing subset. The later META_SETTEXTCHAREXTRA and META_SETTEXTJUSTIFICATION
states are covered separately in CUSTOM-ICON-WMF-TEXT-SPACING.md.

## Official record basis

Microsoft [MS-WMF] sections 2.3.3.1, 2.3.3.2 and 2.3.3.13 define META_ARC
(0x0817), META_CHORD (0x0830) and META_PIE (0x081a) as 22-byte records: the
4-byte RecordSize and 2-byte RecordFunction followed by four 16-bit radial
endpoint coordinates and four 16-bit bounding rectangle coordinates (bottom,
right, top, left). Section 2.3.3.19 defines META_SETPIXEL (0x041f) as a
14-byte record carrying a 4-byte ColorRef, a 16-bit Y coordinate and a 16-bit X
coordinate.

Section 2.3.5.2 defines META_EXCLUDECLIPRECT (0x0415) and section 2.3.5.3
defines META_INTERSECTCLIPRECT (0x0416) as 14-byte records carrying a RECT16 in
bottom, right, top, left order. Section 2.3.5.2/3 clipping applies to the
current clipping region exactly like the corresponding EMF records.

Section 2.3.5.23 defines META_SETSTRETCHBLTMODE (0x0107) as the 2-byte
StretchMode (the optional trailing Reserved word is not admitted). Section
2.3.5.24 defines META_SETTEXTALIGN (0x012e) as the 2-byte TextAlignmentMode
flags (optional Reserved word not admitted). Section 2.3.5.26 defines
META_SETTEXTCOLOR (0x0209) as a 4-byte ColorRef. Section 2.3.5.18 defines
META_SETMAPPERFLAGS (0x0231) as a 4-byte MapperValues word; only zero and one
are admitted.

## Admission and work

Every new record requires its exact byte length. Because WMF coordinates are
16-bit signed values, they automatically remain inside the existing balanced
coordinate range. META_SETPIXEL validates its ColorRef and costs one work
unit. META_EXCLUDECLIPRECT and META_INTERSECTCLIPRECT cost 128 units each,
matching the existing EMF rectangular clip edits. META_ARC, META_CHORD and
META_PIE cost 128 units each, matching the existing EMF elliptical arcs.

META_SETSTRETCHBLTMODE accepts StretchMode 1 through 4; META_SETTEXTALIGN
reuses the existing TextAlignmentMode flag mask and combination checks;
META_SETTEXTCOLOR reuses the three-byte ColorRef bound; and
META_SETMAPPERFLAGS accepts only 0 or 1. Text, font and bitmap records remain
refused, so these four state records cannot change any admitted drawing.
No new mapping record is admitted, and WMF paths remain unsupported.

Ordinary WMF without a placeable header still needs an explicit stable
recorded logical frame. META_SETPIXEL, META_ARC, META_CHORD and META_PIE now
participate in that frame observation: a file whose only drawing is one of
these records must first record MM_ANISOTROPIC, origin and extent, and any
later drawing record must keep the same frame. Clip and state records do not
establish a frame.

## Prepared evidence and acceptance

Portable tests cover accepted and refused values, exact layouts, work charges
and ordinary-WMF frame observation for the new drawing records, including
refusal when a later arc observes a shifted frame. Windows tests decode a
placeable WMF with valid state records and require the red rectangle output to
remain byte-identical; decode META_SETPIXEL and require one exact red pixel
with transparent neighbors; decode META_ARC, META_CHORD and META_PIE and
require visible red pixels (with a filled red center for chord and pie); and
decode IntersectClipRect and ExcludeClipRect around a full red rectangle and
check interior and exterior pixels. The sole verifier owns formatting,
compilation, tests, native pixels and final acceptance; failures go to an
independent repair agent.

Primary references: Microsoft [MS-WMF] sections 2.3.3.1, 2.3.3.2, 2.3.3.13,
2.3.3.19, 2.3.5.2, 2.3.5.3, 2.3.5.18, 2.3.5.23, 2.3.5.24 and 2.3.5.26;
Win32 PlayMetaFileRecord and the WMF record-type enumeration.
