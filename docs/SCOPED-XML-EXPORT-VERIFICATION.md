# Scoped XML export85–87 composite verification

The sole verification agent completed the85–87 integration gate on December1, 2026. The initial frozen source has956 files at source commit
`4be2886d5eb5d2fc69b7d68951ce66118e639ab3`; only four test files changed after
the first full check. Production bytes were retained. This is combined coverage
with recorded initial failures, not a claim that one complete verify was green.

## Executed coverage

- Frontend: initial930 unchanged successes plus42 repaired-file checks, for972
  current tests. The initial12 failures are retained. The11 new scoped-export
  groups passed. Escape/menu fixtures now include the XML draft; desktop export
  fixtures execute the complete current selection/confirmation/picker flow.
- Native library: initial1369 passes plus the unchanged Bitwarden oracle's
  isolated pass using the same executable, for1370 executed library tests.
  The13 new scoped groups passed. One explicit synthetic artifact emitter was
  ignored and is not executed coverage. ACL2 passed; bin/doc ran with0 tests.
- Complete-production synthetic option selectors:29 desktop and21 other
  groups passed. The queued parent-policy fixture now observes source capture
  after policy capture before changing the flag; assertions and deadlines remain.
- Official pinned KeePass2.59:8 actual helper projections passed. The first
  oracle build lacked a namespace import; that failure remains, and the second
  version added only the import.
- Actual XmlExportDialog/DatabaseSettingsPanel previews:26 combinations passed
  across light/dark/custom, English/Chinese and1280/320px, including disabled
  browser/mobile settings. Preview setup failures remain; only preview path and
  generated-tsconfig setup were corrected. Compact layout and token reuse were
  visually inspected without horizontal overflow.
- Type, contracts, build, original format, patch gates, specialized fixtures and
  all-target Clippy passed on unchanged supporting bytes. Repaired test formatting
  and affected fixture checks passed. Missing ACL/bin/doc phases were continued
  after the initial native failure; the full check was not repeated.

## Frozen receipts

The evidence directory is
`B:\Program\Project\Open\SecPivot\.workbuddy\todo-verification\scoped-export-85-87-affected-20261201-v1`.
The committed report describes these external immutable local artifacts; it
does not move or overwrite them.

| Artifact                      | SHA256                                                             |
| ----------------------------- | ------------------------------------------------------------------ |
| Initial freeze.json           | `94f2a4d8411655e78c8b918da428a116f594b9856294a8f9fd6cd77a79b2825f` |
| Final composite-coverage.json | `78b6d83f03bdbfc2d4da75bb6f5df1c091b197dc68d6720439895edf9931a595` |
| Affected checks receipt       | `6221d059c0dbf322bcdf5368ed2311d13530b0ef561d676f2f73519cfd6b8d1e` |
| Official receipt              | `36d38686eedb763e96785a1c3f287e57d6541740eee6472d639055e29fc5c028` |
| UI receipt                    | `24eb5789eacf7c7846905c082bea837a48b4c6fd48f6d97290e506ce042a77bd` |

The four repaired files are tests/escape-action.test.mjs,
tests/menu-keyboard.test.mjs, tests/io-export.test.mjs and
tests/fixtures/options-unified-native.rs. Their initial/final byte hashes and
the exact repair patch are part of the composite evidence.

Actual Windows/WebView/native selectors/opener, shared clipboard/system input,
Android/provider output, complete foreign metadata/client semantics and full
process-memory erasure remain unverified. Broader TODO entries remain partial.
88–90 encrypted export is outside this receipt.
