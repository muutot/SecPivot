# Frontend runner Windows launch repair (prepared, unverified)

This independent runner unit starts from exact formatted source
`1e51bfcb3a9fc4092046cce58bf93fb0d4283d69`. The sole full verification passed
its first seven canonical stages, including the sole product build, then stopped
after `test:frontend: running 217 test files`. No frontend test groups executed.

Original evidence is retained under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-toolbar-language-view-gate-20261204-v1/`:

- `verify.log`, SHA-256
  `86f07a0a20ded9b41b040bf08bf785fb7c0c94dd7ff265f0a168e0acf68efe90`.
- `freeze.json`, SHA-256
  `dba4f8bda95b7ef9e34e51d107943d03a3f8a2c82206708c58c8d22e9d8d352a`.
- `frontend-launch-diagnostic.json` records 217 discovered files, absolute
  arguments of 34,595 characters and relative arguments of 7,428 characters.
  Its Windows command-line bound is 32,767 characters. This is a recorded
  launch diagnosis, not a frontend suite result.

`scripts/run-frontend-tests.mjs` keeps the existing full recursive discovery,
entry-name sorting, exact suffix, unreadable/empty/truncated refusal and minimum
20-file floor. Every discovered absolute filename is projected with
`relative(ROOT, file)` for the child argv. The unchanged `cwd: ROOT` resolves
each argument to the same file in the same order. `process.execPath`, the single
`--test` invocation, inherited stdio and child exit status remain. No shell,
glob, test filtering, batching, concurrency override or product change is added.
An actual `spawnSync.error` now reports its code/name and message and exits 1
instead of being hidden by the nullable status fallback.

`tests/frontend-test-runner.test.mjs` prepares six groups against the complete
actual CLI source. Only its unique static imports and import.meta URL receive
explicit filesystem/process observations. No discovery or invocation body is
reimplemented. The fake child process records argv and never launches another
frontend suite. Windows and POSIX paths, a 217-file long-root witness, complete
set/order/literal names, recursive ordering, suffix exclusions, unreadable and
small discovery, startup diagnostics and child statuses are covered. Adding this
fixture increases discovery by one; no original frozen test file is removed.

The development agent reads evidence/source and reviews the owned diff with
`git diff --check`. It does not execute the runner, fixture, parser/compiler,
formatter, build, Cargo or any product check. Root integrates the complete commit
with `git cherry-pick -x`. The sole verifier owns runner/format acceptance and the
previously unexecuted frontend/canonical continuation on assembled sources. The
original RED and sole build remain; no second full verify or build is required
for this runner-only repair. No TODO is checked from preparation.

Documentation currency gate: existing skill/reference guidance about full
verification and guarded discovery stays accurate. This document records the
local Windows argv pitfall, exact scope and evidence limits; Root owns its
assembled maintenance-reference update.
