# Historical worktree recovery

Ten inactive development worktrees contained uncommitted changes from earlier
batches. Each now has a complete archive commit and a clean working directory.
All affected file bytes, including formerly untracked source and tests, were
compared with their staged Git blobs before committing. No historical source
is replayed over the current application.

These are development snapshots, not newly accepted feature commits. Their
original TODOs and references are preserved for recovery only. Current Main
contains the later implementation and acceptance history; byte identity is
reported only where directly established in [manifest.json](manifest.json).
Unmatched historical file versions remain recoverable and are not asserted
to be equivalent to the current implementation.

## Restore a snapshot

Read the base and snapshot hashes in the table or manifest. Create an isolated
worktree at the base, check and apply its complete patch, and attach that
worktree to the chat before resuming development. Alternatively, check out the
archive branch directly. Review against current Main before integrating code.

```powershell
git worktree add --detach C:/Users/admin/.codex/worktrees/historical-recovery/SecPivot <base>
git -C C:/Users/admin/.codex/worktrees/historical-recovery/SecPivot apply --check <archive>/<name>.patch
git -C C:/Users/admin/.codex/worktrees/historical-recovery/SecPivot apply <archive>/<name>.patch
```

Replace placeholders with the chosen row and absolute archive directory.
Each patch is a binary/full-index diff; temporary-index recovery reproduces
the original snapshot tree exactly. Original files and branches remain on disk.
Existing historical whitespace in quick-find-private is deliberately preserved.

| Worktree / patch                                             | Snapshot                                 | Files | Patch bytes |
| ------------------------------------------------------------ | ---------------------------------------- | ----: | ----------: |
| [batch-options-integration](batch-options-integration.patch) | 22da697f6986008fc899e564a91dd1affa7bc2af |    87 |      435232 |
| [entry-list-layout](entry-list-layout.patch)                 | 4f0617486e47aea6a4ba62826ad69370fe6a16a5 |    16 |       32452 |
| [entry-menu-hotkey](entry-menu-hotkey.patch)                 | c454e6e2b298343bda3e00a474d418a2e775cbe4 |    20 |       60695 |
| [keepass-otp-fields](keepass-otp-fields.patch)               | 897b8377d7acc05b65302448fc85f56ecfce4f67 |    37 |      109440 |
| [quick-find-private](quick-find-private.patch)               | 1481646bea37bab454ed1cedf0de5bee4b535966 |    27 |       66253 |
| [save-close-options](save-close-options.patch)               | 4d0b5ace08ed36155d17f6cb616e977d15ba3ca0 |    19 |       27763 |
| [text-preview-options](text-preview-options.patch)           | 9dd24aa33b62cccd373ab4c25a949df42f85afb0 |    18 |       33042 |
| [tree-list-grouping](tree-list-grouping.patch)               | 7dd1873ce689165af417980264e474a6abdc3825 |    17 |       35577 |
| [window-search-options](window-search-options.patch)         | 8f45def51659f130c8d7cb4bd74b0488710d442c |    44 |      163216 |
| [workspace-lock-events](workspace-lock-events.patch)         | 07c1f5c454461707395bca40e57c00511d11d5bc |    23 |       50258 |

The historical entry-257-273 verifier retains its two untracked repair notes
in place because it is sealed evidence. Their exact copies and hashes are
stored in the verification-notes directory and evidence manifest; the source
snapshot is not changed.

Documentation currency: this commit archives existing bytes without adding
runtime modules, commands, schemas or visual patterns. Current references are
authoritative; historical reference copies inside patches are recovery data.
