# Entry services held-acknowledgement fixture repair

## Frozen input and retained failure

This 2026-12-04 repair addresses the services fixture in the bounded 257–273
batch. The original gate archive is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-257-273-gate-20261203-v1`.

- Git baseline: `a10c1fb180af7019dc71f3728d493242dc485735`.
- Baseline tree: `a8e4d292355fdbf54ef4585344d340c1e60102f0`.
- `freeze.json` SHA-256:
  `bd10c76a50a807195909ddf0dfa19dd801c0424f5b162dd2e6a55ba3ec90fb12`.
- Original `verify.log` SHA-256:
  `35b707534fcabbb424f71898ec683d27139c2011de0e3cc867d1a0e0959315c9`.
- Frozen `tests/entry-batch-257-273-services.test.mjs`, 15,391 bytes, SHA-256:
  `446dc3fce2bd528bf9b7f10089b92fb265d0ad4ed118107ae8051614d2f42c1d`.

The new fixture was additional to the Git baseline. The verifier reported that
its worker waited indefinitely while the rest of the frontend suite completed.
Only that worker was retired; the original gate remains RED. The completed
frontend report retained 1,334 passes and 27 failures, comprising this worker
and 26 older fixture failures assigned separately. The original type, contract,
provenance and formatting stages and the single Vite build are retained by the
sole verifier; this repair performs no second product run.

Analysis uses the archive's complete frozen production files. Its vault service
contains the batch's additional source changes and differs from the bare Git
baseline. Continuation must use the recorded frozen dependency closure with
this fixture repair integrated.

| Source           | Frozen SHA-256                                                     |
| ---------------- | ------------------------------------------------------------------ |
| vault.ts         | `8283840eeca1f046a7c9dd66c3e51f85b6fbde31fd4ebf026a1c76f24ff905b0` |
| settings.ts      | `84c8caf4ce0f60c8ff893963855a6545d81b1f41c0b2dacfc144db6dfb88b6c0` |
| session-state.ts | `40c55f853fa89c7f4d3e41b724fa4cf21da23b4fd975543cf243986adb0f60d8` |

The bare baseline vault.ts SHA-256 is
`656fc10107b46f996bd682cd6496da6f1316caf338c72aced88366e8b9dd42b0`.
No production source is copied into or changed by this repair commit.

## Actual call ordering and deadlock

The original matrix sets delayConfig=true, starts an entry operation, holds
an offer/settings/native reply and awaits vault.open, refreshRemote or closeAll
before resolving the held reply. XML/KDBX settings/native ABA controls use the
same open-before-release sequence.

The complete frozen production paths execute these ordered steps:

| Entry point                                                     | Ordering before native completion                                                                     |
| --------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| open                                                            | topology queue → strict settings flush → open_vault → topology/session publication                    |
| closeAll                                                        | topology queue → strict settings flush → close_all_vaults → topology/epoch/cache retirement           |
| refreshRemote                                                   | capture session/epoch → strict settings flush → refresh_remote_vault → epoch replacement              |
| reorderEntries / moveEntriesToGroup / moveEntriesPreviousParent | capture source → offer → strict settings flush → mutation → guarded publication                       |
| exportText / exportKdbx                                         | capture source/scope/key → strict settings flush → export → guarded completion/owned-key cleanup      |
| setActiveSession                                                | existing cached session → serialized backend activation → epoch-checked commit → topology publication |

LatestPersistQueue shares one running drain. Its strict flush cannot complete
until the held set_config acknowledgement resolves. Consequently, awaiting a
second flush-dependent transition before releasing that acknowledgement creates
a cycle. The offer boundary can also hang: the transition's own settings write
is held while the fixture awaits the transition. Normal close/closeTab flushes
also wait for that drain and cannot solve this fixture ordering.

## Minimal fixture repair

For active/ABA controls, create the second synthetic session while configuration
replies are immediate, then return to the original session before starting the
operation. At the original offer/settings/mutation yield, use the complete
actual setActiveSession method to activate B and, for ABA, return to A. New
assertions confirm distinct session IDs and every published active ID. Both
switches increment the actual production topology revision; no epoch or state
is fabricated by the test.

For epoch and close controls, start the actual refreshRemote or closeAll method
before holding configuration replies. A separate synthetic native reply seam
holds refresh_remote_vault or close_all_vaults. Waiting for that exact pending
command proves the method has passed its preceding strict flush. The fixture
also checks set_config call order and that the original session remains active
and present; a held refresh reply must name that same session.

After preparation, enqueue a nonsecret same-value showDescriptions=true settings
snapshot so the entry operation still exercises an actual pending strict flush.
Enable delayConfig and reach the original selected yield. Release only the
transition's native reply and await its complete actual method. Remote replacement
changes the real session epoch while keeping A active. Close completes the real
closeAll retirement, emptying synthetic backend sessions and clearing the vault.
Then resolve the original offer/configuration/mutation reply and keep the
original rejection and no-late-revision assertions.

XML and KDBX exports similarly pre-create B and return to A before holding
settings. Their original settings/native yield then performs actual A→B→A.
All scope copies, caller key mutation, exact submitted output-key checks and
finally cleanup of only the owned key remain unchanged.

The original immediate close/refresh backend branches remain intact. Added
delayClose/delayRefresh branches alter synthetic completion timing only and
perform the original Map/active-state changes when released. Fixture setup
resets all delay flags and still calls actual closeAll/open. Production methods,
settings queue, source guards, returns, callbacks and cleanup are unmodified.

## Preservation and pending execution

The complete repaired fixture is supplied as a portable add-file commit because
the original acceptance fixture was absent from the Git baseline. It retains
all seven original test registrations and all 38 original assertion occurrences;
19 additional preparation/transition assertions bring the total to 57. The
three commands × three yields × five source changes matrix (45 cases) and two
exports × two yields matrix (four cases) retain their original selections and
refusal/publication requirements.

Static source comparison confirms waiting/begin/reply/settledStrict plus the
original success, no-op, invalid selection/settings refusal, malformed-result
and export success/refusal/output-cleanup control bodies are byte-identical.
The 100-turn refusal oracle and its unexpected stale native-operation rejection
and cleanup remain unchanged. This source comparison is not product execution.

Repaired fixture: 18,905 bytes, SHA-256
`2f8ee92369a9cbbd1973fa80e11848d1a56a63d06c99336df872d5d2ca81238f`.
The independent ignored patch is
`C:/Users/admin/.codex/worktrees/bitwarden-uri-worker-guard/SecPivot/.workbuddy/entry-services-held-ack-repair-20261204-v1.patch`,
SHA-256 `1e043aff614167852e4b9991b5387ef709b83683629b616e340dbf7a8d153725`.
Its matching receipt and `prepare-entry-services-held-ack-repair.py` record the
frozen bytes, preservation counts and full patch without executing the fixture.

The repair agent has run only static source/artifact checks. Product tests,
type checks, builds, formatters and Cargo commands remain owned by the sole
verifier, which continues only the affected file and unexecuted gate stages.
This repair is pending that execution. Original RED evidence remains retained;
no broad TODO is checked. Synthetic sessions/settings/IPC establish no real
vault, provider, credential, shared clipboard, OS input or native WebView claim.
The primary agent owns matching shared-reference integration. Later 274+
changes and the separately assigned old fixture repairs are outside this commit.
