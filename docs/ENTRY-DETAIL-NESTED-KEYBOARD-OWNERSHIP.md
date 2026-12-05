# Entry detail nested keyboard ownership (prepared)

The complete import/icons/layout composition at
`0eefd824b82d0abcd9129a1cb0e8f63e2ef6306c` exposes a real keyboard failure in
EntryDetail. The outer editable field handles bubbling Enter and Space with
`preventDefault()` and `startEdit(target)`. Enter on the nested password eye
therefore cancels the button's native activation; the hidden-password edit gate
does not reveal it. The same outer handler surrounds username copy, password
copy, URL actions, custom-field actions and inline inputs.

The original actual-component keyboard RED is retained at
`.workbuddy/todo-verification/import-icons-layout-verification-gate-20261205-v1/compact-detail-ui-results-v3/receipt.json`,
SHA-256 `1053960a704e085f0364c5e9c3d0028e1015f8ce3f05b7db710825b5fa022a2f`.
Its dark/English 1280x550 right-pane scene cannot reveal the public synthetic
sample after eye Enter. The v4 mouse comparison reveals that sample in its
first scene; that receipt is not a wholly passing run. Its SHA-256 is
`9ea3868fea7d7534e1d4742a9d301ca1fa2308d8a8639555f779bd7d9efe46ab`.
The sole verifier reports v5 closing the remaining seven layout scenes. The
combined eight scenes, 48 checks and 64 PNGs cover layout and the mouse
comparison; they do not close the keyboard RED.

The source adds one guard at the beginning of the complete existing
`onFieldKeydown`. When both targets are Elements, it walks from the event target
to the closest button, href link, input, select, textarea, button/link role or
explicit true/empty contenteditable element. Only a control contained by the
outer currentTarget and different from that currentTarget owns the key. The
handler then returns without preventing default, stopping propagation or
starting outer editing. SVG descendants inherit the same Element ancestry.
The outer role-button itself and its ordinary text descendants still enter
editing on Enter/Space through the original branch. All other keys keep their
original behavior. The existing inline handler still commits/cancels itself;
its bubbled key cannot reenter outer editing.

No markup, CSS, token, metric, revealed value, edit/save callback, vault-session
guard, note function, clipboard function or password-access gate changes. The
theme gate retains the approved compact visual language and the existing
complete-pane scroll/containment styles. No secret, user vault or real clipboard
is read, logged, persisted or transmitted.

The original scroll fixture keeps all eight complete test bodies, messages,
CSS assertions and the frozen pre-style SHA-256
`2b046e49da2a52bae47972dab0913ed7ae52d84a501ceb3364ef3d936dc88762`.
Its setup receives the old view only after a strict approved-function seam.
The helper parses the complete actual TypeScript script, requires one complete
top-level `onFieldKeydown`, and accepts only the exact original function or that
entire function with the globally unique exact approved guard at its beginning.
The current production setup requires the guard. Unknown functions, selectors,
extra behavior, misplaced guards and duplicates are rejected. The helper slices
only the guard's bounded source range. The raw current component remains the
input to the frozen restoration, which reparses the normalized text before
using the existing exact history-icon prop seam. The original note functions,
markup and CSS remain unchanged in the original fixture's view.

Three appended seam groups prepare exact restoration, rejection cases and a
changed-notes counterexample that must remain visible to the old hash. A new
file prepares six complete-function runtime groups. It extracts and transpiles
the actual complete production field and inline keyboard functions and uses a
deterministic structural Element/SVG boundary with general tag/attribute
selector matching, ancestry walking and containment. It does not inject chosen
closest results or emulate native button activation. The groups cover all four
outer targets, nested controls and SVG descendants, plain/unrelated/non-Element
boundaries, ordinary keys, inline commit/cancel and the four complete actual
Svelte owner callbacks plus their input bindings. Only edit/commit/cancel calls
are counted; no production value or clipboard action is executed. No runner,
dependency or CSS-mirroring test is added.

Builtin string/UTF-8 byte comparisons prove that removing the one 379-byte
guard restores all 67,993 component bytes to both the Git base and immutable
`formatted-source-v2` snapshot. Removing the guard and the existing exact
history prop line restores the unchanged frozen pre-style hash. Inverting only
the documented import/setup/restorer additions and removing the three appended
groups reproduces the entire original 17,102-byte scroll fixture. Every old
body and oracle therefore retains its bytes.

This agent performs source/Git and builtin byte/hash inspection only. No test,
parser/compiler/transpiler, formatter, npm/Cargo command, build, browser or
product UI is executed. Root owns shared maintenance/structure currency and
integrates this complete logical commit with `git cherry-pick -x`. The sole
verifier accepts the complete assembled source and continues affected fixtures,
formatting and actual Element/SVG Enter/Space ownership, focus, outer editing
and inline input behavior while preserving all original RED receipts. The
latest combined final product is built once. Prepared groups and byte
preservation are not runtime acceptance; no broad TODO is checked.
