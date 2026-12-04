# History-detail scroll fixture repair (prepared)

The history-icon freeze uses Main
`b4dbdccf0d1a5510d74e89ac8dec6383077fd659` and its sole formatter commit
`06859c2feb09e1253c1fdd1a39162e00cf543316`. The original frontend invocation
completed 1694 tests, with 1693 passing and one failing frozen pre-style hash
assertion in `tests/entry-detail-content-scroll.test.mjs`. The immutable original
log remains
`.workbuddy/todo-verification/entry-history-icons-gate-20261205-v1/verify.log`,
SHA-256 `22a187bc1cc21864bdd8f0729c6f21b446c127a6ed642e2fde5f89f15ed5bf0a`.
These counts describe that original invocation, not acceptance of this repair.

The approved history-icon integration adds one complete line to EntryDetail's
HistoryVersionDialog: `customIcons={$vault?.customIcons}`. It changes the
pre-style SHA-256 from the retained formatter-d8f26bf2 value
`2b046e49da2a52bae47972dab0913ed7ae52d84a501ceb3364ef3d936dc88762` to
`65d8ecc00bd5360e84842b967ae29b530335df4f2f381487662b13e29a75c6fb`.
Static UTF-8 byte hashing of both the frozen Main source and formatted-source
snapshot proves that deleting only that exact complete line restores the old
hash. No other script, markup or whitespace difference is admitted.

The fixture now requires one actual HistoryVersionDialog and one explicit
customIcons attribute. It checks one complete ExpressionTag in either supported
Svelte attribute-value representation, its bounded source offsets and exact
`$vault?.customIcons` source, the exact attribute bytes, the complete approved
dialog markup and the unique exact line at that attribute's position before
the stylesheet. Only then does it reconstruct the prior complete component by
slicing out that one line. It does not normalize arbitrary properties,
expressions, comments, callbacks or surrounding whitespace.

The original frozen test receives that reconstructed component locally. Its
complete existing body, old hash and assertion message remain unchanged. All
seven original test declarations and bodies, stylesheet assertions, actual
production notes-function capture and callback execution remain. No production
code is stubbed or replaced and the actual current component still supplies
the AST, script and all other original tests.

An added prepared group checks exact one-line reconstruction and refuses
missing or duplicate properties, alternate catalog expressions, a string,
shorthand, spread, changed indentation, unknown neighboring properties and a
duplicate dialog. A separate changed-notes input demonstrates that the permitted
prop removal still leaves an unrelated notes-script change visible to the
original frozen hash. The existing full-script preservation guard is retained.

Only the owned fixture and this focused document change. The currency gate
records no product, layout, theme, command, dependency, security-policy or TODO
change. Root owns the shared maintenance reference and links this repair during
whole-commit `git cherry-pick -x` integration.

This repair agent performed source/Git/static byte and diff review only, with
no test, parser/compiler/transpiler, formatter, frontend check, build, native or
UI execution. The sole verifier preserves the original RED and continues the
affected fixture and previously unexecuted native closure after integration.
Already passing frontend/build scopes are not repeated.
