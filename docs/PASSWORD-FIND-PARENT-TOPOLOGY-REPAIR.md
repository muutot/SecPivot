# Password-report parent topology API repair

Source preparation dated 2026-12-04, based on Root
`8fc552d6d54ccc648d094ab9c8a480560d265179` in the isolated
`codex/password-find-parent-repair` worktree. Runtime acceptance and formatting
remain with the sole batch verifier. This repair executed no product script,
test, build, Cargo, compiler, formatter, transpiler or renderer. Validation here
consisted of static file/Git reads, complete source-block comparison and hashing.

## Retained original compile failures

The frozen 287-307 ordinary native test and lint stages both failed with E0599 at
the formatted `password_find_values.rs:257` call to `entry.parent_id()`.
`resolve` receives a raw `&keepass::db::Entry`; that type exposes `id()` but has
no public `parent_id()` method. The public parent API belongs to `EntryRef`.
The compile failures prevented execution of the ordinary library tests.

The original immutable logs under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-287-307-gate-20261204-v1/unexecuted-v1/`
remain RED. Their raw SHA-256 values were independently checked:

| Log           | SHA-256                                                            |
| ------------- | ------------------------------------------------------------------ |
| test-rust.log | `2050948fafde6094ef6903c819cdebb732737c9c984b19217b5284d3b73eb188` |
| lint-rust.log | `806608b77d41e0b1c17aa41857d538ae2c4b90e304c40da5e0b06af1a99c4683` |

## Complete production repair

After the existing GROUP/GROUP_PATH/GROUPPATH/GROUP_NOTES token admission, the
resolver now obtains the current immutable `EntryRef` from the same database
using the raw entry's actual `EntryId`, reads its recorded parent ID, and resolves
that exact group through the fallible `Database::group` API. A missing entry or
group returns the existing `QUICK_FIND_UNAVAILABLE` category. No root fallback,
guessed parent, parent-name search or mutation is introduced.

This keeps GROUP and GROUP_NOTES as exact raw parent strings, including empty
values. GROUP_PATH and legacy GROUPPATH keep the complete existing iterative
parent walk: raw dot/empty names, topmost-ancestor exclusion with the root-entry
exception, nil/cycle/missing rejection, count/output limits, and shared budget
checks all remain. Group strings still expand through the same current-entry
recursion stack and zeroizing output. The ordinary Deref path still has no
`passive_values` context; no caller, context type or ordinary placeholder behavior
changes. The lookup copies only an ID and borrows metadata; secret allocations,
environment/cache handling, text/conversion/regex budgets, cancellation, DTOs,
logging, persistence and vault-write behavior are unchanged.

## Locked API and preservation evidence

The committed Cargo configuration pins `keepass = "=0.13.22"` and patches it to
the existing read-only `vendor/keepass-0.13.22`. Complete actual declaration and
implementation blocks were inspected statically:

| Actual source block   | LF SHA-256                                                         |
| --------------------- | ------------------------------------------------------------------ |
| Raw Entry declaration | `3eb361c1cd35ec60e6f69709e30b88d6c6f672cc34dd0ef73bdadf4917f12b0d` |
| Raw Entry impl        | `aa6ea12ebaca02ee85384384c2a01507b91e4eb4638cbd586bb6a354d64ceed5` |
| EntryRef impl         | `f48de89895a17a83da40a49ba70b5ba9b922ff48d7f0e8490acabc2065912557` |
| EntryRef Deref        | `ded108c14906b21942164b54c7c4e77cb1bc9dc063fe1b7094f7b74ca4f429f7` |
| Database::entry       | `d08ec1f5f25ae2f197445c6612ffd12cea3a1ce9ae53e31b69c139fde087d619` |
| Database::group       | `40d3b62dc98e76a74ef974fe58b425a6a306c9040ec96138ad0e0450ec906d09` |
| Group impl            | `a19733113c33c5c2559d3522016f092c31f1b74330650dcff2edd00ff6e30883` |

`Database::entry(EntryId)` returns `Option<EntryRef<'_>>`; the reference's
`parent_id(&self) -> GroupId` returns its recorded parent. `Database::group`
returns `Option<GroupRef<'_>>`. Raw Entry's complete impl has no parent method.
EntryRef's complete Deref resolves its actual database entry/history path rather
than exposing wrapper-only methods on raw Entry. The repaired call uses the
current entry ID in the same immutable database; the existing fallible group
lookup retains damaged-topology refusal.

The only production delta is the parent lookup and its explanatory comment.
Inverting the actual Git patch in memory reconstructs the complete original
resolver file exactly after LF normalization. Original/inverse SHA-256:
`c4bda549aa628261f6a054ac7a1f09d874e07db87260f49a9379fa132ae74ba9`.
Prepared file SHA-256:
`b6cc657b5d1d920dab755e79edd2af5f1f504cc83968836d0dbbfa8df89c67e7`.
Every other resolver byte remains unchanged, including the full group walk.

The three vendor API files, Cargo manifest/lock and complete `quick_find.rs`
were compared against the exact base and remain unchanged. In particular,
`quick_find.rs` LF SHA-256 is
`9d4df3d4307f01bb7516199c1c817ee4c59c5ca0deb088fb71e598f8eb0630b7`.
No dependency or vendor source was changed, and no user vault, password, master
key, provider, shared clipboard or native input was accessed.

## Currency and verification handoff

The approved passive-value semantics in `docs/PASSWORD-FIND-PASSIVE-VALUES.md`
remain accurate. This independent document records the internal API correction
and retained compile failures. No schema, IPC/type contract, ownership boundary,
security invariant, shared reference or TODO changes. Root owns the final shared
documentation currency review; no TODO is checked.

Integrate the full production repair commit with `git cherry-pick -x`. The sole
verifier owns formatting, native compilation/lint and the previously unexecuted
library suite plus existing passive/group/REF/cancel and ordinary Deref
regressions. Record that continuation separately from the original RED stages;
the static evidence here is not runtime or whole-process memory acceptance.
