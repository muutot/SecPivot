# Settings and toolbar grouping verification — 2026-12-17

Status: **BLOCKED / not accepted**. Frontend tests, rendered UI, contract,
formatting, type checking, production build, Rust library check and library
Clippy pass. The final Rust test target fails to compile, so the six focused
toolbar/config tests never execute.

## Source boundary

- Integration base: `c2a6b0ac4a47312775eb02b7d4a915cbd526fef5`.
- Batch commits: `e8ca0b30ad147fe8c76e78626f9498c4524ccbdc`,
  `82c50f24f9c2c46e1fc658e4d231d3f429999fcb`.
- Repair cherry-pick `f288679a9a3fa92c1dc56ccb59f6bb02102bdcc4` is
  `bbed1884200fd68bb75f08ebf868be91e8de2fbf`.
- Verified checkout:
  `C:/Users/admin/.codex/worktrees/settings-toolbar-grouping-verifier-20261217/SecPivot`
  (physical path under `B:/Cache/admin-codex/worktrees/...`), branch
  `codex/settings-toolbar-grouping-verifier-20261217`, HEAD `bbed1884`.
- The verifier made no product or test edits. Main's unrelated dirty
  `src/lib/styles/settings-shared.css` and documentation edits were not used.

Evidence is retained under:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/settings-toolbar-grouping-verification-20261217-v1`

## Command results

| Check                                                           | Result                                                   | Evidence                                                   |
| --------------------------------------------------------------- | -------------------------------------------------------- | ---------------------------------------------------------- |
| `npm run test:frontend` on `82c50f24`                           | Initial failure: 1856/1857; migration idempotence failed | `logs/01-frontend-tests.log`, `.exit`                      |
| `npm run check` on `82c50f24`                                   | PASS                                                     | `logs/02-svelte-check.log`, `.exit`                        |
| `npm run check:contract` on `82c50f24`                          | PASS                                                     | `logs/03-contract.log`, `.exit`                            |
| `npm run build` on `82c50f24` from physical `B:` path           | PASS; see build-path note below                          | `logs/04c-build-physical-b-path.log`, `.exit`              |
| `npm run format:prettier:check` on `82c50f24`                   | PASS                                                     | `logs/05-prettier-check.log`, `.exit`                      |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`     | PASS                                                     | `logs/06-cargo-fmt.exit`                                   |
| `cargo test ... config::toolbar_visibility_tests` on `bbed1884` | **FAIL: exit 101, test target compile error**            | `logs/08-rust-toolbar-visibility-tests-final.log`, `.exit` |
| Affected frontend suites on `bbed1884`                          | PASS: 17/17                                              | `logs/09-frontend-affected-tests-final.log`, `.exit`       |
| `npm run check:contract` on `bbed1884`                          | PASS: 288 TS keys contained in Rust                      | `logs/10-contract-final.log`, `.exit`                      |
| Prettier on repair files                                        | PASS                                                     | `logs/11-prettier-repair-files.log`, `.exit`               |
| `cargo fmt -- --check` on `bbed1884`                            | PASS                                                     | `logs/12-cargo-fmt-final.exit`                             |
| `npm run check` on `bbed1884`                                   | PASS: 0 errors, 0 warnings                               | `logs/13-svelte-check-final.log`, `.exit`                  |
| `npm run build` on `bbed1884`                                   | PASS                                                     | `logs/14-build-final.log`, `.exit`                         |
| `cargo check --lib` on `bbed1884`                               | PASS                                                     | `logs/15-cargo-check-lib.log`, `.exit`                     |
| `cargo clippy --lib -- -D warnings` on `bbed1884`               | PASS for the library target                              | `logs/16-cargo-clippy-lib.log`, `.exit`                    |
| Full rendered UI audit on `bbed1884`                            | PASS                                                     | `logs/17-ui-audit-final.json`, `ui-results.json`           |
| `npm run test:frontend` on `bbed1884`                           | PASS: 1857/1857 in 82.1 s                                | `logs/18-frontend-tests-final.log`, `.exit`                |

The initial `04-build` and `04b` attempts failed before product compilation
because the C-drive `node_modules` junction resolved into B-drive SvelteKit
source entries. Running from the physical B-drive path with a local dependency
copy resolved the environment error without source changes. All later build
and test evidence used that physical path.

The initial full frontend failure on `82c50f24` is preserved in
`logs/01-frontend-tests.log`: the one-shot migration test expected an
explicit sanitized list not to be promoted on the second normalization pass.
Repair `bbed1884` added the persisted `toolbarDividerMigrationDone` /
`toolbar_divider_migration_done` marker. The complete frontend suite then
passed 1857/1857 on the repaired checkout.

## Blocking Rust test failure

`cargo test -j 1 --manifest-path src-tauri/Cargo.toml
config::toolbar_visibility_tests -- --nocapture` fails while compiling the
test target with exit code 101:

