# Entry batch 274–286 dispatcher fixture dependencies

Status: static repair preparation, 2026-12-04. Affected frontend and formatting
acceptance remain assigned to the sole verifier. This is a second independent
fixture repair after `ad974b496e0738704906fb9ece577ec6ecb2ba7d`.

## Retained affected RED

The sole verifier executed the nine legacy fixtures against the immutable
`entry-batch-274-286-affected-20261204-v2/source` snapshot. Its Node summary
records 72 tests, three suites, 68 passing, four failing, zero cancelled and zero
skipped. The four failures are `ReferenceError: resolveEntryMetadataFindAction is
not defined` in these original test cases:

- `entry-batch-257-273-page.test.mjs`: complete parent navigation capture; toolbar
  locate authorization; column cycle/database-mode callbacks.
- `subgroup-browsing.test.mjs`: the View cascade and actual Page dispatcher share
  the persisted subgroup setting.

Retained evidence:

- Log: `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-274-286-affected-20261204-v2/frontend-legacy.log`.
- Log SHA256: `5951a7f0c15a224befbcff9b0609899a2afff4f6f5e8210f0dfcdedf41cc8a69`.
- Receipt: `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-274-286-affected-20261204-v2/frontend-legacy-receipt.json`.
- Receipt SHA256: `c7ab3c36da13908d0fa5934eacca687ec3b9f6e4431c2eedfaa8e36fb69dd8ab`.
- Freeze SHA256: `87d081a2fefd800557568364bd10945dc19892f6ca963015178c6cc6d590addb`.

The receipt records exit code 1 and no source drift. The log and freeze hashes
were checked before this repair. Both complete failed fixture files match the
repair-parent blobs and the actual affected snapshot after CRLF normalization.
The baseline commit alone is not the complete frozen execution input.

The same affected snapshot's format check also remains RED. The sole verifier
reported only the preceding legacy repair document as a Prettier warning and
will supply a separate formatting commit. The original format log SHA256 is
`20d6485d62093585f817312141dec0e21c7ec9aed46d495a566c6b975219f79c`.
This repair does not overwrite either receipt or edit that earlier document.

## Dependency repair

Each of the two tests imports the actual `entry-metadata-find.ts` and
`expiry-find.ts` modules through its existing alias-loader workflow, then binds
their exported `resolveEntryMetadataFindAction` and `resolveExpiryFindAction`
functions into the VM context containing the complete actual Page dispatcher.
The entry batch receives the bindings in its shared Page context; the subgroup
fixture receives them in its real toolbar-action context.

The current complete dispatcher calls the metadata resolver before unrelated
locate, database-order and View actions. The actual resolver checks the fixed
metadata action catalog and returns null for those existing actions, allowing
the original branches and assertions to execute. The expiry resolver was also
audited and supplied from its complete actual module; its prefix branch retains
all existing context, target and exact enabled-leaf admission. No constant
success/refusal resolver, successful-row stub or shortened production body was
introduced. The two fixtures still do not claim expiry/report workflow coverage
from their unrelated legacy actions.

## Static preservation evidence

The repair adds exactly eight source lines across the two test files: two actual
module imports and two VM bindings per file. There are no deletions. It changes
no production source, selector, dispatcher body, extraction code or assertion.

A read-only inverse-patch audit checked each added/context line against the
repaired file and reconstructed both complete original files byte-for-byte in
memory. Both reconstructed files matched the repair-parent Git blobs and the
actual failed snapshot.

| File                                      | Original SHA256                                                    | Repaired SHA256                                                    |
| ----------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `tests/entry-batch-257-273-page.test.mjs` | `0153b6170cf948181c0c00f2606ec886ccdb50cee073832a122fe8f222d32a1d` | `d45fb2dbba9710a6f543cbd70d5310f33cf265c70378dc72cd0b5c55c4ca28d7` |
| `tests/subgroup-browsing.test.mjs`        | `810a99fa9d65bb469d7f1ce90126be451681553e390985a32d864b17a0128d97` | `0c0172cfc2d9b4c644a7050c17bd5c7cfd142e646d958c31a84c9299a1c8045a` |

All 109 original assertion-source lines and all 17 original
`test`/`it`/`describe` declaration lines are unchanged. These are static source
counts, not runtime vector counts. `git diff --check` passed for the two-file
patch. Both staged test hashes matched the repaired bytes, and
`git diff --cached --check` passed for all three staged files.

This repair agent performed only static file/Git reads, SHA256, inverse-patch
reconstruction, source edits and Git integration preparation. It ran no product
code, npm/test/check/build command, formatter, transpiler, renderer or Cargo
command. No vault, credential, provider, OS input or shared clipboard was used.

## Integration and documentation gate

Integrate this independent commit using `git cherry-pick -x <full hash>`, then
let the sole verifier rerun only the affected checks on the assembled frozen
274–286 source plus reviewed repairs. Keep both earlier RED receipts and record
the next continuation separately. This document claims no passing runtime or
formatting acceptance and closes no TODO.

Documentation currency gate: this test-only repair binds dependencies already
provided by the documented metadata/expiry menu interfaces. The independent
record captures the exact error, source identities and assertion preservation.
No production route, IPC, schema, theme token, security invariant or workflow
rule changes; no shared skill/reference edit is required. Shared references and
TODO remain primary-agent owned.
