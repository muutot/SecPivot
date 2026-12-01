# Encrypted KDBX export88–90 composite verification

The sole verification agent completed the88–90 combined gate on December1, 2026. The initial source at `f1a3f7079b4c1e8e822f315f65ba39c8f39fdc78`
contains964 frozen files. Four files changed after the initial checks: TODO
line endings, the export-menu fixture, two borrowed-slice expressions in the
native command, and the native fixture's borrowed slices/Windows privilege
classification. The other960 supporting files retain identical bytes.

One full verify was attempted. Its original failures remain recorded; uncovered
continuation and affected checks provide combined coverage. This is not one
green full verify.

## Executed coverage

- Frontend:977 unchanged successes and15 repaired menu-file checks cover992
  current tests. All20 new encrypted-export groups passed. The menu fixture
  checks all four export IDs, uniqueness and omitted/false/true KDBX capability.
- Native library:1369 unchanged successes,12 affected encrypted-export checks
  and the original executable's isolated Bitwarden oracle cover1382 ordinary
  tests. Two ordinary ignored tests are not executed coverage. The explicit
  synthetic encrypted-output emitter separately passed once. ACL2 passed;
  bin/doc phases completed with0 tests.
- Complete-production options fixture:38 Windows-selector and30 other-selector
  groups passed. Nine new groups execute the complete encrypted command and
  guarded password bodies with observed owned payloads. Destination/storage,
  config, application and keyfile I/O remain synthetic seams. Refusal before
  acquisition observes0 keyfile reads/drops; cancellation, panic and later
  failure observe acquired-buffer clearing. Credentials drop before post actions.
- Pinned KeePassLib2.59:32 emitted KDBX copies reopened with correct credentials,
  refused wrong keys and matched selected scope/resources. Session, password,
  keyfile and composite keys were exercised. Complete unchanged official private
  helpers were used; the retained source archive is not a nested Git checkout.
- Actual EncryptedExportDialog/DatabaseSettingsPanel previews:26 combinations
  passed across three themes, two languages and1280/320px, including unsupported
  browser/mobile settings. Three representative screenshots were reviewed.
  Passwords remain masked and the narrow layout has no horizontal overflow.
- Formatting, types, contracts, build, patch gates, specialized fixtures and
  all-target Clippy passed through unchanged-source reuse or affected checks.
  Every one of the27 canonical gate phases has combined coverage.

The first mounted UI oracle read DOM inputs synchronously before Svelte's flush.
Its failure is retained. The corrected oracle observes the next Svelte tick and
the pending callback; bound state is cleared before onconfirm. Product behavior
was not changed for this observation correction.

## Immutable receipts

Evidence is retained outside Git at
`B:\Program\Project\Open\SecPivot\.workbuddy\todo-verification\encrypted-export-88-90-affected-20261201-v1`.
The report references these sealed local artifacts without moving or replacing them.

| Artifact              | SHA256                                                             |
| --------------------- | ------------------------------------------------------------------ |
| Initial source freeze | `fcb050e522b18f8760248a15053b5a402de17c5b270fcd396da00f34fe8ffa75` |
| Final source freeze   | `161afa912dd150eda168d8f0ca9523a70e922f9e5821ea1b37eb94bc5161ff32` |
| Composite coverage    | `b69b2192bb60edb9f51c80cbbc0fb8ab6f8a39d3c8db78505c28d01149333e0b` |
| Affected checks       | `c12d2364a2e7af10236530de6d79f34005244fbb731e4db68654de469b5d04a2` |
| Native evidence       | `f993a7917e0b11c6cf035c64f0a4f0f816ba4b123272773fbd44bce40564886b` |
| Official evidence     | `f485a28018829fa9f05690a4d550f1829f38205eef26de25abb5892926348567` |
| UI evidence           | `b3f5b31c4761b2ec8514000b0df16e0aba4c09531b756e038f74d37c54bf1bd3` |

## Remaining limits

Synthetic symlink creation was unavailable on this Windows host. The fixture
recognizes the explicit privilege error1314; its pass does not prove live symlink
rejection. The8.3 alias branch is conditional and alias availability was not
captured, so no8.3 runtime completion is claimed. Ordinary local path refusal,
Unicode case comparison and active/parked/SaveLocal reservations are covered.

No user vault, provider, shared clipboard, real input, external opener, native
WebView or selector was exercised. Unknown foreign metadata, Android/provider
output and full process-memory erasure remain unverified. Official KeePassLib
does not expose an orphan-pool API; orphan retention is native Rust evidence.
Virtual-root identity, filtered bookkeeping, reduced unrelated icon metadata
and flat selected-entry ordering remain documented SecPivot differences.
Broader TODO entries stay partial. Password-reference confirmation91–93 is
outside this receipt.
