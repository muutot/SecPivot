# Metafile geometry oracle repair

Prepared on 2026-12-05 from the complete formatted import/icons/layout v2 source
`0eefd824b82d0abcd9129a1cb0e8f63e2ef6306c`.

The complete native library attempt retained 1652 passing tests and four ignored
tests. Two Windows metafile groups failed their first strict geometry assertion:
the real GDI+ image was 97 by 49 pixels, while the original expected value was
the synthetic EMF's nominal 96 by 48. No pixel/KDBX checks after those failures
are claimed as executed by this repair.

## Format-specific exact dimensions

The synthetic `emf(width, height)` source writes Bounds as
`[0, 0, width, height]` and physical Frame extents as
`width * 2540 / 96` and `height * 2540 / 96`. Microsoft's
[MS-EMF Header Object](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-emf/e4a35c41-e8e3-43f9-bc07-a18e99bb866d)
defines both Bounds and Frame with inclusive edges. This primary definition
was read directly from the official source, alongside the actual fixture
headers and recorded Windows runtime result. Nominal arguments are not an
assertion of the GDI+ image's pixel dimensions.

Production reads the real `GdipGetImageWidth`/`GdipGetImageHeight`, checks the
actual dimension/area/work budgets, owns a canvas of those dimensions, and
draws the admitted metafile with `GdipDrawImageRectI`. It does not promise a
coordinate transform or scale identity with the nominal EMF arguments. Original
PNG export keeps the actual canvas; import and preview keep their existing
separate resize policies. No decoder, admission, native drawing, frame/header,
allocation limit or product behavior is changed by this repair.

Only the two failed groups' geometry oracles change:

| Fixture                                         | Exact expected geometry                                    |
| ----------------------------------------------- | ---------------------------------------------------------- |
| Small EMF, nominal 96 by 48                     | Observed GDI+ canvas 97 by 49                              |
| Placeable WMF                                   | Original 96 by 48 retained separately                      |
| Large EMF, nominal 192 by 96                    | Export canvas 193 by 97, derived from its inclusive bounds |
| Large EMF import                                | Original exact 128 by 128 retained                         |
| Large EMF preview                               | Original exact 128 by 64 retained                          |
| Five curve/rounded EMFs and their reopened PNGs | Exact 97 by 49                                             |

The large-image and downstream expectations remain prepared for the sole
verifier; they were not reached by the original two failing groups. All source
fixtures, platform selectors and equality assertions remain. No tolerance,
alternative dimension or self-derived decoder result is accepted. Existing
red-pixel, curved-middle-above-endpoint, transparent-corner, PNG signature,
five-distinct-ID, encrypted-save/reopen and persisted-icon assertions remain
byte-identical outside the explicitly corrected dimension values.

## Preservation and continuation

Five scoped exact inverse replacements reproduce the complete original
20492-byte test file; the repaired file has 20615 bytes. The inverse matches
both the full Git blob and immutable `formatted-source-v2` bytes. All test,
platform-selector and assertion counts remain equal. Other test bodies,
production sources, fixtures and dependency locks are unchanged. Domain and
security references remain current; shared references/TODO belong to Root.

Original immutable log:
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/import-icons-layout-verification-gate-20261205-v1/canonical-28-test-rust-v2.log`.
Its independently checked SHA-256 is
`e837f98b8927a6c3894203042b847834071e6e7e5484103d17ffa2335ead225e`.
The receipt records the frozen source unchanged, zero production builds, and
exit 101 from `2026-12-05T01:35:42.127Z` to `2026-12-05T01:44:54.464Z`.

This repair agent performed source/Git/primary-document review and builtin
static comparisons only, with no tests, compiler, formatter, build, native
rendering or UI execution. Root integrates the complete commit with
`git cherry-pick -x`. The sole verifier retains the original RED and 1652
successful groups, then resumes only the two failed groups and remaining
unexecuted harnesses/stages after the complete source-equivalence review.
