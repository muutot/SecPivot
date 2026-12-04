# Password-report native fixture repair

Preparation only, 2026-12-04. The sole verifier owns execution and formatting;
this repair runs neither product code nor a formatter and closes no TODO.

## Baseline and delivery

The complete fixture is taken from verifier baseline
`8e28bea37f463a18d818e588f3a5e3810e2a67d7` at
`src-tauri/src/vault/password_report_batch_tests.rs`. This commit adds that
complete repaired file and this independent note. It does not import the
baseline's module registration or shared preparation documents. Integration
must retain the audited complete incoming fixture if an existing registration
composition creates an add/add conflict.

## Exact repair

Two synthetic `set_protected` calls pass their owned repeated `String` directly
instead of borrowing it: the 64 KiB plus one input and the 257-unit input.
Their limits, values and rejection assertions remain unchanged.

The explicitly ignored metadata emitter still evaluates all 30 original inputs
with a fresh original fixture budget. Successful rows keep exactly `id` and
`bits`. Only the actual estimator's exact `QUICK_FIND_LIMIT` error is represented
as `id` plus `refusal: "resource-limit"`, with no score or input value. Any other
error fails through a fixed assertion message without printing the error or
payload. The original output directory, filename and existing-file refusal
remain unchanged. The emitter remains explicitly ignored during ordinary tests.

The valid 256-unit repeated input at `v19` may exhaust the real shared
2,000,000-step budget. A resource refusal is a comparison outcome, not a score
agreement or disagreement. Successful `secpivot-pattern-v1` scores retain their
independent model identity; this repair asserts no KeePass scoring equivalence.
The real estimator, `MAX_UNITS`, shared budget, deadline, cancellation and all
ordinary score-correctness assertions are unchanged.

## Static preservation evidence

Inverting exactly the three edits reconstructs the complete original fixture
byte for byte. All 16 ordinary groups and 88 original assertion lines survive
in order. Fourteen complete ordinary function bodies are byte-identical; each
of the other two reconstructs exactly after restoring its sole ampersand.
The complete vector declaration is byte-identical, retains all 30 raw inputs
and retains `v19` as 256 repeated `a` units. The fixture budget helper is
byte-identical. Root's complete current estimator matches the authoritative
baseline after CRLF normalization; the repair worktree has no estimator file
and adds no production source.

SHA-256 evidence (Git/source text uses LF):

| Object                                      | SHA-256                                                            |
| ------------------------------------------- | ------------------------------------------------------------------ |
| Original and reconstructed complete fixture | `d7507aad0ef15f479610c74988f5c16156250bb2b83ce0c34b1a00eeb69935ee` |
| Prepared complete fixture                   | `5ff97387bcae31b5569daf702c35f77399c50021270afb7632c70c988d7b984c` |
| Complete original input declaration         | `89277fb1559dbba3db5148e70ec9f0b510455093ff2d3ea7d3f83b4eb5af27d6` |
| Complete unchanged fixture budget function  | `fcb8bd688daa3c396f9fce56201001bcdd76d6ad3809857f0dfbc2705420fe8a` |
| Complete baseline/Root estimator            | `4f32cf989b1dd910e1a8646a86a2ede62700ab1fddb2d19c014c4219e43a953c` |
| Original emitter mapping block              | `77b5ffc371a559e0435ba2cd8a5dc6337a3dfe11be844257893a968e373aa6c3` |
| Prepared emitter mapping block              | `d37101c62715bf7b555cb4f3938a47de8c99ba2adadb788d494a9e9ad1df38a3` |

## Retained execution evidence and handoff

The sole verifier reports the original whole native suite as 1544 passing and
four ignored cases, including all 16 ordinary fixture groups passing.
Subsequent Clippy and the explicit ignored emitter were RED. Those are prior
execution receipts, not execution of this prepared repair.

Both original RED files were read and their hashes independently rechecked:

- `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-287-307-native-affected-20261204-v2/lint-rust.log`:
  `67c5e68aff161ca61021e23773b1c1a4d5d695fa516882fd782c55eb935b99b0`.
- `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-official-287-307-20261204-v1/native-execute.log`:
  `f8930c59b7fa3b25f50cf4463c844e748b822e1c32ab85c73aace698ddf816af`.

These artifacts remain untouched. The designated affected continuation runs
the complete 16 ordinary fixture groups, the one explicit ignored emitter,
Clippy and the new formatting gate. It does not repeat the passing whole native
suite, frontend suite or product build. A later execution record must keep its
own artifact identity and document refusals separately from score comparisons.

Documentation currency gate: no production contract, registration, budget,
theme, route or security invariant changes in this commit. This independent
note records the bounded fixture correction. Root owns the final shared
reference review and acceptance documentation for the assembled batch.
