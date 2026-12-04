# Entry batch 274–286 maintenance confirmation fixture

Status: static repair preparation, 2026-12-04. The sole verifier retains ownership
of affected product checks and formatting acceptance. Repair parent:
`b46a46f74a891b7d1833e0b7f2106038eef0489a`.

## Retained consumer-closure RED

The sole verifier ran the 24-file Page consumer closure against the immutable
`entry-batch-274-286-affected-20261204-v4/source` snapshot. It records 233 tests,
230 passing and three failing, with no cancelled or skipped cases. All three
failures are in `tests/maintenance-tags-page.test.mjs`: successful maintenance
retains phase `confirm` instead of `result`; the hidden-result prompt remains
present with `maintenance.failed`; old-history result count remains undefined.

- Log: `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-274-286-affected-20261204-v4/page-consumer-closure.log`.
- Log SHA256: `ed7e1a758111942a55d22b5c27788b2b9f1995edc83222df10e781b92c5115f7`.
- Receipt SHA256: `8e36a39a6c7162b1b68c65104b3a7947f2ecf2251a20fe95be9dba835c9e65a1`.
- Freeze SHA256: `9180850fab2c22d2989cc283216fce7f6bfe221284ab0fc8e2567e21e8852513`.

The receipt records exit code 1 and no source drift. Its log and freeze hashes
were checked before this repair. The original fixture matches both the actual
failed snapshot and the repair-parent Git blob after CRLF normalization. The
frozen execution input is the recorded snapshot, not the baseline commit alone.
These RED records remain immutable and no full-gate success is claimed.

## Exact dependency and repair

The complete actual `confirmDatabaseMaintenance` declaration assigns
`entryFilterOwner = {}` before clearing a selected or browsed group absent from
the current tree. The legacy fixture deliberately selects `gone`, but its VM
context has no filter-owner binding. The assignment therefore lacks the Page
state dependency before result count, feedback and result-dialog publication.
The function's unchanged catch reports `maintenance.failed`, consistent with
the retained failure shapes. No runtime reproduction was performed by this agent.

The repair adds only `entryFilterOwner: {}` to that existing VM context. It
mirrors the Page's raw object owner and permits the actual retirement assignment;
it introduces no resolver, constant-success helper or replacement maintenance
body. Original synthetic vault, session, tick and selection seams remain intact.

## Static preservation evidence

The complete confirmation declaration in this checkout is byte-identical to the
actual frozen declaration, including the trailing spacing before the next
`handleClearHistory` declaration. Its SHA256 is
`34b73af8ccb253c9af70684454a145e6658349f790896309122153489007d892`.
The test still extracts the entire production function with `handler.getText(ast)`.

The actual Git patch has one added source line and zero deleted lines. Removing
that sole checked insertion in memory reconstructs the entire original fixture
byte-for-byte. All 23 original assertion-source lines and all three original test
declaration lines are unchanged. These are static source counts, not executed
parameter-vector counts.

| Fixture                                | Original SHA256                                                    | Repaired SHA256                                                    |
| -------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `tests/maintenance-tags-page.test.mjs` | `9231990e890f0e2af1b258ed7f70c185ba5e37a1ba2852f8a66518ab31e22a67` | `43409f2588c4009b20fb3f73f1f4f527e4fc1a004e0c694f0d0b838a5a51f6eb` |

`git diff --check` passed for the one-line patch. Staged test/document bytes
matched the reviewed files; `git diff --cached --check` passed for both files.
This agent ran only static file/Git reads, hashes and
inverse reconstruction. It executed no product, npm/test/check/build command,
formatter, transpiler, renderer or Cargo, and used no vault, credential, provider,
OS input or shared clipboard.

## Integration and documentation gate

Integrate this independent test/document commit using
`git cherry-pick -x <full hash>`. The sole verifier reruns the affected
maintenance fixture on the assembled frozen 274–286 source plus reviewed
repairs, retains this consumer-closure RED, and records a separate continuation.
No TODO is checked.

Documentation currency gate: the fixture supplies the already documented Page
filter-owner dependency without changing production routes, IPC, schemas, theme
tokens, security invariants or workflow rules. This independent record contains
the exact source/failure and preservation evidence; no shared skill/reference
edit is required. Shared references and TODO remain primary-agent owned.
