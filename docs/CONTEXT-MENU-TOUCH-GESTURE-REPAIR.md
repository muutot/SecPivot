# Context-menu touch gesture repair

The retained 274–286 touch-v4 actual-component receipt records one real browser
tap at the unobscured right edge of the Copy row. Its trace is
`pointerenter -> pointerdown -> pointerup -> click`, with `pointerType: touch`
for every event. The old `pointerHover` opened Copy on `pointerenter`; the same
tap then reached `toggle` and closed the already expanded path. The leaf count
was 0 instead of 1. This failure requires a production gesture repair.

The component now admits hover only from a non-touch `pointermove` whose target's
nearest `.submenu-anchor` is the current row. Recursive rows no longer bind
`pointerenter` to hover. Touch entry and scrolling do not change the path; the
existing complete click/toggle path owns tap opening, closing and leaf dispatch.
Mouse/pen movement retains the stationary-layout and nested-bubbling guards.

The existing item-object/path/disabled-ancestor validation, bounded depth 8,
keyboard navigation, deferred focus ownership, source replacement retirement,
viewport positioning and close/dispatch bodies are unchanged. There is no new
event suppression, pointer capture, touch state or timer. The scoped style block
retains its exact original bytes (SHA256
`0413607187c9d5895ca038ac0e7cbde91ef2f6786b73f194b056288fc5e5b8b2`)
and no theme token, row metric, icon, label, settings control or menu structure
is added.

The original failure remains at
`.workbuddy/todo-verification/entry-batch-274-286-gate-20261204-v1/entry-batch-ui-touch-results-v4/receipt.json`.
The receipt's emitter hash is
`4fc28b673930fd49bd8146eb34c1fc89f0a80af416d429978b350b6067095211`;
both retained failure images have hash
`83d40358ccce16eb664010e5a5e585c33bd4b67e6abcc83d745ffe6db57dc899`.
The earlier centered-tap timeout is separate and remains recorded.

Development/static review is based on main
`0810a63977cb5d51786426ed748edcf22528b066`. The sole verifier owns affected
complete-function regressions and actual browser-tap continuation: first tap opens
and stays open, second tap closes, real leaf tap dispatches once, touch scrolling
does not switch branches, disabled/stale sources refuse, and mouse/pen/keyboard
focus behavior remains. The two earlier assertions that specifically required
touch-entry opening and a pointerenter binding need the new complete gesture
contract; other assertions stay intact. No product check, build, test or formatter
ran on this repair agent, and no TODO is closed. Root owns matching shared-reference
updates during cherry-pick integration. Native WebView/OS/client evidence remains
outside the headless Chrome preview.
