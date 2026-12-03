# Export activity guard (259 development, unverified)

This correction is based on static inspection of Root commit
`42692d13a7c59600652f3813447db345a32f4682`. No actual export ABA failure or
passing export execution has been recorded for this correction. It belongs to
the later 257–259 batch and is excluded from frozen 245–256 acceptance.

## Service admission

`vault.exportText` and `vault.exportKdbx` previously required the captured
session content epoch, active session ID and optional caller callback. A
completed A→B→A tab transition can restore the same ID without replacing that
session's content epoch; a still-true callback cannot independently detect it.

Both methods now capture the existing `topologyRevision` before their first
await and require equality in their existing `admitted` predicate. The existing
successful registry-transition increments supply this generation. Admission
still runs initially, after strict `appSettings.flush(true)` before export IPC,
and after the native result before returning it. A changed generation follows
the existing `EXPORT_CANCELLED` path. No other service function is changed.

## Preserved boundaries

Text export retains its command/kind validation, XML-only scope admission,
pre-await scope copy, copied entry UUID array and HTML password flag. KDBX export
retains its desktop admission, scope copy, separate copied output key and
`finally` cleanup of `outputKey.password`, `outputKey.keyfile` and the reference.
Both retain explicit source session addressing, strict settings persistence,
all original caller checks and the unchanged `{ postActionFailed: boolean }`
return contract.

No Page, group component, export dialog, command, native worker or credential
policy is changed. Renderer refusal after a native result cannot retract file
I/O that has already started. Existing native source/lifetime/revision,
caller/active-end and output ownership controls remain separate requirements.

## Evidence boundary

This repair agent inspected the exact source and related existing export
fixtures, but ran no product tests, checks, builds or formatters. Static diff
review is implementation evidence only. The designated verifier owns the later
unified batch, including direct service ABA controls during settings flush and
native replies, scope/key copying and cleanup, and existing export regressions.
Earlier reorder or export receipts do not verify this changed export admission.
No TODO is checked; runtime, platform and process-memory limits remain open.
