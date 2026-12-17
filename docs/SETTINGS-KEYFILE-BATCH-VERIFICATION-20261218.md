# Settings navigation and Unix keyfile batch verification — December 18, 2026

The assembled second batch is accepted on final product source
`85f860414dd67524bfe5ce9c5c46fd3e2665f684` and tree
`517f8c2960701d2a416c20ab948d10c1e0520a28`. The final complete
`npm run verify` command exited `0`, all **1,875** frontend tests passed, and
**3,567** Cargo tests passed across fixture and library invocations with eight
existing ignored tests and zero failures. This document is a docs-only
verification record; Main was not modified, merged, or pushed.

## Source identity and cherry-pick order

The verification branch continues from the previous accepted batch report
`48b9017fb1a285c3af76e08bd0c06ab00832a2a8`, which was based on accepted product
source `6f8f2bb461ce6874273dea6dde9fadf5505357a6` (tree
`f5e50c9deabd840a35f5900530a3acdd5538be60`) and Main commit
`0045820fd11819ecc4f1b4aec4039ae7fadeee30` (tree
`ad40e69b2c8beb00f8a9429666718c227a38b92b`). Seven batch commits and two
verification repairs were integrated in the order below. Every integrated
commit has the same stable patch-id as its source commit, each integrated
parent matches the preceding integrated commit, and the final worktree was
clean. The machine-readable identity is in
`artifacts/integration-commits.json`; the evidence root is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/settings-keyfile-verification-20261218-v1`.

| #   | Role                | Subject                                                    | Original commit                          | Original tree                            | Integrated commit                        | Integrated tree                          | Patch-id                                 |
| --- | ------------------- | ---------------------------------------------------------- | ---------------------------------------- | ---------------------------------------- | ---------------------------------------- | ---------------------------------------- | ---------------------------------------- |
| 1   | batch               | feat: discover keyfiles from Unix volume roots             | 1151e522d8da29755d9e542de87887a93b254922 | c0a15365b0ad46f8cf891d32fe77c48a392141fd | fb80ab16e2bcecc824fc30a6bb3c735fc4f1eae4 | e21f459fe492ff3096d3ec0841d3c41754fd5e32 | 71a682b0476b4ae0efa2446213de8dfea65dbf8d |
| 2   | batch               | 🎨 style: format keyfile discovery implementation          | 329a149c74a5eed4c1d729c6b98b4a5daa3f01d9 | 77dbe29f6024b28f02feb9a99479952e0a976fd7 | c151eb035c7176dfd019d62749f77517aad23737 | c6a5e9a86dc328f6d0bc74c182dda4e9a9437f0d | dd831a3a168fa04a0bec93acc4bbd8e17cd430d1 |
| 3   | batch               | docs: track only remaining Android lock acceptance         | ef61e8b9ac585da6cf8d3dad53d7c9e4ff13bc91 | 182663b64a1d872a88bf305761bd839008916ccf | bd29a40224aee0610941fadd1035a068b8700e8a | 36297f156c693c6b3041adc424738b7c9eadea83 | db8d508c1728f066c42e120634d632e1d2142656 |
| 4   | batch               | docs: clarify keyfile discovery scope                      | 2c874ec6890c64043b8a452c99b41a5c2b7772c9 | 56784ef0b511f2e6a50396896eca49a5f8a3550d | 4a020c10e9429396789e94957eaf7f626d766fb0 | c23a056985ec5bd7c12cb437c770de11a20eb9d8 | e1a34fef1690147a5583666321528b193d217a6c |
| 5   | batch               | feat: streamline settings navigation and grouping          | a640fb8cc92b77faa117802303c2c2d839e8c9ea | a10bd6fe3b6942c06cd9ccabd5374a34bbe8f472 | 794b9d3860cb046c37fc4a723651509d9263a51f | 2b1c9158d6c44378abf068af82b6106d0cb896f9 | c7c0e06a3cd7319e8cceffcc21cc45626d7579e0 |
| 6   | batch               | 🎨 style: format settings navigation changes               | 31810ebfe940f5c306dc25fd8dea5e867b48aa44 | 5887f54d91600e4b1a16181999d5e3f7140832bd | 4e02300fec0409fb8a56f2161f75483287c796d9 | 31b82a935e56467128e30678b717d43c1145e991 | d8f0c4405331553a854e0a1e144bd05e068beaf0 |
| 7   | batch               | test: cover consolidated settings navigation               | a8ad06d3180683a9abed9418f50941d12cb5b0d6 | c4ac81a021620cb92c95c31540929ef24bc18ec0 | d81149fb3bb4e28fe1228f115f14423151d2a0f0 | 703bde3fbea98994cc9645b62abcb66f59846408 | deaeba21f801173f1d999d897ebe5735d5304eba |
| 8   | verification-repair | ✅ test[keyfiles]: align Linux root expectations with sort | ea28f2fe6c62bb9e5a3771eaec36a4ca7dcae88d | fd9b268ca4e52ab0adffa386c90af0fb201e697b | 905e762d534eed986c334759f25ac729af0331c6 | fd9b268ca4e52ab0adffa386c90af0fb201e697b | 5cba3857c2fa23e259d32d9219ddc5d4d9077492 |
| 9   | verification-repair | 🐛 fix[keyfiles]: scope block device probe to Linux        | 15dfd021efd59c6633fa1116d7ab395de91f1686 | 517f8c2960701d2a416c20ab948d10c1e0520a28 | 85f860414dd67524bfe5ce9c5c46fd3e2665f684 | 517f8c2960701d2a416c20ab948d10c1e0520a28 | eee235206f7c0372d264944ae66abc2bd010eee6 |

## Unix keyfile discovery evidence

Commit `1151e522d8da29755d9e542de87887a93b254922` keeps Windows drive
discovery and adds Unix volume-root discovery without reading keyfile
contents or recursing into directories:

- Linux reads `/proc/self/mountinfo`, keeps only local fixed and eligible
  removable volume roots, decodes mountinfo octal escapes, isolates malformed
  or non-UTF-8 entries as incomplete, and walks `/sys/dev/block` ancestors to
  determine whether a partition belongs to a removable device.
- macOS scans directory entries under `/Volumes` only when removable-volume
  search is enabled; symlinks and non-directory entries are not followed.
- Both platforms cap roots at `MAX_ROOTS` (128) and preserve an incomplete
  signal for inaccessible or capped roots. Candidate collection remains
  top-level-only, bounded, case-insensitive for `.key`/`.keyx`, and content
  blind.

The module now contains **10** Rust unit tests, including five new tests for
Linux mountinfo parsing/selection, malformed and non-UTF-8 isolation, removable
sysfs ancestry, and macOS `/Volumes` scanning. All 10 appeared as passing in
the final log (`artifacts/test-matrix.json`). Because the Unix helpers use
`cfg(any(target_os = ..., test))`, the Windows host test build compiles and
exercises their parsing and selection logic; this is not native target
compilation.

Native Unix target compilation was not available in this environment. WSL2's
Ubuntu distro is stopped and failed to start because its `ext4.vhdx` path is
missing (`Wsl/Service/CreateInstance/MountDisk/HCS/ERROR_PATH_NOT_FOUND`;
`logs/04-wsl-ubuntu-probe.log`). The installed Rust targets are only
`aarch64-linux-android` and `x86_64-pc-windows-msvc`; `clang`, `gcc`, `zig`,
the GNU cross compilers, Docker, and SDK/NDK environment variables are absent
(`logs/05-cross-toolchain-probe.log`). macOS has no Apple SDK/toolchain or
macOS target here. No native Linux or macOS build result is claimed.

## Settings navigation and grouping evidence

Commit `a640fb8cc92b77faa117802303c2c2d839e8c9ea` consolidates the settings
shell without adding preferences or changing persistence contracts: General
becomes one vertically labelled page, Security reduces from six tabs to four
by merging clipboard and password visibility under Clipboard & passwords and
entry expiry under Saving & expiry, removed controls move to their matching
Window, Layout, Toolbar, or General sections, and shared group headings are
keyed in both `en.ts` and `zh-CN.ts`.

Commit `a8ad06d3180683a9abed9418f50941d12cb5b0d6` adds
`tests/settings-grouping.test.mjs` with **7** tests. They assert the canonical
section/tab layout, rendered markup group order, removal of moved controls from
their old panels, and removal/replacement of obsolete i18n keys in both
locales. The frontend runner recursively enumerates all `*.test.mjs` files
under `tests/`; the final run discovered **246** test files and grew the suite
from the prior batch's 1,868 tests to **1,875** passing tests. All seven test
names were present and passed in the final log (`artifacts/test-matrix.json`).

## Unified verification gate

The final complete `npm run verify` exited `0`; its log and exit receipt are
`logs/12-verify-full-final.log` and `.exit`. It executed 29 top-level scripts
(31 logged stage headings because `format:check` runs two nested checks) with no
failures:

| Stage                                                        | Result                                           |
| ------------------------------------------------------------ | ------------------------------------------------ |
| Dependency provenance, format, Svelte check, contract, build | pass                                             |
| `test:frontend`                                              | 1,875 passed, 0 failed                           |
| `test:keepass-patch`                                         | 63 passed                                        |
| `test:quickxml-patch`                                        | 1,363 passed, 4 ignored                          |
| `test:vault-credentials`                                     | 25 passed                                        |
| `test:clipboard-write`                                       | 31 passed                                        |
| `test:entry-menu-focus`                                      | 13 passed                                        |
| `test:autotype-safety-window`                                | 8 passed                                         |
| `test:autotype-replay`                                       | 42 + 1 passed                                    |
| `test:autotype-otp-command`                                  | 5 passed                                         |
| `test:autotype-values-command`                               | 15 passed                                        |
| `test:tray-paths`                                            | 19 + 5 passed                                    |
| `test:entry-list-system-lock`                                | 12 + 11 passed                                   |
| `test:idle-exit`                                             | 22 + 8 passed                                    |
| `test:window-search`                                         | 11 passed                                        |
| `test:maintenance-persistence`                               | 8 passed                                         |
| `test:custom-icons-command`                                  | 28 passed                                        |
| `test:native-advanced-search`                                | 30 passed                                        |
| `test:entry-menu-publication`                                | 25 passed                                        |
| `test:android-tls`                                           | 4 passed                                         |
| `test:options-unified`                                       | 38 + 30 passed                                   |
| `test:rust`                                                  | 1,748 + 2 passed, 4 ignored                      |
| `lint:rust`                                                  | `cargo clippy --all-targets -- -D warnings` pass |

Across all Cargo result blocks the final log contains **3,567 passed, 8
ignored, 0 failed** tests; the frontend runner contains **1,875 passed, 0
failed** tests. Machine-readable counts are in `artifacts/verify-results.json`.
Prettier, `cargo fmt --check`, and `git diff --check` also exited `0` before
the final gate (`logs/06-prettier-check-final.log`,
`logs/07-cargo-fmt-check-final.log`, `logs/08-git-diff-check-final.log`).

Two failures found by earlier gate attempts were repaired independently and
are retained as evidence:

- `logs/10-verify-full.log` stopped in `test:rust` with 1,747 passed and one
  failed test because the new Linux root ordering assertion expected
  case-insensitive-looking order while `String::sort` uses Rust's
  lexicographic order. Repair `ea28f2fe6c62bb9e5a3771eaec36a4ca7dcae88d`
  corrected only the three expected vectors; product code was unchanged.
- `logs/11-verify-full-second-attempt.log` passed Rust tests (1,748 passed,
  4 ignored) but Clippy rejected `block_device_removable` as dead code in the
  Windows test configuration because it is only called by the Linux target.
  Repair `15dfd021efd59c6633fa1116d7ab395de91f1686` narrowed that helper to
  `#[cfg(target_os = "linux")]`; no tests or product behavior changed.

