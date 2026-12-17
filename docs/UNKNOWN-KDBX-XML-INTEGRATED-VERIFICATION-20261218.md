# Unknown KDBX XML preservation and compact settings integrated verification

Result: **PASS**.

The verification-only branch `codex/unknown-kdbx-xml-verifier-20261218` at
`B:/Cache/admin-codex/worktrees/unknown-kdbx-xml-verifier-20261218/SecPivot`
integrates four completed candidates on Main baseline
`9438f7f028833f839b54ba7c78ec32e9cd91d4b9`, adds only verification-required
fixes, and passes the complete final `npm run verify` gate. The final product
source before this report commit is
`4d858fa14b0643fb382189c4dd2b59a354c9b3f2`. This report is added in its own
docs-only commit; no product source or Main worktree is changed by it.

## Integrated source and repairs

Each original candidate was cherry-picked without modifying Main. The complete
range comparison recorded in `00-source-identity.json` is equal for all four
candidates.

| Original commit                            | Source branch                   | Subject                                                      | Integrated commit                          |
| ------------------------------------------ | ------------------------------- | ------------------------------------------------------------ | ------------------------------------------ |
| `9ceda97b6abed08865b6466dfacbf1effc0d4381` | `codex/unknown-kdbx-xml`        | `feat[kdbx]: preserve unknown XML elements`                  | `04c3e873e75770f16debcc0f3e675036187d9df6` |
| `19d1eafad38b41c00ab84b6439101e5273e25069` | `codex/compact-settings-layout` | `style[settings]: compact shared settings and font controls` | `23258f1659c5ebbc2f66642e9e99f586dc4d0835` |
| `55c4713893bd9a09f4994a0d4fefb3b08f7f55ed` | `codex/compact-settings-layout` | `fix[settings]: preserve compact font control focus order`   | `dfd4f3a65da08b673da320ae54462d4e0015fb33` |
| `a5c228871cb936e9e2ecb8d9a99fc1041d9b2131` | `codex/compact-settings-layout` | `fix[settings]: separate stacked font detail actions`        | `8a970d060f39319eec9e2c0cf3de861437f9450d` |

Three verification-driven repair commits were required before the final gate
passed:

- `2217b5ddfc0ced636d22b5eecefac7f3af5ca701` — `fix[kdbx]: unblock vendored unknown XML build checks`.
  Adds edition-2018 `TryFrom`, replaces deprecated unescape use, fixes a partial
  move, and removes unused imports.
- `dded76cd093d36d6451743086ad681d7dfd7a4fe` — `fix[kdbx]: restore unknown XML deserialization and namespaces`.
  Strips unknown subtrees only from the serde input copy, retains their original
  bytes for write-back, and copies only inherited namespace bindings that the
  retained fragment actually uses.
- `4d858fa14b0643fb382189c4dd2b59a354c9b3f2` — `fix[kdbx]: repair history XML fixture and feature warnings`.
  Gives the history-restore test a real synthetic session path and strengthens
  its current/history slot assertions; gates an import and two scanner fields
  so non-`save_kdbx4` builds have no vendored warning.

The earlier compile failure and intermediate one-test failure remain in the
evidence record (`logs/03-verify-full.log`, exit `101`, and
`logs/05-verify-full-final.log`, exit `101` with 1733 passed and one failed
fixture). The final gate below runs once on the finished source.

## Final unified gate

The final `npm run verify` ran on `4d858fa14b0643fb382189c4dd2b59a354c9b3f2`
with `CARGO_BUILD_JOBS=4`, `CARGO_INCREMENTAL=0`,
`CARGO_PROFILE_TEST_DEBUG=0`, and `CARGO_PROFILE_DEV_DEBUG=0`. It exited `0`.
Full output is in `logs/06-verify-full-final.log` with exit receipt
`logs/06-verify-full-final.log.exit`.

