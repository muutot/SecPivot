# Page printable key ownership (prepared)

This repair starts from the complete formatter source
`993d49f0efec0f880d538a1611cdd1260ed00d69`. The preceding EntryDetail guard and
its exact formatted fixture seam remain intact. Actual keyboard continuation
shows password-eye Enter reveal and hide working, then Space reveal failing.
The original v7 failure is retained at
`.workbuddy/todo-verification/import-icons-layout-verification-gate-20261205-v1/compact-detail-keyboard-results-v7/receipt.json`,
SHA-256 `9d92b7cf6dc8d25d33d800131b74ae6afc389481f4e99c29a9f9c7be93b12ed6`.
The identical wait-for-visible locator initially led to an incorrect Enter
failure inference. The complete action record and subsequent event diagnostic
correct it; no original receipt is replaced.

The sole verifier's immutable v8 diagnostic records 32 actual events and three
PNGs with no source drift. Enter reveal performs one password IPC, retains
button focus and reveals the public synthetic sample; Enter hide retains that
focus without another password IPC. On trusted Space, Page's window capture
sets `defaultPrevented=true`, focuses `search-input` and seeds exactly one
space. Keyup then targets that input; the password IPC count remains one. The
event path contains the nested button and its outer role-button field.
The complete diagnostic receipt is
`keyboard-event-diagnostic-results-v8/receipt.json` in the same gate, SHA-256
`cc1064ee86fe48533d5e841f63c4b1f60dfcd0884b336ae92040bfe7c18e41f5`.
The retained phase correction `keyboard-failure-phase-correction-v8.json` has
SHA-256 `ff9d2f9cbf475f3484b47975621d57824d64205d9132e28da7890420111175a6`.
These artifacts prove the capture conflict, not acceptance of this repair.

Page's final `focusSearchOnType` branch previously consumed any unmodified
single-character key after explicit shortcut dispatch. It now also requires
that the event target have no closest button, href link, input, select,
textarea, button/link role or explicit true/empty contenteditable ancestor.
The existing DOM target's `closest` handles nested spans and SVG descendants.
Only the printable-search fallback changes. Explicit configured shortcuts
still dispatch first, including focus-search from a button and a deliberately
recorded plain Space accelerator. Delete, group-picker Escape, input guards,
repeat/busy/menu/modal/reload admission, source/selection handling and filter
generation callbacks keep their original bytes. Plain body, list-row and text
characters still seed search and replace its owner through the original branch.

No CSS, markup, theme token, control metric, preference default, command,
password-access or EntryDetail code changes. The theme gate preserves the
approved compact layout. The repair adds no global Element dependency or
standalone helper to the capture function. Existing complete-handler VM
closures remain sufficient: the five original shortcut/Auto-Type, deletion,
duplication, Escape and menu files retain every byte. Their matched shortcuts,
Delete/Escape branches or disabled printable-search setting bypass the new
target lookup through the existing control flow; no fixture adapter is needed.

One new file prepares seven full-handler runtime groups. It extracts and
transpiles the complete actual Page handler and uses the actual keyboard
service's shortcut matching/dispatch. A deterministic Element/SVG boundary
implements tag/attribute/class selectors, inherited editability, closest and
contains through ancestry. It does not inject an ownership answer or emulate
native activation. The groups cover native and role controls with direct,
span and SVG origins; Space and ordinary printable characters; plain body/list
targets; direct/inherited editing surfaces; explicit focus/recorded Space/clear,
save and Auto-Type shortcuts; setting/modifier/toolbar admission; existing
capture guards; and Delete/group-picker Escape. Focus and action callbacks are
counted with synthetic IDs only. No clipboard, secret, real vault or provider
is accessed.

Builtin UTF-8 comparisons prove that inverting the one 167-byte condition
extension reproduces all 306,479 original Page bytes. The complete handler
range similarly restores its original 3,605 bytes. The 45,152-byte complete
markup/style suffix is unchanged. All five existing fixture files and the
complete EntryDetail component, scroll/runtime fixtures and strict guard helper
match their formatter-base blobs exactly. The old frozen hash and all 17
EntryDetail test bodies remain intact.

This agent performs source/Git and builtin byte/hash inspection only, with no
test, parser/compiler/transpiler, formatter, npm/Cargo command, build or UI
execution. Root owns shared maintenance/structure currency and integrates the
complete logical commit through `git cherry-pick -x`. The sole verifier
continues the affected Page closure, formatting/checks and remaining actual
keyboard scenes. It retains passing bulk/native/layout evidence and builds the
final assembled product once. The actual continuation must cover trusted
Space activation, ordinary body type-to-search and explicit focus-search from
a button. Prepared tests do not close the keyboard RED or any broad TODO.
