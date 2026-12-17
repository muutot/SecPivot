# URI host, Android background lock, and custom icon batch verification — December 18, 2026

The assembled batch is accepted on final product source
`6f8f2bb461ce6874273dea6dde9fadf5505357a6` and tree
`f5e50c9deabd840a35f5900530a3acdd5538be60`. The complete `npm run verify`
command exited `0`, all **1,868** frontend tests passed, and **3,562** Cargo
tests passed across the fixture and library invocations with eight existing
ignored tests and zero failures. This document is a docs-only verification
record; Main was not modified, merged, or pushed.

## Source identity and cherry-pick order

The verification branch started from Main commit
`0045820fd11819ecc4f1b4aec4039ae7fadeee30` (tree
`ad40e69b2c8beb00f8a9429666718c227a38b92b`) and integrated 18 commits in the
order below. All 18 integrated commits have the same stable patch-id as their
source commits, and the final worktree was clean. The complete machine-readable
identity is in `artifacts/integration-commits.json`; the evidence root is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/uri-host-parity-verification-20261218-v1`.

| #   | Subject                                                        | Original commit                          | Original tree                            | Integrated commit                        | Integrated tree                          | Patch-id                                 |
| --- | -------------------------------------------------------------- | ---------------------------------------- | ---------------------------------------- | ---------------------------------------- | ---------------------------------------- | ---------------------------------------- |
| 1   | 🐛 fix[autotype]: align websocket and file URI escapes         | 07f6cc06315c70d5bdaffd0e4253d9c3d270be16 | dcef0083992aebfbd6134aa4846880863c38cd66 | 617d51ce56edeb993ebc796707876de37dce7047 | a8fe4a0f2c84068e6ea10f1b50a5eb730bb3d2b0 | 709098f7f321326c6dc1b1ba4c7aea0821b05203 |
| 2   | 🐛 fix[autotype]: align IPv6 host presentation with System.Uri | 85b168cb2a043984730bc5bf8562b98c6add9f75 | b0ac1805a2ae34960da4acd9180b10983bc367fd | 94d99f21f86dde9390cb7b66498442c91f4806b5 | d3530e37889255e1d74d650f61fc9b829e94219e | 9e6720614347478b86a180aa10ce8d0f746bb360 |
| 3   | 🐛 fix[autotype]: strip trailing path dots like System.Uri     | 23e4dff011bd1ceb097e60287d6586738c6a0f96 | fce35c061391a46b6744bd111e48e6a97c604ea5 | f6e5cbdf4b8abdfd391abdd9539dac30defc33f2 | fce35c061391a46b6744bd111e48e6a97c604ea5 | 2cdb55bc50d39d6f7adc50d443045f1b516867fc |
| 4   | 🐛 fix[security]: lock vault natively on Android background    | 62a8f699c77edff5ea766093c00a77758c2b2fa9 | a138248beb54edb4263ffa04da34f727ce741552 | d58c6ae0835532dc69b3dfadeae7ae17bae3581f | 10efe0632ae83e3396d7a35c186420dcbc70bffc | 8c989f6f6ada766a79a18661842adcf0c467f42b |
| 5   | 🎨 fix[icons]: refine custom icon dialog layout                | 76999c540ac62489eaec63fe916de2b1aae7fc4c | 8da9ef7e4220e3d4ac6d26e722bedc86225c9d86 | cbe95a6177cef6901ec4310314edd5c26e1ddc82 | 66ff08b86727c1caeb410ded9e9d33e6e0477cd1 | 837082c58274bd7bb8d7be10331ade007d7a2840 |
| 6   | 🐛 fix[icons]: use roving focus in custom icon grid            | 9ace1b59035df8946dc580dee096de93062ca8ad | 2b6e46db628d3854cfb4835da34f7f419903c0c0 | 189205b90eae2bf7f3ae413aa60738b179ac9cbf | 8a42531012059675096ef519e4f63405746f3a8f | 95db7eb99506895f0628463edbefc44d2fce8398 |
| 7   | 📝 docs[icons]: document responsive manager layout             | a991a9bdcde48b300de8e6d42b9e2c19d2b5992e | 45a6a12e78d4cf87c35270bfc51bcfd63e541884 | 2cf694de21d40791ea6c4e42f5c9ee44f93eeedf | f96e251e2886c3731986939d0de176253c207925 | 7d72716847c3de299da528508a6ab246c9b46a12 |
| 8   | 📝 docs[autotype]: decide against Raw and dynamic T-CONV modes | 382c585e87a78d2861abeabead38bdbfcb343163 | 38193446a60086eee41881a980dbdf6626affb0b | 2386e858854ebc4251b2097137a022cdef741086 | 0c10a3c688f600255399b0f0b2770de0f45a5cb1 | 14be787d56d93994dfffee7d2f73dc4ce9261df1 |
| 9   | 📝 docs[onepassword]: keep source history archived             | fa857b6bcc07b01f4ab15fbd3fc015633f1c1f09 | 9c15cc3379560c20c991ade4ced38bf77e72ab79 | 7d9d2f04a5ace322f2c06e1812cbffa304726c66 | fca1726841820c02f258cf170d2816fd2d3c44d7 | f04d3755ab95357e0638bfb312bbe143417c43a1 |
| 10  | 📝 docs[onepassword]: keep per-website behavior unmapped       | dd9bf70af06ac49e755188cbcb98bd4c60db6adc | 8d1874ef400495fc2af9d6dfbc623b963d54c59d | 4967ff7f62ba4634d139521281d04befd8c53545 | 9f06d190881b6d9c06f88b9b8ffa4b7be28e96fc | aafbafcb52b44a0f2ad93670c47528dfc87ec46f |
| 11  | 📝 docs[todo]: retire completed URI and import decisions       | 5d29f443b894631bbf109c6c33fb062f225e4682 | 0d7edfda239401b05e6ae10bc7d4e5ac7975a4c7 | ec340631d755bef683ff044b6b6c94699c1be30b | c24f9c82bc44fa84ef83223ff6fe3a3b3d723bca | baedb08478b042b125d9553be77b5efbc8443f48 |
| 12  | 🐛 fix[android]: repair background lock target build           | 9f682d97b8766ac5190fa023dcd58bdeebc61e9f | 2fdd489ddeb9a9905e048f7cf43ce04d59d25d01 | c8f2dbb37091d63b4cda18e6399a7b1627f8aa03 | 2fdd489ddeb9a9905e048f7cf43ce04d59d25d01 | 59813354217f01f6532b562924d054a310b119b8 |
| 13  | 🐛 fix[autotype]: keep HTTP and FTP encoded dots literal       | dd200253fa85fedb49e5135695abbb0cde013dbd | dfdd07f7b8c9f3b16c583399d09d54d83d81c359 | 1c2cd2376a0db92c97bbf3a9f1c0cb08931820e2 | 11fb03b97326a420a83ba9c53d682ddbbf7ccecb | 8d0aa72b3fba86a21fd2a57b49defa92f4815a63 |
| 14  | 🎨 style[autotype]: format URI metadata tests                  | 51cd3876711533d1ab787fe786bd0e954581391d | af8aacd2de1a3ed5d99ac5608be2fd418e7fe3b6 | 8119a834fd35bfa401951866ccbffae771a09555 | e54eb664386291a1f53aca9b4745dd8236ac69c4 | 915911735092d75613316d6db264a38d6689757a |
| 15  | 🎨 style: format verification preflight files                  | cf63982fbddaad962dde6662e64cafe1ade15e62 | 672f5f2d93ffc6650f1d7cd225ae9199654b5fd1 | 29ad847aab5b52feaf2b5ce201d1b2ffcac08cf6 | 1325ff364e6c0415aa7a267f3f4d1948ef32b3f8 | 9654296d32a4b8332d2dbf10201b0bde3c5d35a9 |
| 16  | ✨ feat[icons]: bundle mobile multi-icon export                | 965b4dbd06c49b4f58da13f3292de7354a92c63f | 62afb05f7e6c8bd59b659bcd5591b80b4e0d4f7c | 0e38a35db08795a1d90ae41bdf3e7f7b45cf33f0 | 001dbbea805d749fb521c3a55f3da3edfbfb209f | 1340f79b90d543a152aa4c4a56d3ec750a3cbc51 |
| 17  | 🎨 style: format mobile icon archive export                    | 76487cc598225679dca0d99f20c33f39a82252b1 | d7194e98bb9028ef37515d63022a18dc077ff3a1 | 0221ccee37106f201c2e129b2a901f817c3e2268 | 5400ec396daa80f9e8cae8f4e371e55fbf2e8991 | c5f0a994c7b4ab60668528bd38ae41faa23f3b73 |
| 18  | ✅ test[icons]: unwrap zip member names in archive fixture     | 85c5b927c2cecf6f661d1ed82890a63066f2ef8b | f5e50c9deabd840a35f5900530a3acdd5538be60 | 6f8f2bb461ce6874273dea6dde9fadf5505357a6 | f5e50c9deabd840a35f5900530a3acdd5538be60 | d235e9bc867412cabc05df2532b66a126884c48f |

## Independent `System.Uri` comparisons

The official oracle ran under Windows PowerShell `5.1.29712.1000` (Desktop
edition), CLR `4.0.30319.42000`, and .NET Framework `System.dll`
`4.8.10004.0`. KeePass source was pinned to
`48609577304f364145717d7b93bf4c5a6ad7eff9`; the retained source hashes are
`SprEngine.cs`
`116c0b490a3f7c623b62cbef87e0d5afdca93ab0a17c3616fc99f6dc72255495`,
`UrlUtil.cs`
`91662e451930114db2fd579a105591d825993dc369e29e7634dd072aceedab1c`, and
`URI.referencesource.cs`
`a5ed80fa3cfbe22a018bff93e8ad8326f8b7abf724eba0629bc1bc3825e41d69`.
The adapter hash is
`5ee0c984a417cea3d22f3be0212e31cecaf742aa45c8d7786d40ff7431779c73`.

- **Primary matrix:** 59 rows × 9 selectors = **531 comparisons**, with **437
  exact value matches**, **3 deliberate IDNA HOST presentation differences**,
  **91 strict invalid-URI refusal pairs** (including 26 lexical helper matches
  on official refusal rows), **13 official `System.Uri` constructor
  rejections**, and **0 unexpected differences**. The three deliberate IDNA
  cases keep native canonical A-label output instead of the official Unicode
  presentation (`食狮.com.cn`, `bücher.example`, `例えテスト`).
- **Trailing-dot matrix:** 33 rows × 9 selectors = **297/297 exact matches**
  and **0 unexpected differences**. This covers WS/WSS, explicit file, HTTP,
  FTP, implicit DOS/UNC, literal and encoded trailing dots, all-dot segments,
  `.../../`, repeated slashes, query/fragment ownership, and `%252E`.
- **Encoded-dot edge matrix:** 20 rows × 9 selectors = **180/180 exact
  matches** and **0 unexpected differences** after repair commit
  `dd200253fa85fedb49e5135695abbb0cde013dbd`. The earlier repair left six
  HTTP/FTP PATH differences for `%2E`, `%2E.`, `.%2E`, and `%2E%2E`; the
  follow-up shields encoded WHATWG dot segments from the URL parser and
  restores them literally, matching official output on all 180 comparisons.

Logs and raw results are under `logs/22-final-native-primary.log` through
`logs/27-final-encoded-dot-edge-comparison.log`, with comparison summaries in
`artifacts/comparison-summary.json`,
`artifacts/trailing-dot-comparison-summary.json`, and
`artifacts/encoded-dot-edge-final-comparison.json`.

## Android background lock evidence

The Android lifecycle code is covered by **18 static assertions** in
`artifacts/android-background-lock-static.json`: `lib.rs` registers the mobile
window observer and manages Android state; `Suspended` enters the native
request path; `Resumed` emits `background-system-lock-resumed` and surfaces
save failures; the Rust and TypeScript listeners use the same event name;
SAF picker activity uses an RAII guard across the async picker call; mobile
close consumes the matching ticket and validates the complete workspace origin
before the final wipe; and the renderer reconciles authoritative topology on
mobile resume.

Target-build repair `9f682d97b8766ac5190fa023dcd58bdeebc61e9f` replaced the
Windows-only `try_workspace_lock_origins` call on Android with the
unconditionally compiled `workspace_lock_origins`. The SAF crate host test
`picker_activity_remains_active_until_every_guard_is_dropped` passed (**1
passed**, `logs/28-android-saf-host-test.log`). The full Rust suite also ran
`mobile_background_lock::tests::one_running_drain_coalesces_pause_notifications_into_one_follow_up`
and both Android ACL tests in `tests/android_acl.rs`.

This environment has the `aarch64-linux-android` target installed but no
`ANDROID_HOME`, `ANDROID_NDK_HOME`, `cargo-ndk`, or `clang` cross toolchain.
An independent `cargo check --target aarch64-linux-android` attempt
(`logs/32-android-cross-check.log`) stopped in external `aws-lc-sys` because
`aarch64-linux-android-clang`/`clang.exe` are unavailable, before compiling
project code. No Android target compilation, real Activity lifecycle, SAF
return, or device save-failure result is claimed; those remain platform
acceptance items.

## Custom icon and mobile ZIP evidence

The responsive icon manager and roving-focus grid are covered by the five
structural tests in `tests/custom-icons-manager-layout.test.mjs`, which ran in
the complete frontend suite. Mobile multi-icon export commit
`965b4dbd06c49b4f58da13f3292de7354a92c63f` adds a single ZIP destination using
the existing SAF save path, full decode-before-write, a 64 MiB PNG budget plus
1 MiB archive overhead, Stored ZIP members, flat portable names with
case-insensitive collision suffixes, and destination/origin protection.
`test:custom-icons-command` passed **28 tests**; the archive test verifies
Stored members, name sanitization and collision suffixes, all-or-nothing
invalid image refusal, protected destination behavior, and the Stored member format
implemented by `CompressionMethod::Stored`. The frontend page, service, and picker cases ran inside
the 1,868-test frontend suite.

The initial complete gate (`logs/30-verify-full-final.log`) stopped at compile
time in the new test fixture because `zip 9.5.0` exposes
`ZipFile::name()` as `Result<Cow<str>, ZipError>`. Repair commit
`85c5b927c2cecf6f661d1ed82890a63066f2ef8b` changes the fixture assertion to
`member.name().unwrap()` and does not alter product behavior. The 84 headless
Chrome checks recorded in development notes were not independently rerun by
this verifier; the executed verifier evidence is the full frontend suite,
command fixture suite, and full `npm run verify` log.

## Unified verification gate

The final complete `npm run verify` exited `0`; its exact log and exit receipt
are `logs/31-verify-full-final.log` and `.exit`. It executed 29 top-level
scripts (31 logged stage headings because `format:check` runs its two nested
checks) with no failures:

| Stage                                                        | Result                                           |
| ------------------------------------------------------------ | ------------------------------------------------ |
| Dependency provenance, format, Svelte check, contract, build | pass                                             |
| `test:frontend`                                              | 1,868 passed, 0 failed                           |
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
| `test:rust`                                                  | 1,743 + 2 passed, 4 ignored                      |
| `lint:rust`                                                  | `cargo clippy --all-targets -- -D warnings` pass |

Across all Cargo result blocks the final log contains **3,562 passed, 8
ignored, 0 failed** tests; the frontend runner contains **1,868 passed, 0
failed** tests. Machine-readable counts are in `artifacts/verify-results.json`.
`git diff --check`, Prettier, and `cargo fmt --check` also passed before and
inside the complete gate.

## Main state and handoff

At the verification snapshot (2026-12-17T20:20Z), Main remained at
`0045820fd11819ecc4f1b4aec4039ae7fadeee30` / tree
`ad40e69b2c8beb00f8a9429666718c227a38b92b`. Unrelated concurrent uncommitted
settings-panel, i18n, and type edits plus `pnpm-lock.yaml` were observed in
Main and left untouched; they are not part of this batch and were not included
in any verifier commit. The recommended Main integration order starts from
`0045820f` and cherry-picks the 18 original commits in the table order above,
followed by the commit that adds this report.
