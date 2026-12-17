# Bounded placeable-WMF extent scaling

Development source, 2026-12-18. This extends placeable WMF mapping-state
admission with the two relative window and viewport extent records.

## Official record basis

Microsoft [MS-WMF] defines META_SCALEWINDOWEXT (0x0410) and
META_SCALEVIEWPORTEXT (0x0412) as 14-byte records. After the six-byte generic
header, each record carries signed 16-bit yDenom, yNum, xDenom and xNum values
in that order. The matching extent is multiplied by the numerator and divided
by the denominator.

The record constants and parameter order match the wingdi.h declarations and
the Win32 ScaleWindowExtEx and ScaleViewportExtEx functions. Following the
existing EMF admission rule, all four operands must be nonzero. Signed 16-bit
format limits already keep every operand finite and bounded.

## Admission and work

Both records require their exact 14-byte layout. They are admitted only when a
placeable WMF header already fixes the physical frame. They cost no primitive
work and leave object ownership, clipping, drawing bounds and canvas
allocation unchanged. GDI+ private-memory playback performs the accumulated
mapping arithmetic and its substitution for fixed-scale modes.

Ordinary WMF without a placeable header remains refused for these relative
records. Its undocumented physical frame must be proven from the explicitly
recorded absolute mapping before native playback; the current ordinary-WMF
frame tracker intentionally does not infer a device frame across relative
extent changes. This keeps the placeable extension complete without relaxing
the device-independent frame guarantee for ordinary WMF.

## Prepared evidence and acceptance

Portable tests cover positive, negative and 16-bit endpoint operands, zero
operands, truncated and trailing layouts for both records, and refusal in an
ordinary-WMF recorded frame. A Windows test decodes the same red rectangle
with no scaling and with each scaling record around an MM_ANISOTROPIC
placeable WMF, requiring identical bitmap dimensions, visible red output and
byte-wise different results from the baseline. The sole verifier owns
formatting, compilation, tests, native pixels and final acceptance; failures
go to an independent repair agent.

Primary references: Microsoft [MS-WMF] META_SCALEWINDOWEXT and
META_SCALEVIEWPORTEXT records, Win32 ScaleWindowExtEx and ScaleViewportExtEx,
the EMF extent-scaling admission in CUSTOM-ICON-EMF-SCALE-EXTENTS.md, and
wingdi.h.
