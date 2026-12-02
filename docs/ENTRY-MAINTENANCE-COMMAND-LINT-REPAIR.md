# Entry and maintenance command lint repair

The retained 166–182 `clippy-uncovered.log` under
`.workbuddy/todo-verification/tag-quick-edit-166-182-gate-20261202-v1/`
reports an unused History import and five `too_many_arguments` failures.

The unused import is removed from `vault/serialize.rs`. The `set_entries_icon`,
`set_entries_color`, `set_entries_expiry`, `mutate_entry_tags` and
`maintain_database` command entry points each gain the existing repository's
function-local `#[allow(clippy::too_many_arguments)]` policy. Named IPC arguments
and injected Tauri dependencies remain explicit; command names, argument types,
result types and behavior are unchanged. There is no module-wide lint exemption.

The source baseline is frozen at
`70ee1c3ac6c39a0dcc7895e68956412592d16795`; the existing policy is present on
`commands/vault.rs::create_vault` and `commands/vault.rs::auto_type`.
The sole verifier owns the affected Clippy and assembled batch checks. No product
verification command was run for this implementation commit, and no TODO is
marked complete from these source edits.

Affected-v5 verification now passes; see `TAG-QUICK-EDIT-VERIFICATION.md`.
The original failure remains frozen. No broad TODO is checked.
