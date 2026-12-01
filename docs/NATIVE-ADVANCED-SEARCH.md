# Native advanced search130–132 (bounded composite verified)

This batch adds Password scope, Search history and Expand field references
to the advanced-search dialog. Both switches default false in TypeScript and
Rust. Explicit password selection or either switch routes the applied query to
native matching; public-only queries keep their existing snapshot behavior.
This source is sealed separately from the frozen103–129 verification input.
See NATIVE-ADVANCED-SEARCH-VERIFICATION.md for evidence and open limits.

## Data and matching

`vault/advanced_search.rs` scans the loaded database read-only and returns only
`NativeAdvancedSearchResult { revision, entryIds }`. Protected standard/custom
values stay native; selected historical values are transient Zeroizing strings.
History bodies are borrowed, including bounded nested history, with no database
clone, attachment read, mutation, persistence, provider or clipboard access.
The automatic last-used profile contains finite field codes and switches only;
keyword/tag persistence still requires the existing explicit named-search action.

Password is an explicit concrete scope. Native all expands to the existing six
default scopes without passwords. Present standard values, non-reserved custom
values, visible field names, individual own/inherited tags, UUID and root-inclusive
newline group names/paths remain separate candidates. Explicit empty fields are
preserved. Each term may match a different current/history value; negative terms
must be absent across every selected version. OR matching or the complete term
predicate is inverted once. Expiration, favorite, quality and required own-tag
filters apply to the current entry and are not inverted. Blank keywords apply
only these filters. Invalid query, regex or resource/cancellation refusal returns
an error and is never inverted into a match.

The native scanner includes bin candidates so the existing page-selected subtree
remains the range authority. All entries excludes the bin; an explicitly selected
bin subtree can be searched when its effective searching setting permits it or
Ignore group search restrictions is applied. Collection resolves searching
inheritance over the whole actual root, preserving empty path segments.

`quick_find.rs::Dereferencer` is shared with separated database/state/cancellation
lifetimes. Its compile_entry method binds TITLE/UserName/Password/URL/Notes/S:
self placeholders to the actual historical body. REF targets always read current
database entries, including when referencing the historical entry's own UUID.
The existing bounded standard/custom/URL/REF subset retains unresolved/cyclic
literal text. Bin REF sources remain excluded. No active commands, OTP increments,
macro, date, environment or external process expansion is introduced.

## Admission and renderer ownership

`commands/advanced_search.rs` owns independent NativeAdvancedSearchState and a
main-only UUIDv4 request/cancel pair. Before queueing, the command captures the
active session ID, native lifetime/revision and active-end observer under the
active mutex. It refuses a parked, closing, stale or busy source. The worker
rechecks them before reading and after matching. CallerPermit remains on the
async caller; caller abort/drop sets its cancellation flag even while a blocking
worker still exists. Replacement/cancel and state retirement use Arc identity,
so dropping an older owner cannot remove the new owner's slot.

`services/advanced-search.ts` composes a separate QuickFindController instance.
Its identity serializes the complete normalized query, including scope arrays,
keyword/tag text and every switch, plus the existing session/epoch/revision and
generation ownership. It reuses debounce and finite busy/cancellation retries.
The page binds the exact snapshot/query object, view generation, active session
epoch, busy, reload and close boundaries. Invalid/pending/unsupported/stale IDs
produce an empty list, including before the next reactive effect. Filtered IDs
still intersect the selected subtree and any existing toolbar text filter.
The table receives combined pending state. Errors show fixed localized guidance.

## Limits and explicit differences

Queries allow4096 UTF-16 units,128 simple terms and no NUL. Individual values
allow64KiB. The shared budget limits total processed bytes to64MiB, steps to2M,
elapsed matching to2s, group/history depth to64, field expansion depth to32 and
current entries to100000. Regex uses bounded Rust regex syntax and its100000-byte
compiled-size limit; unsupported lookaround/backreferences fail with a fixed
error. These are operation bounds, not total heap, constant-time or full-process
memory erasure guarantees; regex/framework/JS temporaries are not claimed wiped.

Pinned local KeePassLib/PwGroup.Search.cs::SrsmSearch/SrsmIsMatch independently
searches protected strings and history for each AND/negative term. SecPivot's
native implementation follows that candidate shape but uses Rust Unicode lower
and regex semantics, its existing partial resolver, excludes internal metadata,
and retains current containing-group context for historical group fields/tags.
Historical previous-parent semantics, complete SprEngine/.NET regex/collation,
dynamic linked-alias interpretation and real WebView/platform interoperability
remain explicit gaps. Stored linked custom values are searched literally.
Tag storage still has the existing delimiter round-trip limitations; search-copy
normalization does not repair lost stored boundaries.

The browser preview hides Password scope, disables history/expansion and refuses
to apply an unsupported loaded profile. Its matcher also returns false for all
native extensions, including inverted and blank queries, rather than searching
masked placeholders. Reset restores defaults locally; Apply/Save/Load/Cancel
carry both switches through the existing query/last-used/profile boundaries.

## Presentation and verification handoff

The dialog adds no CSS, spacing, palette, font or token. It reuses the compact
RadioGroup, wrapping toggle buttons, settings-note and footer Button; the native
note explains protected values, indirect passwords and regex/history limits.
The native-app Select all action now includes eleven concrete scopes, including
Password; the public-only preview still selects ten. Default remains six.

The130–138 composite exercises native domain, current/history cross-version
terms, protected values, finite scopes, references, budgets, cancellation and
complete command owner abort/queue/ABA. Config reload, genuine controller/page/
filter, actual dialog/menu and public Quick Find regressions pass. Nested-history
depth65 is not exercised because the published History factory flattens bodies.
See NATIVE-ADVANCED-SEARCH-VERIFICATION.md for retained failures and exact limits.
