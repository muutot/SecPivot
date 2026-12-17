# Complex custom-icon metafile design

Design, 2026-12-18. This defines how SecPivot can expand beyond the bounded
classic EMF/WMF subset without treating a structurally valid record as proof
that Windows GDI+ produces the expected pixels.

## Observed constraints

The current decoder rejects a complete icon before native playback unless
every record fits its explicit bounds. That rule remains mandatory for complex
text, embedded bitmaps and raster operations, but it is not sufficient.
Microsoft format validity and Windows private-memory playback can differ:

- `EMR_BITBLT` vertical source cropping is ambiguous between GDI and GDI+.
- Scaled `EMR_STRETCHBLT` output differs between GDI and GDI+; the admitted
  form is therefore fixed at 1:1.
- Partially transparent `EMR_ALPHABLEND` pixels produce rounding and
  destination-alpha differences; only binary alpha is admitted.
- Destination-dependent ROP2 modes can produce dithered results on the
  transparent ARGB playback canvas; only an exact operation whitelist is
  admitted.
- A record can pass structural inspection and still be ignored by GDI+
  private-memory playback. Native pixel evidence is required before a new
  rendering record can remain admitted.

These findings are recorded in the focused EMF/WMF documents under `docs/`.
The renderer's private ARGB canvas, GDI+ replay, 8 MiB input cap, record,
object, coordinate, canvas and joint-work limits remain the shared security
boundary.

## Admission policy

Every future rendering extension has to fit one of two paths.

1. **Direct bounded replay.** Admit the original record only when its format,
   dimensions, transforms, color interpretation and raster operation are
   fixed, and a Windows in-memory test proves the intended pixels through the
   private GDI+ surface. GDI/GDI+ differences may not exist inside the admitted
   slice.
2. **Deterministic normalization.** If replay is ambiguous or ignored,
   translate the record into a canonical, bounded operation whose output is
   owned and tested by SecPivot. This path cannot merely rewrite an unknown
   record and hope GDI+ chooses the same interpolation, color table or
   anti-aliasing behavior. It needs a complete local rasterization contract or
   a proven equivalent record sequence.

An extension that has neither proof stays refused as a whole. Partial pixels
or best-effort output are not accepted for an icon whose UI representation may
silently differ from KeePass.

## Complex text

The current bounded text subset requires horizontal fonts, controlled
encodings, explicit string lengths and predictable resource charges. Future
text work proceeds in orthogonal steps rather than enabling all classic text
state at once:

- First admit additional font attributes only when their exact serialized
  values are constrained and the selected font handle is already owned and
  bounded. Font face names and missing-font fallback remain host state.
- Rotation, escapement and negative heights require a pinned Windows test
  fixture with an explicitly selected installed font. The test must compare
  the candidate output with an independent Win32/GDI+ oracle and prove the
  clipping and baseline geometry, not just a nonempty bitmap.
- Right-to-left layout, complex-script shaping, glyph indices, EMF+ text and
  printer escapes change the shaping pipeline. They stay refused until a
  dedicated text engine can reproduce the required Unicode and font results
  inside the existing resource bounds.
- Batching records may share one admission charge, as `EMR_POLYTEXTOUTA/W`
  already does, but every string offset, length, advance and referenced object
  remains individually validated before playback.

Font availability is allowed to be a documented host-dependent output
property, as it is for ordinary desktop KeePass. Structural ambiguity,
unbounded fallback and untested shaping are different and remain refusals.

## Embedded bitmaps

Bitmap growth keeps source data fully owned by the record. New DIB formats
need an explicit compression, palette/usage rule, scanline stride, orientation
and byte-count calculation before pixels are considered.

- The preferred next raster cases remain bottom-up or top-down forms whose
  orientation is already proven for the exact record, fixed at 1:1 with an
  identity source transform and a deterministic copy operation.
- Scaling and mirroring cannot be admitted from destination extents alone.
  They require a fixed resampling specification. Without one, GDI+ may select
  different filtering or rounding from GDI or KeePass. SecPivot should either
  implement a bounded canonical resampler or continue refusing these records.
- Paletted images require a complete explicit color table and a canonical
  palette-use rule. Implicit system palettes, color-table writes and color
  matching remain outside the subset.
- Transparency is treated as a new raster contract, not an alpha shortcut.
  Each candidate fixes bit depth, transparent/background color semantics,
  orientation, clipping, compositing and rounding, then adds an exact pixel
  oracle for transparent holes and overlapping destination pixels.
- Color adjustment and ICM state may only become observable when the matching
  bitmap transfer has a fixed byte-level color pipeline. Until then they stay
  output-neutral and cannot justify admitting the bitmap record.

Every candidate charges the full source pixel count even when clipping or a
source crop displays fewer pixels. The source buffer, masks and temporary
conversion buffers must remain caller-owned or RAII-owned.

## Unstable raster operations

Raster operations are classified by what they read:

- Constants and copies of the selected foreground can be admitted when their
  results are exact on the private canvas.
- Operations that read destination pixels, the current pattern/brush,
  device palette or color-managed surface require a truth-table oracle on
  the same transparent ARGB canvas. Dithering or non-primary colors remain a
  refusal.
- Stretch modes are observable only once scaling is admitted. Halftone,
  anti-aliasing, gamma and device-dependent filtering remain refused unless
  SecPivot owns their complete implementation.
- A new operation is not added by widening an existing numeric allowlist. It
  needs a focused document, portable boundary tests and Windows RGBA evidence
  against a baseline or independent oracle.

## Evidence and delivery sequence

Each increment should keep admission and rendering small enough to audit:

1. Add a portable full-record parser with exact lengths, signed arithmetic,
   object ownership and conservative work charges.
2. Add portable acceptance/refusal tests for every new bound. Preserve all
   existing test bodies.
3. Add Windows private-memory tests for displayed pixels, transparency,
   clipping, dimensions and resource refusal. If GDI+ ignores the record or
   differs from the oracle, remove admission rather than weakening the pixel
   assertion.
4. Let the sole verifier combine multiple completed increments into one
   unified build and test run. Real failures go to an independent repair
   agent; the main development line does not run per-feature full builds.
5. Keep TODO items open until implementation, tests and final acceptance all
   match their wording.

This design completes the planning item for complex text, embedded bitmaps
and unstable raster operations. It does not claim those broad formats are
implemented, and it does not replace the existing refusals.
