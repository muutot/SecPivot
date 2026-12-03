# Reorder service activity identity repair

This independent production correction starts from frozen baseline
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b` and changes only the
admission closure in `src/lib/services/vault.ts::reorderGroup`, plus its
documentation and matching references. Later duplicate/sort/previous-parent
services are excluded from frozen 240–244 acceptance.

The service originally captured session ID and content epoch, then required
the current active ID and optional page callback at each boundary. An active
A-to-B-to-A transition preserves the original session's epoch, so those service
checks alone admitted the old action when the caller's guard remained true.

The original affected frontend suite hung in the real reorder service fixture.
Its immutable `remaining-v1/test-frontend.log` SHA-256 is
`582d49dabe06a9090e28d148616e044925571eae1eb2c2ef3dec2d3a6f53baab`;
the frozen affected-v2 archive separately retains the exact owned termination.
GROUP-REORDER-SERVICE-SETTLEMENT-REPAIR.md describes the independent bounded
fixture correction, which explicitly fails and releases forbidden mutation IPC.
The designated verifier executed that diagnostic against the immutable original
service and bounded fixture. It failed once with
`Unexpected stale-source mutation: offeraba`. Its log SHA-256 is
`dadbe60e4e7c036864d1ca1709710c56830c78f480557bc5dcffe0583f20e136`
and diagnostic freeze SHA-256 is
`951155428b4c4bbd06ee86448b6da40e5260be8b0fad7cf43e2e987fb0668e71`.
Artifacts remain in
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/group-transform-reorder-240-244-aba-diagnostic-20261203-v1`.
The repaired service's affected continuation is still pending; no passing
result is claimed here.

The existing `topologyRevision` advances after successful native registry
transitions, including open/create/close/switch. `reorderGroup` now captures
that generation before its first await and requires exact equality in its
existing `admitted()` closure. This independently invalidates A-to-B-to-A
before mutation or publication, without relying on a page callback. It
conservatively refuses any completed topology change during the operation.
No new global state, lifecycle mutation, DTO, IPC argument or setting is added.

Session ID/epoch, active ID, caller callback, offer/lifetime token, strict
configuration flush, native0/1 result and exact revision checks remain intact.
The existing closure still executes initially and after offer, flush and
mutation completion. Browser planning/mover behavior and native command/body
are unchanged. The page's separate raw store and proxy-root guards remain.

The repair agent performs source/diff review and commits only. Product checks,
builds, Cargo, UI and formatters remain with the sole verifier. No original
source/log is overwritten, no TODO is checked and no acceptance is claimed.
