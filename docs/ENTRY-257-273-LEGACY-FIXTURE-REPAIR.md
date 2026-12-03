# Entry 257–273 legacy frontend fixture repair

This is a preparation record for five existing frontend fixtures. It does not
replace the original failed full gate or claim a passing continuation.

## Frozen failure evidence

The sole verifier used base `a10c1fb180af7019dc71f3728d493242dc485735` and tree
`a8e4d292355fdbf54ef4585344d340c1e60102f0`. The formatted immutable source and
original artifacts remain under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-257-273-gate-20261203-v1/`.
The original source is read-only during this repair.

- `freeze.json` SHA-256:
  `bd10c76a50a807195909ddf0dfa19dd801c0424f5b162dd2e6a55ba3ec90fb12`.
- Original `verify.log` SHA-256:
  `35b707534fcabbb424f71898ec683d27139c2011de0e3cc867d1a0e0959315c9`.
- Original frontend stage: 1,334 passing and 27 failed test groups. Of those,
  26 failures belong to the five legacy fixtures below. The separate new
  services fixture worker failure belongs to another repair agent.

| Fixture                         | Original failed groups |
| ------------------------------- | ---------------------: |
| `escape-action.test.mjs`        |                      6 |
| `group-batch-menu.test.mjs`     |                      3 |
| `group-menu-ownership.test.mjs` |                     12 |
| `io-export.test.mjs`            |                      4 |
| `menu-keyboard.test.mjs`        |                      1 |

The XML obsolete-picker case also emitted an unhandled rejection after its
missing first picker call. That original failure and asynchronous-activity
trace remain in `verify.log`; they are not replaced by this static analysis.

## Repair boundaries

Escape and keyboard fixtures initialize both newly referenced command surfaces:
`pendingEntryPreviousParentTarget` and `entryMoveGroupDraft`. Existing loops
also exercise their ownership, so idle drafts must suppress actions and
dismissed surfaces must release them. Existing assertions and production
function extraction remain intact.

The group batch fixture extracts complete `canOpenGroupExport` and
`canOpenRootExport` functions. Its contexts provide desktop/mobile inputs,
an absent export callback and the exact captured export root. An additional
source-replacement control rejects search dispatch when that captured root
changes.

The ownership fixture extracts those same complete admission helpers and the
actual `exportMenuItems` / `rootExportMenuItems` derived initializers. It keeps
the existing source-bound context identity cache, complete menu/hold effects,
owner store, long-press tracker, dispatch bodies and assertions. Node export-root
replacement controls cover both action dispatch and pending-hold retirement.
Export callbacks remain absent in the original non-export scenarios; no export
admission predicate is replaced with a constant.

The I/O fixture extracts the complete `groupExportSourceCurrent` function with
the existing complete XML entry, draft, confirmation and picker bodies. Database
XML cases call the handler without arguments, matching the Page's two literal
export actions. Other export and attachment cases retain their filename
argument. New Android and desktop event-shaped argument controls assert zero
IPC, no XML draft and no feedback. The primary agent separately inspected Page
call sites and found explicit captured-source group calls and no direct event
binding to `handleExportXml`.

No production source, assertion expectation, native input, provider, credential,
shared service fixture or immutable acceptance artifact is changed. The repair
uses only synthetic vault setup already owned by these fixtures.

## Continuation and documentation gate

On 2026-12-04, only static source/dependency and diff review plus Git whitespace
checks were performed by the repair agent. No test, product check, build,
formatter or renderer ran here. The sole verifier will cherry-pick this logical
repair commit and continue only affected checks and their required unexecuted
dependencies. The original full verify remains failed and the sole product
build remains the original build; no replacement full gate is requested.

The staged documentation currency gate found no production contract or stable
workflow change. Existing maintenance references already require complete
production-body closures and preservation of original failures. This standalone
record documents the new fixture-specific dependencies; shared references and
broad TODO completion are not modified by this repair.
