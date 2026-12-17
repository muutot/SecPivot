# Settings grouping redesign verification — 2026-12-18

Status: **PASS / accepted**. The final product candidate passes one complete
`npm run verify` gate and an 18-case real-browser matrix across Chrome, Edge,
and Firefox. This report is a docs-only addition on top of the verified product
commit and changes no runtime code.

## Candidate identity and patch mapping

The integration base and read-only Main baseline were
`3d67842bd88516246ac1f6a2ee21497bea1bd301` (tree
`936b50bf384978159bfdaab7add36391aadb85c3`), with
`main...origin/main [ahead 52]` and only the pre-existing untracked
`pnpm-lock.yaml`. The verification worktree was
`B:/Cache/admin-codex/worktrees/settings-grouping-redesign-verifier-20261218/SecPivot`
on branch `codex/settings-grouping-redesign-verifier-20261218`. Main was not
modified, merged into, cherry-picked onto, or pushed.

- Verified product commit: `8d95e12129dc83c88f3c8fac3afcd945c480d497`
  (tree `2146453e649c95db8d26e39c16f2a6962e77a7f9`).
- Browser runtime commit: `64cb39d37e1e15cd9cc528e3160f877538bc4882`
  (tree `011ebb3fa09093e5bc3dd2f2111c35e4fc04e89a`). The two later product
  commits only format one documentation line and add two assertions in
  `tests/settings-grouping.test.mjs`; no runtime source differs between
  `64cb39d3` and `8d95e121`.

The candidate was assembled by replaying six patch payloads onto the current
Main baseline. Each integrated commit has the same stable patch-id as its
patch-source commit, so the replayed content is identical despite changed
parents:

| Order | Patch-source commit                        | Integrated commit                          | Integrated parent                          | Integrated tree                            | Patch-id                                   |
| ----- | ------------------------------------------ | ------------------------------------------ | ------------------------------------------ | ------------------------------------------ | ------------------------------------------ |
| 1     | `fde98b1afc12cc1206e0d3147e89916229a0933c` | `48d5f3faa3dda06e6d25e8e4d89ff8ec03e4d6f9` | `3d67842bd88516246ac1f6a2ee21497bea1bd301` | `1d399b748938b56caca7d645791d25987f9ad06a` | `09f5cda5a16b1b2ebca9baf2fc5f4ab9e43f21eb` |
| 2     | `66d64fdc0e657656b5be0bd64dcabe4cc20f7ab0` | `b8b8049608383dbaca4392b4067e9186094a693c` | `48d5f3faa3dda06e6d25e8e4d89ff8ec03e4d6f9` | `41d61f7a9af92df5014a6d53079265cde2e3f387` | `8fa3035c60302f719cf42c6164f759f850c5a296` |
| 3     | `f675c3d01bea0bd09ad0d070624fcb374d0d27dd` | `60db4f2303f2aac476d33959c21a2a3b62d4fc73` | `b8b8049608383dbaca4392b4067e9186094a693c` | `9eef4b39e521a98b9ecf5d79318b1f7ad79702e8` | `dc88d5462eba5596d2a23dd63e42269c049dc42e` |
| 4     | `6b4f75c460fc4419c805f281d797a1a7651e861b` | `64cb39d37e1e15cd9cc528e3160f877538bc4882` | `60db4f2303f2aac476d33959c21a2a3b62d4fc73` | `011ebb3fa09093e5bc3dd2f2111c35e4fc04e89a` | `3b2f792d00f76915131dd69a20647ee73c93a3cf` |
| 5     | `6436cb586c45b17be6ce88eb619be24a59d28f09` | `ad37920982d9de1c72196a246a16615bc4fc495f` | `64cb39d37e1e15cd9cc528e3160f877538bc4882` | `396d7050b9367d83e31a581104912d18bd7770be` | `e9bb04b517ce4e058588e8d301bb29ea569fad96` |
| 6     | `24cf58a9702c2a560dfb37732692aa51d31b04bc` | `8d95e12129dc83c88f3c8fac3afcd945c480d497` | `ad37920982d9de1c72196a246a16615bc4fc495f` | `2146453e649c95db8d26e39c16f2a6962e77a7f9` | `2584988c269dd968dd4019192b84eea66e14b2da` |

The recommended Main cherry-pick order is therefore
`fde98b1a -> 66d64fdc -> f675c3d0 -> 6b4f75c4 -> 6436cb58 -> 24cf58a9`,
followed by the docs-only verification record commit.

The following related commits were deliberately excluded:

- `53f04d80fe941928888a54a33b33d96c349df384`: stable patch-id
  `d8f0c4405331553a854e0a1e144bd05e068beaf0` is already present in Main as
  ancestor `790b79066b5c19be568292d27afd7342731044ba`.
