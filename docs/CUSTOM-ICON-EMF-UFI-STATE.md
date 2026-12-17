# Bounded EMF UniversalFontId state

Development source, 2026-12-18. This admits two font-mapping state records
whose current playback effect is limited to an output-neutral state because
the decoder still refuses every text and font drawing record.

## Official record basis

Microsoft [MS-EMF] section 2.3.11.2 defines EMR_FORCEUFIMAPPING (0x0000006D)
as a 16-byte record containing the common Type and Size fields followed by one
8-byte UniversalFontId. Section 2.3.11.18 defines EMR_SETLINKEDUFIS
(0x00000077) as the common 8-byte header, a 32-bit uNumLinkedUFI count, that
many 8-byte UniversalFontId values, and an 8-byte Reserved field. Section
2.2.27 defines UniversalFontId as two unsigned 32-bit values, Checksum and
Index.

The force-mapping record asks the font mapper to prefer UniversalFontId
instead of LogFont information. The linked-identifiers record selects the
identifiers used during character lookup. Both affect text selection only.
The decoder admits no text or font objects, so neither record can cause a
visible change under the accepted language.

## Admission and compatibility boundary

EMR_FORCEUFIMAPPING must be exactly 16 bytes. Both UniversalFontId words accept
the complete unsigned 32-bit range because the format defines them as opaque
unsigned identifiers.

EMR_SETLINKEDUFIS must be at least 20 bytes, contain at most 64
UniversalFontIds, and have a byte length exactly equal to 20 plus eight times
uNumLinkedUFI. The final eight Reserved bytes are ignored as required by the
specification, including when nonzero. Zero linked identifiers are accepted;
counts above the local bound, inconsistent sizes and overflow refuse the
complete input. Neither record has object handles or modifies the validator's
brush, pen, path or region state. They do not add primitive-work units because
no text is admitted that could consume the mapped fonts.

If text or font playback is added later, these records must be revisited:
their font-selection effects, object lifetime and work accounting must then
join the visible-output and resource model rather than remaining output-neutral.

## Prepared evidence and acceptance

Portable tests cover both exact layouts, the complete unsigned word range,
zero and the exact 64-identifier boundary, 65 identifiers, count and length
mismatches, truncation, trailing bytes and ignored nonzero Reserved data. A
Windows test compares private-memory red-rectangle output byte for byte with
and without both records. The sole verifier owns formatting, compilation,
tests, native pixels and final acceptance; real failures go to an independent
repair agent.

Primary references: Microsoft [MS-EMF] sections 2.2.27, 2.3.11.2 and
2.3.11.18, including the EMRFORCEUFIMAPPING and EMRSETLINKEDUFIS packet
definitions.
