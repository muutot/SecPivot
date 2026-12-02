# Custom icon history reverse index repair

The 166–182 frozen baseline is
`70ee1c3ac6c39a0dcc7895e68956412592d16795`. Its retained
`rust-uncovered.log` under
`.workbuddy/todo-verification/tag-quick-edit-166-182-gate-20261202-v1/`
has SHA-256 `7f8f6a826657f9614457eb03c8edb6cfa1d32d3f52a628ad044da007cb8a2f8b`.
One failing native oracle observes zero historical custom-icon owners after
changing the current entry to a built-in icon, despite the stored prior version
still retaining that custom icon.

EntryTrack already calls the owned `reindex_entry_attachments` helper after its
snapshot is inserted. That helper now also clears only the addressed EntryId's
custom-icon reverse references and reconstructs current and direct historical
owners with the actual snapshot indices. Existing `reindex_attachment_history`
calls after age/count/size retention, selected history deletion and bulk clearing
therefore remove obsolete references and reindex survivors. The bulk
`rebuild_attachment_references` method performs the same reconstruction for all
entry owners. No new API or first-party mutation behavior is introduced.

Other entries, group owners, icon metadata/data and unreferenced pool objects
remain intact. Reindexing uses IDs and indices without copying secret fields or
icon payloads; attachment leases and collection rules are unchanged. The model
represents direct historical owners by `(EntryId, Some(index))`; this repair does
not introduce a nested-history path representation.

Only already-owned vendor `src/db/types/entry.rs` and `src/db/types/mod.rs`
sections change. Their documented patch sections and reviewed hashes are updated
against the retained original crates.io package; all other upstream bytes stay
unchanged. The sole verifier preserves its test additions while assembling the
final patch and provenance bytes. No product tests, formatting or builds were
run in this repair checkout, and no TODO is checked.

Affected evidence must cover custom-to-built-in tracking, additional color/tag
snapshots shifting owners, zero-day retention preserving a future custom-icon
version at its new index, current-only enumeration excluding historical owners,
and KDBX save/reopen preserving icon bytes and historical ownership. Three
separate original failures concern factory-admitted history comparison oracles;
the sole verifier owns those fixture repairs and must preserve their assertions.

Affected-v5 verification now passes; see `TAG-QUICK-EDIT-VERIFICATION.md`.
The original failure remains frozen. No broad TODO is checked.