- `c00c6442faf74b5f9fcb741fb1f25bac71da96a3`: concurrent alternative
  toolbar-order wrap; superseded by the two verified repair commits
  `f675c3d0` and `6b4f75c4`.
- `8086b330921f4cf3628cc299ac294aa16861a090`: external concurrent report and
  reference-document update; it was not adopted and its report was not used as
  verification evidence.

## Defect history and repairs

Pre-repair probes against the initial grouping layout found horizontal overflow
in the Appearance Toolbar order editor:

- Chrome 158 at 320 px: `.settings-scroll` had `scrollWidth=374` against
  `clientWidth=310`; all 18 rows overflowed their action area by 52.33 px
  (`rightGap=-52.33`).
- Chrome 158 at 360 px: `scrollWidth=374` against `clientWidth=350`; all 18
  rows overflowed their action area by 12.33 px (`rightGap=-12.33`).
- Firefox 156 at 320 px: `scrollWidth=374` against `clientWidth=320`; all 18
  rows had action right edges at 330.47 px versus row right edges at 288 px.

The first repair (`66d64fdc`, integrated as `b8b80496`) allowed
`.toolbar-order-item` to wrap and right-aligned `.order-actions` with
`margin-left: auto`. The follow-up repair (`f675c3d0`, integrated as
`60db4f23`) made `.order-actions` shrink and wrap as well
(`flex-wrap: wrap`, `justify-content: flex-end`, `flex: 0 1 auto`,
`min-width: 0`, `max-width: 100%`) and added structural tests.

The first post-repair browser run then exposed the remaining footer overflow:
the two non-wrapping footer buttons reached roughly 342 px, causing
`scrollOverflow` of 64 px on Chrome 320, 24 px on Chrome 360, 54 px on Firefox
320, and 14 px on Firefox 360. Commit `6b4f75c4` (integrated as `64cb39d3`)
added `flex-wrap: wrap` to `.toolbar-order-footer` and extended the regression
test. The final rerun passed all 18 cases with zero horizontal overflow.

## Final full verification

One complete `npm run verify` gate ran on the final product commit
`8d95e12129dc83c88f3c8fac3afcd945c480d497` and exited `0`
(`logs/12-verify-full-final.log`, `.exit` contains `0`). Cargo used
`CARGO_BUILD_JOBS=4`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_TEST_DEBUG=0`,
`CARGO_PROFILE_DEV_DEBUG=0`, and the shared target directory
`B:/Program/Project/Open/SecPivot/src-tauri/target`.

| Check                            | Result                                                                                                                  |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Prettier and `cargo fmt --check` | PASS; all matched files use Prettier and Rust formatting is clean                                                       |
| `svelte-check`                   | PASS; 0 errors, 0 warnings                                                                                              |
| `check:contract`                 | PASS; 288 TypeScript keys are a subset of Rust and the legacy allowlist holds                                           |
| Vite production build            | PASS                                                                                                                    |
| `test:frontend`                  | 246 test files; 29 suites; 1876 passed, 0 failed, 0 cancelled, 0 skipped, 0 todo                                        |
| Cargo test commands in `verify`  | 3567 passed, 0 failed, 8 ignored across 28 `test result: ok` blocks                                                     |
| `test:rust` core targets         | 1748 library tests passed with 4 ignored, 0 binary tests, 2 Android ACL tests, and 0 doc-tests (1750 passed, 4 ignored) |
| `lint:rust`                      | PASS; `cargo clippy --all-targets -- -D warnings` exited 0                                                              |

The Vite build emitted existing non-fatal `state_referenced_locally`
diagnostics from `src/lib/composables/usePanelLayout.svelte.ts`, a file
untouched by this batch, and the chunk-size advisory. Synthetic Cargo fixture
builds used by individual verify commands emitted unused-import/dead-code
warnings; none failed a command, and the final all-target Clippy gate passed
with `-D warnings`. Earlier logs `10-verify-full-final.log` and
`11-verify-full-final.log` are intermediate diagnostics; only
`12-verify-full-final.log` is the final complete gate.

## Real-browser rendering matrix

The final matrix ran against the Vite preview at
`http://127.0.0.1:4173/settings` using real Chromium/Edge DevTools Protocol and
Firefox WebDriver BiDi sessions. It passed 18 of 18 cases:

| Browser | Version          | Cases | Result   |
| ------- | ---------------- | ----- | -------- |
| Chrome  | `158.0.8127.108` | 9     | 9 passed |
| Edge    | `159.0.4402.55`  | 4     | 4 passed |
| Firefox | `156.0.1`        | 5     | 5 passed |

