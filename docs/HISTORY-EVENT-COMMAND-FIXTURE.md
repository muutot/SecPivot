# History Events complete-command fixture preparation

This is development for the newly added `find_history_events` command, not a repair supported by an executed failure. The source worktree starts at `fff74f98e44a9c97b561c829b15a1a247a87a97b`; the production command was added by `ee1220550b0fe3888c9a12be2e97f448455beed6`. Root integrates the fixture commit with `git cherry-pick -x`, and the sole verifier accepts the final assembled batch.

## Actual source admission

`scripts/test-native-advanced-search.mjs` requires exactly these eight annotated command identities in source order, including cancellation:

1. `validate_advanced_search_query`
2. `advanced_search_entries`
3. `find_expiry_entries`
4. `find_duplicate_passwords`
5. `find_password_quality`
6. `find_similar_passwords`
7. `find_history_events`
8. `cancel_advanced_search`

Unknown, missing and duplicate identities fail the exact array comparison; unmatched command annotations also fail the independent annotation-count assertion. Similarity is now required by the complete current command list. Its existing feature/dependency plumbing remains unchanged.

The runner still injects the entire actual `src-tauri/src/commands/advanced_search.rs` module, adapting only Tauri attributes and API roots. Function replacements preserve literal source bytes. There is no abbreviated command, partial-module acceptance, production guard stub or first-match fallback. The existing unique-declaration helper now also includes each complete actual serde declaration from `src-tauri/src/vault/history_event_find.rs`: `HistoryEventFindResult`, `HistoryEventFindEvent` and `HistoryEventChange`.

The new synthetic `VaultSession::find_history_events` seam first uses the unchanged `native_advanced_search` observation worker, then creates a complete names-only response. It includes two current entry identities, chronological ordinals, exact nine-digit UTC timestamps, creation cues and added/modified/removed change metadata. No password, attachment body or provider data is constructed. This seam does not execute the actual vault history comparison algorithm; native domain/KDBX tests own that evidence.

## Preserved and added oracles

Static inspection confirms that all 25 original test declarations retain their entire attribute/signature/body bytes, and all 121 original assertion source lines remain in order. The existing `Observation` construction, three-second worker/channel budgets, native-search worker body, active-end/session/watch boundaries and Tauri window/state seams remain unchanged. Current source declares 30 groups and 158 assertion source lines. These are preparation counts, not executed coverage.

Appending `Report::History` extends seven unchanged report-test bodies to the new command: complete actual DTO serialization and owner release; main-window/UUID admission; busy/revision/closing/active admission; running caller abort and explicit cancellation; queued revision/lifetime/away-back/busy/abort controls; fixed error mapping and worker panic; and cross-report caller replacement. Caller abort still awaits real cancellation before releasing the queued blocker.

Five independent groups add 25 bounded combinations:

- Two wrong requested session IDs and missing active identity refuse before the worker (three combinations).
- Running active away-back and closing cancel the complete response, even though the synthetic domain returns success (two combinations).
- Queued matching cancellation, unrelated cancellation, closing, missing active identity and independently changed active ID observe exact refusal or complete successful metadata (five combinations).
- History Events replaces, and is replaced by, each actual advanced-search, expiry, duplicate, quality, similarity-pair and similarity-cluster call using the same textual request ID (12 combinations). Old and current cancellation Arcs differ; old caller disposal must preserve the current Arc and exactly one domain call.
- Actual History Events limit, missing-date and unavailable categories survive safe error mapping and release ownership (three combinations).

The real production caller permit, UUID admission, captured origin/watch, worker `try_lock`, cancellation closure, post-work refusal and join-error mapping execute when the fixture is eventually run. None is substituted by the new metadata seam.

## Static preservation record

Complete inverse reconstruction of the actual Git patch recovers both original files exactly. The declaration helper, expiry implementation extraction, committed private Cargo-lock copy, pinned dependencies, serial offline Cargo invocation and validated disposable cleanup remain unchanged. Static data inspection of the exact command list rejects an unknown addition and each missing/duplicate identity without executing the runner.

LF-normalized SHA-256 values captured before production formatting or execution:

| Source                                               | SHA-256                                                            |
| ---------------------------------------------------- | ------------------------------------------------------------------ |
| Original runner                                      | `c66f4ea96543d10231961e108597c42ca02d00a08355c1a5240f3ce708b07f4b` |
| Original Rust fixture                                | `6d86dc026ee75de823dbcca4125a420194d998b7c01cc3445040f5d5e56a9ae7` |
| Complete actual command module                       | `dc0763fcfee0856a2e116a0877051256a86292ce70971874964fc5508f840bfe` |
| Complete module after permitted Tauri adaptation     | `c00fa78a8fa5b92b06f60f66913d271fe269f15230425f48e698cf04332da893` |
| Actual History Events source file                    | `913248ad8a1671fe0560d70bce13e3c05a311f69664ba21a4414841ff85743d8` |
| Complete actual `HistoryEventFindResult` declaration | `2e64487ec611905624e139c1db84add8d04ca62f8ce5540024af55a3f1fbce52` |
| Complete actual `HistoryEventFindEvent` declaration  | `d99be4573a1080167ea7cbef156b769a3beb67d86cbbd7d4a0477f78f8ee0864` |
| Complete actual `HistoryEventChange` declaration     | `db66064d87771787fe67c2460c83defcc79f196d2c55c6c43ba8d1f4188c16cf` |

The command module and History Events source matched Root's current Main bytes during this review. The runner always reads the final assembled current source; historical hashes are provenance, not a source override.

## Verification handoff and documentation currency

No product check, test, build, Cargo execution, formatter, source parser/transpiler or renderer was run by this development agent. Only builtin file/Git/hash/text inspection and `git diff --check` are authorized here. The sole verifier must run the complete command fixture with the final eight-command source, handle batch formatting and preserve any original failure and affected continuation. No acceptance or broad TODO completion is claimed.

This commit owns only the runner, Rust fixture and this independent document. Root owns shared maintenance references and their current eight-command routing/count update. Production contracts, guard bodies, UI, theme tokens and shared TODO evidence remain untouched by this unit. Actual native WebView/IPC, production queue behavior, vault history comparison, KDBX semantics, platform/client parity and whole-process erasure remain separate evidence boundaries.
