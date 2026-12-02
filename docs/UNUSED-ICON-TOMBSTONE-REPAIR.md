# Unused icon tombstone repair (verification pending)

Initial source evidence: the `UnusedIcons` loop in `vault/maintenance.rs`
removed custom icons without inserting their UUIDs into `Database.deleted_objects`.
The dependency's `CustomIconMut::remove` also writes no deletion record.

The nonempty branch now captures one UTC `Times::now()` value inside its private
candidate. Each successful removal records `id.uuid()` with that same timestamp.
The empty-result return precedes cloning, clock capture and deletion-map writes.
Existing tombstones for surviving objects remain unchanged.

The candidate still publishes with `include_icons = true`. The existing publisher
restores the complete original database, dirty/revision/time/cache and pending
reload on snapshot failure, so icon removal and deletion records roll back together.

Documentation currency gate: matching data-contract and security references
describe the candidate-only deletion records and retain pending verification.
Only static source review was performed; product tests, KDBX/merge/rollback
coverage, Clippy and formatting belong to the sole batch verifier. No TODO,
vendor source, fixture or frozen evidence is changed.