Coverage included viewport widths 320, 360, 400, 480, and 720 px at 900 px
height; dark and light themes; default font sizes
`{base:14, secondary:11, cardTitle:13, cardPreview:11}` and large sizes
`{base:20, secondary:16, cardTitle:18, cardPreview:16}`; `en` and `zh-CN`; and
DPR 1, 1.25, and 1.5 to simulate 100%, 125%, and 150% zoom. The 18 cases
measured 324 `.toolbar-order-item` rows (18 per case) and hit-tested the center
of 1980 row controls (108 per case) plus 36 footer buttons (2 per case):

- Hit-test failures: 0.
- Maximum scroll, card, row, action-area, and footer horizontal overflow: 0 px.
- Actual right gap for every row's action area: 11 px.
- `.toolbar-order-item`, `.order-actions`, and `.toolbar-order-footer` all
  computed to `flex-wrap: wrap`.
- Chrome and Edge serialize `justify-content: flex-end` as `flow-end`; Firefox
  serializes `flex-end`. Geometry checks measured actual right alignment in all
  three engines.
- Footer buttons occupied two rows in the 320/360 px English default and large
  cases, and one row at 480/720 px and in 320 px Chinese large cases. Every
  button remained contained, nonzero-sized, and hit-testable.

The matrix produced 36 screenshots under `screenshots/`: one main view and one
footer view for each of the 18 cases. Key reviewed images include
`chrome-320-dark-en-default.png`,
`chrome-320-dark-en-default-footer.png`,
`chrome-320-light-en-large.png`,
`chrome-320-dark-zh-large-footer.png`,
`firefox-320-dark-en-default-footer.png`, and
`edge-320-dark-zh-large-dpr150-footer.png`.

## Real pointer and keyboard interaction

Chrome, Edge, and Firefox each passed all 8 interaction steps (24/24 total)
using actual browser input dispatch rather than DOM `.click()` calls:

1. Pointer Move down reordered the first toolbar row and updated
   `localStorage.toolbarFullOrder`.
2. Pointer Move up restored the prior order.
3. Pointer Visibility toggle changed `aria-checked` from `true` to `false` to
   `true` and persisted `toolbarItems.newEntry`.
4. Pointer Divider toggle restored state and persisted
   `toolbarFullSeparators`.
5. Pointer Left/Right side buttons switched the active side and persisted
   `toolbarSides.newEntry`.
6. Keyboard Enter activated focused Move down and reordered the row.
7. Keyboard Space activated focused Move down and restored the order.
8. With visibility switched off, reload kept it off when Toolbar reopened, and
   switching it back on restored `true`.

Chrome and Edge used CDP `Input.dispatchMouseEvent` and
`Input.dispatchKeyEvent`; Firefox used BiDi `input.performActions`. Firefox was
run headed so `document.hasFocus()` was `true` and native Enter/Space button
activation matched normal use.

## Environment limits and scope

- The rendered matrix exercises the real browser engines against the Vite
  `/settings` preview. It does not render inside the native Tauri WebView or
  exercise native shell commands, so it complements rather than replaces the
  Rust and contract checks in `npm run verify`.
- DPR changes simulate zoom at a fixed CSS viewport, where physical pixels are
  CSS width multiplied by DPR; they are not an operating-system display-scale
  test.
- Firefox keyboard activation required a headed window because its headless
  session does not report document focus.
- The static `html lang` attribute remained `en` in all preview runs. The
  `zh-CN` cases are verified from the actual rendered localized navigation and
  control labels.
- The verification record commit is documentation only. It was checked with
  Prettier and `git diff --check`; product tests and the full gate were not
  rerun for a docs-only change.

## Evidence

All current-run evidence is retained under:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/settings-grouping-redesign-verification-20261218-v1`

Key files:

- `artifacts/01-source-identity.json`,
  `artifacts/02-final-product-identity.json`,
  `artifacts/integration-commits.json`,
  `artifacts/main-cherry-pick-order.json`, and
  `artifacts/verify-summary.json`: machine-readable commit and gate records.
- `artifacts/render-matrix-results.json` and
  `artifacts/run-render-matrix.mjs`: full 18-case measurements, interaction
  steps, and runner.
- `screenshots/`: 36 PNGs (18 main and 18 footer captures).
- `logs/01-pre-repair-chrome-probe.log` and
  `logs/02-pre-repair-firefox-probe.log`: initial overflow measurements.
- `logs/03-post-repair-render-matrix.log`: intermediate footer-overflow
  discovery.
- `logs/05-post-repair-render-matrix-final.log` and `.exit`: final 18/18 browser
  matrix.
- `logs/12-verify-full-final.log` and `.exit`: final complete `npm run verify`
  gate.
