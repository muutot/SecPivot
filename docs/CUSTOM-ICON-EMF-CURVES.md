# Bounded EMF curves and rounded rectangles

Development source, 2026-12-05. This extends the later Windows metafile icon
composition; it is outside the frozen entry-exchange verification.

The complete admission pass now permits EMR_POLYBEZIER / EMR_POLYBEZIERTO
and their 16-bit point variants (records 2, 5, 85 and 88), plus EMR_ROUNDRECT
(44). Cubic curves require a positive number of complete cubic segments:
the starting-point form has 1 + 3n points, and the current-position form has
3n points. Exact record lengths distinguish 16-bit and 32-bit point arrays.
The existing coordinate gate applies to 32-bit points; all signed 16-bit
coordinates already lie within its range. Rounded rectangles require the
exact rectangle-plus-corner-size layout and two positive bounded corner sizes.

Each cubic control/endpoint costs 32 primitive-work units; each rounded
rectangle costs 32. These charges share the existing 32768 aggregate-work
ceiling and nominal/actual area-times-work budget of 64 Mi units. The new
records keep the existing object/DC lifecycle, byte/record/dimension limits
and full-file refusal before entering native GDI/GDI+.

Native rendering still uses the existing private in-memory metafile and ARGB
storage. The decoder, PNG normalization, acquisition, worker, session and
publication owners do not change. WMF admission is unchanged. Arc/chord/pie,
polyline-to, text, embedded images, comments/EMF+, external profiles and unknown
records remain unsupported; this is a bounded vector extension, not full GDI+
or KeePass codec parity. Work accounting is not a deadline or whole-process cap.

Three complete portable groups are prepared for cubic count/layout refusal,
weighted aggregate/joint-area boundaries, and rounded-corner/unsupported-record
refusal. A further Windows group prepares actual curved/rounded in-memory
pixel checks, five fresh icon identities, normalized PNG data and encrypted
temporary KDBX save/reopen. The curved pixel oracle requires a red middle above
the endpoint line, rather than treating a straight line as a cubic rendering.
All nine prior test bodies are unchanged; platform selectors retain their
original meaning. Prepared fixtures are not executed acceptance.

Primary source review used MicrosoftDocs/sdk-api's published PolyBezier,
PolyBezierTo, EMRPOLYLINE, EMRPOLYLINE16, EMRROUNDRECT and RoundRect documents,
alongside the locked windows-sys 0.59 GDI record constants/layouts. Cubic
arity, current-position ownership and corner ellipse dimensions follow those
primary definitions. Only structure/arity and conservative admission are
claimed from source review; actual native behavior belongs to the sole verifier.

Root reviews source/Git and integrates this complete logical commit with
`git cherry-pick -x`. Formatting, native compilation, regressions and final
product acceptance join the same next 1PIF/1PUX/metafile/layout composition.
Real failures go to an independent repair agent. No broad TODO is checked.
