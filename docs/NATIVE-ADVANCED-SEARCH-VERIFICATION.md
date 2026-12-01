# Native advanced search130–138 verification

The bounded native password/history/reference search, invalid-input refusal and
named-profile editing/menu/presentation batch has composite verification evidence.
One full `npm run verify` remains red; the failed original attempts and affected
continuation are retained separately. No second full gate was run and no broad
TODO was checked. Later139–150 development is outside this frozen source.

The final coverage is1077 distinct frontend tests,1418 native harness passes
(1416 fully exercised non-provider tests, two credential opt-out invocations),
three ignored native tests, two source-matched Android ACL tests, seven complete
command fixture groups and24 actual-component scenes with48 PNGs. All28 final
canonical stages have current or source-matched passing evidence, including the
new `test:native-advanced-search` stage. Binary/doc targets contain zero tests.

## Frozen source and retained attempts

The candidate is `codex/native-advanced-search-verification` at baseline
`f463b8a674497e13491abc00eea690b48c62a91d`. Artifacts are under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification`.

| Artifact                                                                        | SHA-256                                                            |
| ------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `native-advanced-search-130-138-final-gate-20261202-v1/freeze.json`             | `a7eb2420ff6c9526b8fce05da87f4e3a46888a1d1bca3442311395345ec7282a` |
| `native-advanced-search-130-138-affected-20261202-v1/freeze.json`               | `8fbd9aea082e331c050e1978fe7cd9f870caa891a9be392fd97a6870bf781a3f` |
| `native-advanced-search-130-138-affected-20261202-v2/freeze.json`               | `a02c4844dbe42d5856e3efecfd90d1a3678025c72839bb8581674a46ab35e636` |
| `native-advanced-search-130-138-final-gate-20261202-v1/composite-coverage.json` | `afe5c080194b8f0e49d48d2e33868f92d4ba25ae86a98b53046d95e4778183d0` |
| Initial `verify.log`                                                            | `7d10e41637ad1090d619a49c448bb62c99eeb0a68c296c4786a4443d90412289` |
| Original `rust-uncovered.log`                                                   | `6c721db7baee197d4ac1d6f8539a23839f10f5525efa960c433334e6b4cac2b7` |

The original1009-file archive passed provenance, format, types, contract and build,
then stopped with1054/1071 frontend tests passing. Its17 failures used obsolete
password selection/regex inversion/name-save expectations or omitted actual
native-search/dialog/toolbar bindings. The native continuation passed1415 tests
and failed two old config/history-fixture assertions; three tests were ignored.
These are preserved failures, not silently replaced successes.

Affected-v1 fixed test intent/bindings and added real config/dialog/page/command
coverage. Rust advanced-search13, values-command15, window-search11, both options
selectors, Clippy and format passed. Its frontend61 entries had two failures:
an incorrect unbalanced-quote assumption and a TS strip-only load failure that
replaced three page tests with one failed file entry. Its command6/7 result
exposed a fixture abort/disposal race. Affected-v2 uses the actual129-term invalid
input, transpiles both complete real controllers and awaits caller cancellation
before releasing the queued worker. Its frontend35, command7 and full format
checks pass. Other five affected frontend files retain28 unchanged-source v1
successes, giving63 final affected tests plus1014 retained original successes.
Native coverage retains1405 original passes and replaces the affected12 entries
with13 final passes, giving1418 harness passes.

## Exercised behavior and boundaries

`vault/advanced_search_tests.rs` uses disposable real KDBX sessions for protected
standard/custom values, current/history cross-version positive and negative terms,
finite/all/empty scopes, blank/invalid/inverted queries, current-only filters,
read-only standard/S:/URL/REF expansion, budgets and cancellation. The corrected
history fixture observes that the published `History::from_entries` factory
flattens nested bodies, and tests a real reference-expansion depth refusal. It
does **not** exercise the nested-history depth65 guard. No database mutation,
attachment read, user vault, provider or shared clipboard is involved.

`scripts/test-native-advanced-search.mjs` injects the entire actual command module,
changing only Tauri command attributes/API roots. Real Tokio workers, queues,
abort and caller permits exercise main/UUID admission, state Arc replacement/ABA,
busy/stale/closing refusal, running/queued cancellation, revision/lifetime/active
away-back guards, post-match refusal, panic cleanup and IDs-only success. Vault,
watcher, native window and IPC boundaries are synthetic seams; this is command
ownership evidence and does not measure production queue/CPU behavior.

Frontend tests execute complete actual Quick Find/native controllers, current
page context/ID accessors and the compiled full filter. They cover view/query/
epoch/source ownership, selected subtree/toolbar text/search inheritance, and
pending/error/unsupported/replaced/late replies. Dialog/settings tests exercise
copied password/history/reference profiles, exact save replacement without Apply,
reload, invalid/browser refusal and automatic omission of keyword/tag text.

The24 Chrome scenes compile frozen Layout/settings/bootstrap/dialog/radio/menu/
viewport components with synthetic config/IPC: light/dark/custom, English/Chinese,
1280/320px, native/browser. They exercise Load/Save/Apply/Cancel, natural display
ordering with unchanged stored order, invalid/unsupported disabled actions,
keyboard cascade opening,120-unit unbroken labels and exact JSON action identity.
Representative dark English native and light Chinese browser320px dialog/menu
PNGs were visually inspected. Tall dialogs use scrolling; a viewport screenshot
does not show every control. The initial missing generated-config and menu
hover/click preparation failures remain in separate UI receipts. This is actual
component rendering, not a native WebView or full native page-menu dispatch.

## Source-matched reuse and remaining gaps

The composite validates frozen bytes and every referenced evidence hash. Passed
specialist stages from103–129 are reused only after comparing complete script,
fixture, native source, committed lock and vendor dependency closures. Values,
window-search, options and Clippy were rerun where supporting bytes changed.
Android ACL reuse includes byte-identical actual capability/locked dependencies
and generated manifests; unchanged generation inputs are recorded too.

The immutable official DLL/source/executable vectors remain intact, and the final
actual public helper re-executes68 search cases and15 unique parser vectors in
affected-v2:57 agreements and11 explicit differences. This does not constitute a
new native protected/history/.NET/SprEngine oracle. Default credential opt-out
invocations are not provider coverage.

Actual desktop/WebView/OS/input/clipboard/provider behavior, complete .NET regex
and collation/SprEngine, historical previous-parent context, dynamic linked
aliases, nested-history depth, production CPU/queue pressure, existing KDBX tag
delimiter/trim round-trip and complete process-memory erasure remain open.
Verification preserves the existing compact controls and semantic theme tokens.
