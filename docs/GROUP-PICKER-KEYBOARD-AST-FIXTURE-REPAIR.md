# Group picker keyboard AST fixture repair (prepared)

The first focused GroupPicker frontend continuation refused during module
initialization at `expression()` while extracting the complete confirm-button
click callback. None of its seven declared groups executed. The retained
`group-picker-affected.log` under
`.workbuddy/todo-verification/entry-icons-rpc-gate-20261204-v1` has SHA-256
`b122a6b154f092b7f17394fae3c81fffe6d39cb667d0f7f5a4b38085b3dfa40a`.
This is a fixture-loading refusal, not seven executed product failures.

The installed frozen dependency matches the lock's Svelte 5.56.10. Its
`types/index.d.ts` declares `AST.Attribute.value` as a boolean, one
`ExpressionTag`, or an array of text/expression tags. Its actual
`read_attribute_value` in `src/compiler/phases/1-parse/state/element.js` returns
the single tag for an unquoted singleton expression and retains an array for a
quoted value. The original helper accepted only the array form.

The complete callback-extraction helper now accepts either one ExpressionTag
object or an array containing exactly one ExpressionTag. It requires exactly
one named ordinary attribute, a real expression type, integer source offsets
and an in-bounds nonempty range. Missing or duplicate attributes, boolean/text
values, mixed or repeated tags, unknown tag forms, absent expressions and
invalid source offsets still refuse. Complete callback source slicing is
retained; no handler stub or shortened body is substituted.

All seven original complete test bodies, complete GroupPicker/ModalShell script
compilation, actual escape-stack import, click callback hooks and deterministic
DOM/focus/default-click seams remain unchanged. One added prepared group parses
both actual quoted/unquoted syntax forms and covers the refusal boundaries.
The GroupPicker product and its entire style block are unchanged.

This agent inspected installed dependency types/source and Git diffs without
running any parser, compiler, test, formatter, browser or product command.
Root links the focused repair from the shared maintenance reference and
integrates the complete English gitmoji commit with cherry-pick -x. The sole
verifier retains the initialization RED and continues only this affected file
and the product's affected actual UI acceptance. Prior passing Editor/View and
native stages retain their evidence without repeated execution. No TODO changes.
