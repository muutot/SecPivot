# Configure Columns short-height focus repair (prepared, unverified)

This independent unit changes only the moved-focus reveal in
`EntryColumnsDialog.svelte`. It is based on
`3dab12effa8d3f186d90e467de6d5c06d9bccce6`; the original Columns source SHA-256
is `0f3b1a527ff34d42c73be2397cc9439b04277298e88c91ac7883b08f7fdc3038` and the
unchanged ModalShell source SHA-256 is
`9414bc288ce74682d922bb805b75a57241822281c7c829b0d89f3049e2fd99ab`.

The sole verifier retained a real focused-control RED in its original frozen
Page: Chinese/light, 320 by 220, keyboard, moving Custom 080 Up from page 101
onto page 100. Focus correctly stayed on the move control. The body occupied
y82–128 (46px), the wrapped row y82–157 (75px), and the 30px button y120–150.
The button was clipped by 22px even though body scrollTop 8108 had 37px left
before its maximum 8145. The outer dialog occupied y24–196 and was not the
clipping owner. Aligning the whole row's top cannot expose its lower control
when the complete row exceeds the available content height.

Original evidence remains under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/columns-sorting-view-gate-20261204-v1/columns-sorting-ui-results-v11/`:

- `receipt.json`, SHA-256
  `695f632bbd8d3a4b6d9d1316f19b56ec93173e080882f0766462ed2cd5c36c30`.
- `light-zh-CN-320-220-keyboard-boundary-focused-control.png`, SHA-256
  `e568808212898942aff3073695502fe5e2d004ae476491272b1133bb825d6060`.

When a moved row fits the owning body's client height, the original complete-row
reveal stays intact. When a wrapped row exceeds that height and a focus control
exists, reveal measures that actual preferred or enabled fallback button.
Client-border-aware bounds reuse the shared body's existing 8px focus space.
Only the nearest `[data-modal-scroll-region]` changes scrollTop. Tick, alive,
finished, source identity, list identity/connection, fixed selectors and fallback
selection retain their existing complete guards and ordering.

No CSS, theme token, typography, control metric, markup, pagination, Apply/Cancel,
search, metadata transaction or shared ModalShell behavior changes. In particular,
the previously reviewed initial footer clipping is a separate observation: the
original outer overflow fallback made every footer control reachable in the sole
verifier's three short-window v9 continuations. This repair does not squeeze all
content into the first screen or replace that approved outer scroll design.

`tests/entry-columns-short-height.test.mjs` prepares eight groups using the unique
complete production PAGE_SIZE and five full production declarations. Its
deterministic local DOM seam supplies changing measured rectangles and native
scroll clamping, not a replacement reveal algorithm. It covers actual global
101-to-100 move/page order, the retained RED geometry, both reveal directions,
already visible controls, client borders and end-of-scroll, normal complete-row
behavior, enabled fallback, all five retirement guards, unusual IDs and missing
row/control/owner boundaries. The original complete component fixture adds only
the real clientHeight/clientTop and control rectangle to its existing local DOM
context; all original assertions, production extraction and guards remain.
These prepared assertions are not executed acceptance or rendered geometry proof.

This development agent performs source review, immutable evidence/hash checks
and `git diff --check` only. It does not run parser/compiler/transpiler, formatter,
checks, tests, build, Cargo, browser or application execution. Root integrates
the complete commit with `git cherry-pick -x`. The sole verifier owns the affected
focused-control continuation and necessary regression/format checks on assembled
sources; the original RED and prior sole build remain. No broad TODO is checked.

Documentation currency gate: no setting/command/ownership/token/layout pattern
is introduced, and existing shared references remain accurate. This document
records the local exception to complete-row reveal and preparation status;
Root owns any assembled reference/evidence update.
