# Detail viewport breakpoint repair preparation

This is a prepared repair, not verified acceptance. The independent worktree starts at
`d8f26bf2cc4a64f7946a86a3d07a0c7925cc7acf`, the frozen detail/View formatter commit. Later
Columns development is excluded. The sole batch verifier owns product execution and affected
continuation after committed-source integration with `git cherry-pick -x`.

## Retained failure

The original actual-component receipt is retained at
`.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/detail-layout-ui-results-v4/receipt.json`.
Its SHA-256 was checked before and after preparation:
`676249f38c6b173a292624d09f043bab2f20e650395abd273cdf5deb7820c0c3`.

All four dark/light and English/Chinese cases at viewport width 721px failed the same assertion:
ArrowUp kept the bottom detail value at 220 instead of increasing it to 230. Their actual content
width was 719px because the shell has borders, while the desktop separator remained displayed.
The original RED receipt and images are not changed or reclassified.

## Prepared behavior

`usePanelLayout.canResize` now admits desktop gestures and separator keys from `window.innerWidth >
720`, matching the Page's existing `@media (max-width: 720px)` layout boundary. Access remains
guarded by the existing element, window and document availability checks.

Actual content width and height still feed the unchanged detail bounds. The correction therefore
keeps list space reserved, fits the pane to the measured container and retains remembered
dimensions. Pointer identity, cancellation, capture loss, settings subscription retirement,
layoutOwner, hidden-pane retirement, disposal and captured save ordering retain their complete
production bodies. Page and EntryDetail markup, CSS, theme tokens and settings schema are unchanged.

## Complete-controller coverage prepared

The existing fixture still transpiles and compiles the entire current composable, then invokes its
actual exported controller. Only the synthetic window's viewport width is added. Existing
`resize(width, height)` calls keep their original admission meaning; the optional third argument
allows viewport width to differ from the measured content width.

The six original groups and all 51 original assertion source lines retain their exact complete test
bodies. Two new declarations prepare 18 cases across viewport widths 720/721/722 and measured
content widths 718/719/720, covering the shell's bordered 720/718, 721/719 and 722/720 boundaries.
Their 42 assertion source lines cover bottom and right separator keys, pointer capture and release,
foreign-pointer refusal, group resizing, content bounds, list space, remembered dimensions and
listener/cursor cleanup. Expected bounds are literal fixture values; no substitute resize algorithm
is implemented in the tests.

## Static preservation and handoff

Builtin text inspection reconstructed both modified files exactly to their frozen Git contents by
reversing only the admission correction and fixture additions. It also compared the entire original
test suffix exactly. This establishes source preservation, not runtime correctness.

The repair agent runs only `git diff --check` and Git/text/hash inspection. No formatter, product
check, build, test, Cargo command, TypeScript/Svelte parser, renderer or UI is executed here. The
historical build cannot certify this changed production source. The sole verifier owns the affected
complete-controller checks, eight prepared actual-UI fixtures and final assembled evidence.

Documentation currency gate: the existing 720px viewport rule is retained and the divergence is
documented here. Root owns shared skill/reference updates at integration, including this controller
admission fact. No shared reference or TODO is changed by this independently owned repair.
