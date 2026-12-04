# Legacy expiry cleanup effect selector repair

Source preparation dated 2026-12-04. Runtime acceptance and formatting are
pending with the sole batch verifier. This repair executed no product script,
test, build, compiler, formatter, transpiler, Svelte/TypeScript parser or
renderer. All checks below are static file/Git/hash/text comparisons.

## Retained original failure

The first frozen 287-307 unified gate failed while importing
`tests/entry-batch-274-286-page.test.mjs:78`. The existing
`complete expiry cleanup effect` assertion observed two matches instead of one.
Its selector matched any complete `$effect` containing
`vault.cancelAdvancedSearch(owner.requestId)`. Both the actual expiry cleanup
and the newly added report cleanup contain that statement.

The immutable original log is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-287-307-gate-20261204-v1/verify.log`.
Its independently checked raw SHA-256 is
`5900323a093451f488278cee546500999f0c9259479de8850a9944b2a1315eaa`.
That gate remains RED; this preparation is not replacement acceptance.

Frozen source receipt identities:

- Baseline: `6c1da5443ac923f883d58a6b58d16ea907a71626`.
- Tree: `5b72bb1648e28bd613c3f9cc66d7f1e44cb23207`.
- Fixture head: `5c57741e0b84a5ff42057bd348b58dedaccf1711`.
- Freeze SHA-256: `1fe5961a0cf7729834cf7e62b6dc78f9272baf725d0a4092eb2080949a71b869`.
- The verify source receipt reports an empty source-drift list.

## Minimal repair

The selector retains its actual `$effect` and cancellation-statement conditions,
then requires an actual arrow function with a block body containing a direct
variable declaration whose name is `owner` and whose initializer is exactly
`expiryView`. It therefore binds the expiry owner through the TypeScript AST,
rather than matching the shared cancellation text alone.

The fixture still extracts the complete actual effect callback through
`effects[0].arguments[0].getText(ast)`. Its exact-one assertion, every complete
production function/derived/callback extraction, the VM construction, all 14
original test groups and all cleanup assertions are unchanged. No production
effect, report behavior, test body, assertion or oracle is removed or weakened.

## Static preservation and source evidence

The original fixture blob from
`c7bdae6d4836397e9e9934fa571f66263465cf7c` (source
`18023f3bf687d15be53288af0baa69ab1d6c67bd`) exactly matches the frozen gate copy
and current Root copy after LF normalization. The repair checkout lacked that
file, so only this unchanged blob was restored into local baseline commit
`03bcb8ad69263c59d3865c8087978fcdf029c158`. The final repair commit is a minimal
delta against that existing fixture; the local baseline import is preparation
for the repair checkout.

Inverting the sole selector replacement in memory reconstructs the entire
original fixture exactly. Its original/inverse SHA-256 is
`3acbbfecbd2976bb2c3f19be5c5f9188634369a335407966e3781c089d8e3a88`;
the prepared fixture SHA-256 is
`ce6e3f69583e7778bd8dcc656401b8b2cc3bacbaeb799d5a608423cf9531e99a`.
All 59 original assertion lines remain in order. The complete original file
suffix from the Svelte attribute extraction through every original helper,
callback and test is byte-identical after LF normalization.

The complete frozen page was read statically, with LF SHA-256
`7fac82d8748ce319c244cc8634f12ef685f55e7e2ebbcf118d96dfa015473347`.
Independent balanced text extraction retains both complete relevant effects:

| Direct captured owner | Complete effect LF SHA-256                                         |
| --------------------- | ------------------------------------------------------------------ |
| expiryView            | `064b6a622dafaf4737a77d2d5279307d76c28e4aba79581416977d2700cc64ff` |
| entryReportView       | `3ed8b2f46cca3e8e874dbf4762c95b919d92b8481ff278637908ff82b604c7a0` |

The old shared-text selector has two candidates in this static model; exact
direct expiry-owner binding has one. This is source-shape evidence, not
execution of the AST selector, actual effects or product tests.

## Currency and verification handoff

This commit changes only the legacy fixture selector and this independent
repair document. No production contract, schema, security invariant, UI layout,
shared reference or TODO changes; the independent document records the bounded
selection rule and retained failure. Root owns shared final documentation
currency review. No TODO is checked.

Integrate the full repair commit with `git cherry-pick -x`. The sole verifier
owns formatting and the affected frontend continuation against the frozen/latest
source composition, preserving the original failed gate and recording the new
result separately.
