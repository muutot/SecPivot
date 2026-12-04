# History Events frontend fixture repair

This repair starts from fixed Main `3e121f75948cb693a3c1a465420e193152f197c2`. It addresses the eight actual frontend failures from the sole unified verification attempt, using the frozen `entry-batch-history-events-gate-20261204-v1/formatted-source` inputs. Later Root detail-layout development is outside this repair.

The original RED log is preserved at `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-history-events-gate-20261204-v1/verify.log`, SHA-256 `886977315d0b35bd6a70023a251c7818d223bbcc0d6b7a45253e98503cab5532`. Static review rechecked that hash before and after the edits.

## Actual failures and minimal corrections

Six failed cases in `tests/escape-action.test.mjs` (frozen lines 154, 168, 180, 205, 242 and 260) and one case in `tests/menu-keyboard.test.mjs` (frozen line 474) raise `ReferenceError: historyEventsDraft is not defined`. The complete actual Page `isCommandSurfaceOpen` body now reads `historyEventsDraft !== null`. Both existing VM surface catalogs therefore supply the new property as `null`. Escape's unchanged surface loop also tests the open state; the menu case includes the new owner in its existing independent Save-blocking/dismissal loop. Actual Page handler bodies are unchanged.

The failed case in `tests/history-events-dialog.test.mjs` (frozen line 213) applies its raw-source no-value-read regex to the complete component. The legal `FIELD_LABELS.password` initializer is the static i18n key `"tcato.password"`, which accidentally matches `\.password\b`.

The repair keeps the original forbidden-read regex exactly. The existing complete constant extraction also retains each actual initializer node. The final test requires the actual `FIELD_LABELS` initializer to be an object, requires exactly one direct password label, requires that initializer to be a string literal equal to `tcato.password`, and checks its complete source range. Only that admitted literal is replaced by an empty literal before the original gate runs over every remaining component byte. No expression, import, other string or markup is removed. Dynamic or duplicate password labels refuse before exclusion. This does not exempt password member access, TOTP/custom-field/attachment reads or a vault-service import.

The complete existing label helpers, keys, pagination, day grouping and row-activation bodies remain extracted. The row-activation fixture's throwing private-field getters, names-only label assertions, markup checks and all existing assertions remain authoritative.

## Static preservation

| Fixture               | Original/current groups | Original assertion source lines | Current assertion source lines | Complete unchanged test bodies                                   |
| --------------------- | ----------------------- | ------------------------------- | ------------------------------ | ---------------------------------------------------------------- |
| Escape action         | 10 / 10                 | 31                              | 31                             | 10                                                               |
| Menu keyboard         | 19 / 19                 | 89                              | 89                             | 18; the affected body adds only two catalog entries              |
| History Events dialog | 6 / 6                   | 52                              | 57                             | 5; the affected gate adds five static-label admission assertions |

All 35 original test declarations and 172 original assertion oracles remain. The five new assertions validate the narrow literal exception. These are static source counts, not passing execution counts. Complete inverse reconstruction of each actual Git patch recovers its original file exactly. No original assertion is deleted; the no-value-read assertion uses the same regex with the admitted-label-only source projection.

LF-normalized original-source hashes:

| Source                                                  | SHA-256                                                            |
| ------------------------------------------------------- | ------------------------------------------------------------------ |
| `tests/escape-action.test.mjs`                          | `0863a115849b6149e775a8820ca20837bf37743afb0c135b21cc5c1f12dde908` |
| `tests/menu-keyboard.test.mjs`                          | `3a3194fbe9fd8cd6731e7590492e70be40d53926cf5670d4781486e7239483b9` |
| Main `tests/history-events-dialog.test.mjs`             | `dabaf6baf9794117009f3ee521a9e5e425eab79dc085e35bb75d597d0de4399c` |
| Frozen formatted `tests/history-events-dialog.test.mjs` | `17c20e42a59781427e4bf934e50d342b4b10e48bea88e18e2d8d4385f6639774` |
| Main Page                                               | `74053d26bf3e9cd42978039b7e5af892f1cfba0a1e1a771dc02ced8770d6a16a` |
| Main History Events component                           | `df44de4cc39c5cd907fd90d36bf6b0bdd427d0faef9ab47a334cb00c5af274fd` |

The two legacy fixtures match the frozen files exactly before repair. The History Events test has different Main/frozen bytes after the recorded formatting stage; source-aware integration must retain the frozen complete bodies and apply only this repair. No full-file formatting changes are bundled. Static text controls confirm that the unchanged regex still matches private member access and a vault-service import after exclusion of the one actual label literal.

## Verification and documentation currency

The repair agent ran builtin file/Git/hash/text inspection and `git diff --check` only. No product test/check/build, Rust compilation, formatter, TypeScript parser/transpiler or renderer was executed. Root integrates the complete English gitmoji commit with `git cherry-pick -x`; the sole verifier applies it to the fixed batch, handles affected formatting and runs only the three affected suites. Preserve the original eight RED failures and record continuation separately. Do not repeat unrelated passing checks or the product build.

The documentation currency gate records this independent repair and its source boundaries. No production route, contract, state guard, theme token, layout or TODO evidence changes. Shared maintenance references remain Root-owned. The subsequent sole-verifier continuation executed all three affected files from the repaired Git archive: 35 groups passed and the eight original failures are closed. The original RED log remains intact. See [composed batch verification](HISTORY-EVENT-BATCH-VERIFICATION.md) for source-bound receipts and limits; native WebView/platform and later layout acceptance remain separate.
