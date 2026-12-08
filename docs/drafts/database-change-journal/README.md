# Database change journal draft

> Superseded: the journal is implemented (see docs/DATABASE-CHANGE-JOURNAL.md).
> The patches below stay as the historical recovery record for baseline
> 03ca6e13; production sources now live in src-tauri/src/vault/database_journal.rs
> and src/lib/components/DatabaseChangesDialog.svelte.

The current-database journal was unfinished: entry, group and database-setting
changes still need mutation wiring, persistence decisions and acceptance. The
backend and dialog snapshots below are recovery material; they are not enabled
in the application. TODO.md retains the feature.

## Recovery

Both patches use baseline 03ca6e13ce85485a8c2025e97d86110d0243a61f. Recover in an
isolated worktree at that revision, then apply the backend and layout patches:

```powershell
git worktree add --detach C:/Users/admin/.codex/worktrees/journal-recovery/SecPivot 03ca6e13ce85485a8c2025e97d86110d0243a61f
git -C C:/Users/admin/.codex/worktrees/journal-recovery/SecPivot apply --check <archive>/backend.patch <archive>/layout.patch
git -C C:/Users/admin/.codex/worktrees/journal-recovery/SecPivot apply <archive>/backend.patch <archive>/layout.patch
```

Replace <archive> with the absolute directory containing these patches.
Attach a recovery worktree to the chat before resuming work. Rebase and review
against current Main before integrating anything; these snapshots predate later
changes. No production file is restored by this archive commit.

| Patch                          | Snapshot                                 | Bytes | SHA-256                                                          |
| ------------------------------ | ---------------------------------------- | ----: | ---------------------------------------------------------------- |
| [backend.patch](backend.patch) | efddae7b14cf7dea45859e0f1450d8064cc95caa | 18905 | d40e90efd27e3d9816b94a545dd542a752a0b91ffb6b8e9e4f6dd11eefd27a4e |
| [layout.patch](layout.patch)   | 624c1f0ebe3a55caa6d98e9ae4083322149358d1 | 27410 | dd4dd74bb417ebe56d88244f1464ea7137c50dba6e0f7ddb554909520e142b6d |

The binary/full-index diffs include all tracked changes from their snapshots.
A temporary-index dry run reconstructs each original snapshot tree exactly;
the combined application is also checked. This proves recovery, not feature
correctness. Original Codex recovery refs remain available.