The independent repair agent ran only targeted keyfile tests and Clippy; the
final unified gate is `12-verify-full-final.log`. Automated verification did
not include a separate interactive screenshot or manual visual inspection
pass; the settings layout is covered by the structural tests, Svelte check,
contract check, production build, and complete frontend suite.

## Main state and handoff

At the final read-only snapshot (2026-12-17T21:01Z), Main remained at
`0045820fd11819ecc4f1b4aec4039ae7fadeee30` / tree
`ad40e69b2c8beb00f8a9429666718c227a38b92b` with only the unrelated untracked
`pnpm-lock.yaml` present. Main was never written to by this verification.

The recommended Main integration order from `0045820f` is:

1. Cherry-pick the 18 original commits from the previous accepted batch in
   the order recorded in
   `docs/URI-HOST-ANDROID-ICONS-VERIFICATION-20261218.md` and the previous evidence root's
   `artifacts/integration-commits.json`.
2. Cherry-pick the previous docs-only verification report
   `48b9017fb1a285c3af76e08bd0c06ab00832a2a8`.
3. Cherry-pick this batch's seven original commits in rows 1–7 above:
   `1151e522`, `329a149c`, `ef61e8b9`, `2c874ec6`, `a640fb8c`, `31810ebf`,
   then `a8ad06d3`.
4. Cherry-pick the two verification repairs:
   `ea28f2fe6c62bb9e5a3771eaec36a4ca7dcae88d`, then
   `15dfd021efd59c6633fa1116d7ab395de91f1686`.
5. Cherry-pick the commit that adds this report; its exact hash and tree are
   recorded in `02-final-identity.json`.