```text
error[E0425]: cannot find function `legacy_default_toolbar_full_order` in this scope
  --> src\config\toolbar_visibility_tests.rs:240:47
```

Line 246 uses the same unresolved name. `src-tauri/src/config/settings.rs:374`
defines `fn legacy_default_toolbar_full_order()` privately, so the sibling
test module cannot call it. The failure is present in `82c50f24` and remains in
`bbed1884`.

The production library remains compilable: `cargo check --lib` and
`cargo clippy --lib -- -D warnings` both pass. Their logs contain three
warnings from the vendored `keepass-0.13.22` dependency, which Cargo caps for
dependencies; no project-library error was reported.

Because test compilation stops the test binary, none of the six tests in
`toolbar_visibility_tests` executed. `npm run lint:rust`
(`cargo clippy --all-targets -- -D warnings`) is likewise blocked by the same
test-target error. A repair commit must expose or relocate the legacy fixture
helper, then rerun those six native tests and the all-target lint.

## Rendered UI audit

The final browser audit (`ui-scripts/audit-ui.mjs`) rendered the actual
`SettingsDialog`, `AppearanceSettingsPanel`, `AppToolbar` and More menu through
the Vite browser demo with synthetic demo data. It completed with zero runtime
exceptions, zero console errors and seven assertion groups passing.

### Settings panels and layout

- All 22 settings panels were measured in Chinese and English on 1280×820
  dark mode: 44 wide-layout measurements.
- The conditional Appearance · Theme measurement with list separators off
  keeps only the Theme colors heading; one additional measurement.
- All 22 panels were measured at 640×800: 22 narrow/drawer measurements.
- Total settings measurements: 67.
- Every panel has exactly one `<h2>` (`margin: 0`), every group heading is a
  direct-child `<h3 class="settings-group-heading">`, no extra `h1/h4/h5/h6`
  exists, and the declared heading order matched for every panel and locale.
- `--settings-content-max` is `864px` on every measurement. Symmetric side
  padding is `124px` at 1280 width (854–864px measured content width depending
  on the 10px vertical scrollbar) and `18px` at 640 width. Grid gap is `8px`.
- Dialog, scroll container, document, direct-child left/right and card internal
  horizontal overflow are all `0` across wide and narrow measurements.
- The 640px drawer opens from the nav toggle, closes after selecting any
  panel, reopens from the toggle, and closes from its backdrop.

### Themes, short-window scrolling and keyboard

- Five theme states were inspected on both Appearance · Theme and Appearance ·
  Toolbar: `dark`, `light`, `custom`, `liquid-dark`, `liquid-light` (10
  measurements). The custom theme applied `settingsBg #123456`,
  `accent #ff00aa` and `cardBg #1a2b3c` to computed root tokens.
- At 1000×440 with a 20px base font, Appearance · Toolbar, Security · Master
  key, Database and Integrations · Auto-Type are vertically scrollable and
  their final content remains reachable (last child visible after scrolling to
  the bottom).
- Real Tab traversal reached controls inside `.settings-scroll` and scrolled
  them into view (`scrollTop` advanced to 178 after 13 Tab steps).

### Toolbar, More menu and migration

- Default toolbar: left
  `newEntry, save, saveAs, |, lock`; right
  `toggleDetail, |, securityReport, exportMenu, |, appSettings, |, moreMenu`.
  No trailing or consecutive dividers.
- Custom/pinned state hides lock and export, pins similar-passwords, and
  leaves only dividers with a following visible button. A visible Close
  Database button after the left list keeps the `saveAs` divider.
- Folded toolbar renders no business actions or dividers, keeps search, shows
  More on the right, and exposes New entry and Save recovery leaves in More.
- All four More-menu states have six canonical groups, five separators, no
  leading/trailing/consecutive separator, and correct dynamic membership when
  checks are pinned or export is hidden. Reversing `toolbarOrder` leaves menu
  item order unchanged.
- Legacy default pair `(legacy order, ["saveAs"])` migrates once to grouped
  defaults and persists `toolbarDividerMigrationDone: true`. An explicit
  legacy-order list with extras sanitizes to `["saveAs"]`, writes the marker,
  survives reload and does not promote to grouped defaults.
- Nineteen final screenshots were captured under `screenshots/`; representative
  wide, narrow, short-window, theme, toolbar, More-menu, folded and migration
  scenes were visually inspected.

The audit harness itself was corrected during verification for uppercase
heading text, the 160ms drawer visibility transition, full-default fixture
seeding, and pinned checks being absent from More. Those were harness-only
corrections; no product source or test file was changed by the verifier.

## Limits

The UI audit uses headless Chrome against the browser demo fixture with
synthetic settings and vault data. It does not exercise a real vault,
credentials, native WebView, OS input/clipboard, providers, packaging, or
whole-process resource behavior. The Rust result is limited to library
compilation and library Clippy until the test-target compile error is repaired.
No TODO is closed by this report.
