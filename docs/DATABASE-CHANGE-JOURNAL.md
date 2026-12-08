# Database change journal

A global, names-only log of every change transaction in the current database, stored inside the encrypted KDBX and separate from per-entry history.

## Storage

- One batch per mutation, appended when the session marks itself dirty: in-place edits (every caller of `require_db_mut`) diff the live database against a pre-mutation snapshot; candidate publishers diff against the database they replace.
- Each batch is one JSON object under `Meta.CustomData` key `SecPivot.ChangeJournal.v1.<batchUuid>` with `version`, `batchId`, a fixed-width nine-digit UTC `time` (strictly increasing, so lexical order equals chronological order) and its records.
- Records: `id`, `batchId`, `time`, `objectType` (entry | group | database | icon), `objectId` (null for the database), a bounded unprotected `name` label, `action` (created | modified | moved | deleted | restored) and `changes` drawn from a fixed list of field _names_.
- Never recorded: passwords, protected values, notes, attachment bytes, custom-field values, OTP seeds. A protected title yields an empty label.

## Failure semantics

- An over-limit or unreadable journal never blocks an edit. The session remembers the failure and the next `save`, `save as`, master-key change or storage re-encrypt refuses with `DATABASE_CHANGE_LOG_LIMIT` / `DATABASE_CHANGE_LOG_INVALID`; the dirty edit stays in memory.
- Journal baselines reset on open/create/adopt, remote refresh/merge, file reload and close, so sessions and reopened databases never share state.
- A remote merge keeps the batches of both devices: `merge_databases` unions the journal keys of the remote copy into the merged database (equal keys keep the local copy; non-journal meta custom data is untouched). The reader orders the union by batch time.

## Reading

- Main-only async command `find_database_changes({sessionId, revision, requestId})` returns `{revision, records}` newest first through the shared advanced-search caller/cancel slot.
- `src/lib/utils/database-change-log.ts` admits the complete shape (UUIDs, fixed-width times, enum and change-kind whitelists, strict order, unique ids), copies known fields only and marks rows the current tree can locate.
- Toolbar overflow → _Database changes_ opens `DatabaseChangesDialog` (object/action/name filters, day groups, 100-row pages, locate entry/group). Locate reuses the history-event navigation guards.

## Verification

- `cargo test --lib database_journal`: names-only records for in-place and candidate mutations, encrypted save/reopen with retained deletion records, corrupt-journal save refusal that keeps the edit, per-database isolation, fixed-width timestamp ordering, two-device merge union with idempotent re-merge.
- `tests/database-change-log.test.mjs`: admission, locatable marking, no property leakage, whitelist parity.
- `tests/database-change-services.test.mjs`: IPC identity, invalid caller refusal, mismatched-result refusal, caller/active retirement.
- `tests/database-changes-layout.test.mjs`: pagination, filters, day groups, scroll ownership, locate admission.