| Stage                          | Result                                                                                  |
| ------------------------------ | --------------------------------------------------------------------------------------- |
| `verify:keepass-patch`         | 60 verified files, 13 documented patches, format passed                                 |
| `verify:quickxml-patch`        | 43 verified files, 1 documented patch, format passed                                    |
| `verify:tldts`                 | Unchanged 7.4.2 bundle and MIT license verified                                         |
| `format:check`                 | Prettier and `cargo fmt --check` passed                                                 |
| `check`                        | `svelte-check` 0 errors, 0 warnings                                                     |
| `check:contract`               | 288 TS keys subset of Rust; legacy allowlist held                                       |
| `build`                        | Vite production build passed                                                            |
| `test:frontend`                | 1857 passed, 0 failed, 0 skipped, 0 todo                                                |
| `test:keepass-patch`           | 63 passed, 0 failed, 87 filtered                                                        |
| `test:quickxml-patch`          | 1363 passed, 0 failed, 4 ignored                                                        |
| `test:vault-credentials`       | 25 passed                                                                               |
| `test:clipboard-write`         | 31 passed                                                                               |
| `test:entry-menu-focus`        | 13 passed                                                                               |
| `test:autotype-safety-window`  | 8 passed                                                                                |
| `test:autotype-replay`         | 42 + 1 passed across its targets                                                        |
| `test:autotype-otp-command`    | 5 passed                                                                                |
| `test:autotype-values-command` | 15 passed                                                                               |
| `test:tray-paths`              | 19 + 5 passed                                                                           |
| `test:entry-list-system-lock`  | 12 + 11 passed                                                                          |
| `test:idle-exit`               | 22 + 8 passed                                                                           |
| `test:window-search`           | 11 passed                                                                               |
| `test:maintenance-persistence` | 8 passed                                                                                |
| `test:custom-icons-command`    | 27 passed                                                                               |
| `test:native-advanced-search`  | 30 passed                                                                               |
| `test:entry-menu-publication`  | 25 passed                                                                               |
| `test:android-tls`             | 4 passed                                                                                |
| `test:options-unified`         | 38 + 30 passed                                                                          |
| `test:rust`                    | Library 1734 passed, 0 failed, 4 ignored; binary 0; `android_acl` 2 passed; doc-tests 0 |
| `lint:rust`                    | `cargo clippy --all-targets -- -D warnings` passed                                      |

The restored history test now verifies that after restoring the historical
version there is one `<History>` containing two historical entries, the
displaced `<FutureCurrent/>` appears only once inside that history, and
`<FutureHistorical/>` remains in the history while also becoming the current
entry's unknown XML.

## Patch provenance and zero-context replay

The final zero-context replay downloaded
`https://static.crates.io/crates/keepass/keepass-0.13.22.crate`, verified
SHA-256 `a845a36b656474a0e73e71bfb7dec34250244df364815b77abe1067f17e59e8e`,
and checked 60 upstream file hashes. Applying `keepass-local.patch` with
`git apply --unidiff-zero` produced 60/60 hashes matching both the provenance
manifest and the vendored tree; 13 files are patched and the reverse check
passes. Evidence: `logs/07-patch-replay-4d858fa.log` and
`07-patch-replay-4d858fa.json`.

## KDBX4 and upstream library compatibility

The external compatibility harness is outside the product tree under
`artifacts/kdbx-compat`.

- The patched writer parses and saves a database containing an unknown
  namespaced entry extension (`SecPivot:Extension` with attributes, children
  and CDATA) and a root extension (`Other:Audit`). It reopens the 1089-byte
  KDBX4, verifies the known entry fields and seven required extension fragments,
  and reparses/re-exports PlainXml with those fragments intact. Evidence:
  `logs/08-kdbx-compat-patched-4d858fa.log` (exit `0`) and
  `artifacts/kdbx-compat/results-4d858fa/patched-summary.json`.
- A separate extraction of the unmodified official `keepass 0.13.22` crate
  (60 upstream hashes verified) opens the patched KDBX4, validates the known
  entry, resaves it as a 913-byte KDBX4, and reopens it with the known data
  intact. The official crate drops the unknown XML on its own resave, as
  expected for upstream behavior. Evidence:
  `logs/09-kdbx-compat-official-4d858fa.log` (exit `0`) and
  `artifacts/kdbx-compat/results-4d858fa/official-summary.json`.

## Settings layout evidence

The browser-based layout audit completed before the final Rust-only repair
commits, which did not change UI source. The final unified gate independently
re-ran Svelte checking, contract checking, production build, and all 1857
frontend tests.

`ui-audit-results.json` records 180/180 checks passed with 10 screenshots:
eight 1280/640, zh/en, dark/light, custom/default and px/pt matrix combinations;
two `DisplayFontSettings` stacked-layout combinations; and an 88-state sweep
covering 220 group headings and 716 cards with zero issues. No card, dialog, or
document had horizontal overflow and settings scroll gaps measured 4 px.

Tab order was asserted as
`family-select -> custom-input -> custom-apply -> custom-system -> unit-select -> point-input -> point-apply -> bold -> italic -> underline -> strikeout -> reset`.
Custom font actions are ordered Apply then Choose installed font; all four style
toggles and Reset were exercised with persisted values; stacked detail actions
render above their note with an 8 px top margin.

## Boundaries and retained evidence

Retention applies to unknown KDBX XML element subtrees. Unknown attributes on
modeled elements, comments outside retained subtrees, mixed unknown scalar
text, KDBX3 inline binary descendants, and unknown outer/inner header records
remain outside this contract. The official upstream library naturally drops
retained unknown XML when it resaves, while the patched library preserves it.

All evidence is retained under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/unknown-kdbx-xml-integrated-verification-20261218-v1`:
source identity and patch replay JSON, full logs and exit receipts, UI audit
script/results/screenshots, the official crate source/replay copies, and the
two KDBX compatibility crates with their generated XML/KDBX outputs. Main's
preexisting untracked `pnpm-lock.yaml` remained untouched; this verification
did not write to Main, merge, or push anything.
