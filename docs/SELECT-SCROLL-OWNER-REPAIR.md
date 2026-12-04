# Select scroll-owner repair (prepared)

This repair starts at frozen fixture formatter
`5fd0099e6e0c597c8a054a074884f6b6cafeae4f`. The actual font UI continuation
retains its original touch failure under
`.workbuddy/todo-verification/local-font-families-gate-20261205-v1/local-font-ui-results-v4/receipt.json`,
SHA-256 `1f0b1874ba0899152e431f348de22a47a5814e767d3baef9c44c96000076b78c`.
The 320-by-480 light English touch case opened the real size Select and then
lost its listbox. An already passing keyboard scene is not repeated.

The independent actual event trace remains in
`local-font-touch-diagnostic-results-v1/receipt.json` under the same gate,
SHA-256 `183ed54141d782cdfb349357d548845d2f188b3f44872f072215778efbb824a1`.
It records native touch/mousedown/focus/click, an open size trigger, then a
scroll whose target is the previously focused font input itself. The trigger's
before/after bounds remain exactly x=102.015625, y=225, width=107.453125,
height=30. The input's internal caret/blur scroll did not move the anchor;
the Select window capture handler nevertheless closed for every nonportal
scroll. The original RED, diagnostic trace and images remain immutable.

The actual capture handler now distinguishes scroll ownership. A Node in the
open portal remains exempt. Window and document viewport scrolls still close,
as does a real DOM ancestor whose contents include the trigger. The trigger
itself, its descendants, sibling text fields, unrelated scroll containers and
unknown targets do not close for internal scroll alone. Node checks precede
containment, so viewport EventTargets cannot be passed to Node.contains.
No geometry polling, timing delay, selector heuristic or global scroll
suppression is added.

The same window scroll capture registration and exact cleanup remain. Outside
pointer/focus and resize still close; portal scrolling, positioning, keyboard
typeahead, option publication, focus-request retirement and existing handlers
retain their code. Props, markup, CSS and theme tokens remain byte-identical.
FontFamilySettings, both font parents, schema and size helpers are untouched.

All eight original Select navigation test bodies and assertions remain
byte-for-byte unchanged. Three added prepared groups extract the complete
actual listener-registration effect from the existing TypeScript source AST
and execute its real emitted callbacks and cleanup with the original complete
Select method fixture. A minimal node tree supplies actual ancestry identity;
no alternate close handler or standalone mirrored predicate replaces the
production listener.

The new groups cover pointer and keyboard opening, focused sibling input and
textarea scroll, unrelated container scroll, trigger and portal descendants,
unknown targets, full open/highlight/prefix/focus-request state retention and
zero writes. Separate actual listener calls retain close behavior for row,
panel, body, document and window owners, including pending focus cancellation.
Outside pointer/focus/resize and the exact four-listener cleanup remain covered;
dispatch through removed registrations cannot close a later opening.

Only Select.svelte, its existing focused test and this document change. The
currency gate identifies a corrected shared Select scroll-ownership pattern;
Root owns shared references and links this repair during whole-commit
`git cherry-pick -x` integration. No visual contract or broad TODO changes apply.
This agent performed source/Git/static review only, with no checks, tests,
parser/compiler/transpiler, formatter, build or UI execution. The sole verifier
continues the affected Select file, component check and failing actual UI
scenes. Already passing scopes and the unique batch build are not repeated;
Root's next assembled build can cover the final product bytes.
