# Entry detail attribute fixture repair

The sole verifier's affected continuation on complete formatter source
`909f3eb25b7599444ea23b78f3c011e52e235fe8` passed formatting and Svelte checks.
Its nine frontend files ran 88 groups: 85 passed and three failed in the new
detail-content fixture's attribute expression reader. The original log remains
at `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/affected-repair-v1/frontend.log`
with SHA-256 `52823b2d6fb68e80aee0fcb1451835b1c1825b66065589b8876f81cc1dc1e4f6`.
The sibling `frontend-receipt.json` and all three original failures are retained.
Actual content wheel/hit verification had not yet executed at this continuation.

Svelte's installed primary AST declaration admits an Attribute value as
`true | ExpressionTag | Array<Text | ExpressionTag>`; quoted values use arrays,
while unquoted callback values can be a single ExpressionTag. The new fixture
only read the array form, so full header/tab, notes keyboard and input/blur
callback expressions were incorrectly refused before their assertions ran.

The reader now follows the same complete-expression path already used by
`tests/detail-panel-layout-markup.test.mjs`: direct `attr.expression`, single
`attr.value.expression`, then the array's first expression. Its integer start/end
admission, full actual production expression slice, transpilation and execution
remain intact. The seven original groups, every original assertion, complete
Svelte markup/style admission, full notes function extraction and original
script/markup byte guard are unchanged. No product CSS, script, markup, shared
reference, TODO or user-protected path changes.

This repair is an independent commit from exact complete source `909f3eb2` and
changes only the fixture reader plus this document. Source and static Git review
are performed locally; no product parser, test, formatter, check, build or Rust
command is executed. The sole verifier owns only the affected fixture
continuation and the still-pending actual wheel/hit content scenes, retaining
all original RED evidence and reusing unchanged successful closures. Root
integrates the complete commit with `cherry-pick -x` and owns shared currency.
