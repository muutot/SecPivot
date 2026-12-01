# Display fonts94–96 verification

The bounded standard/password font implementation has combined evidence for all
27 canonical verification stages. Only one full `npm run verify` was attempted;
it stopped at the existing native Bitwarden bounded oracle. Passing stages were
retained, and only uncovered stages plus the exact original oracle ran afterward.
No product code needed a repair after the source freeze.

## Frozen source and receipts

Source: `C:/Users/admin/.codex/worktrees/display-font-options/SecPivot`, baseline
`37179851895e912a9f1381cf7353e837220a763a`, including six new frontend font test
groups, two new native font groups and owned formatting. At verification sealing, all971 frozen files
matched the live source byte for byte. Subsequent documentation edits are
independently closed by a Markdown-only check; the888 non-Markdown files remain
subject to the original frozen-byte comparison. This freeze excludes MRU97–99 and
text conversions100–102.

Evidence is retained under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/display-font-94-96-final-gate-20261202-v1/`.

| Receipt                    | SHA256                                                           |
| -------------------------- | ---------------------------------------------------------------- |
| freeze.json                | 9413ae2ba9ea9cec04a2ad96b633e12222d863555f3e5b59f1e44efc17ab5f29 |
| composite-coverage.json    | 34bda4271bd29b1436fa7f02b8a9e8929dfe642ebc838390256d5dd9c05511bb |
| gate-receipt.json          | dd246bba1e8be1a008bcecf5028bf3b6959bb100488740e3481438e96dfde11d |
| ui-results-v4/receipt.json | 2e64f64cd200ba940693d5245514582f6b2056c8c97b2920468e327957d3c4e9 |

## Results

- Frontend1006 passed, including six new groups covering strict fallback,
  independent defaults/reset, persistence/fresh reload, bootstrap/stale tokens,
  standard-size precedence and cross-window storage fallback.
- Native initial1389 pass/1 fail/3 ignored; the two new config/font groups passed.
  The unchanged Bitwarden oracle passed in exact isolation using the original
  executable, assertion and100ms boundary. Composite ordinary entries1390 include
  two default credential opt-out entries:1388 ordinary non-provider tests were
  fully exercised. Only three empty-path credential rejection assertions executed;
  nonempty path/provider branches and live credential round-trips were not covered.
- ACL2 passed. Binary/doc targets succeeded with zero tests. Native Clippy and all
  other canonical stages were completed without another full verification run.
- Actual frozen bootstrap/settings/font cards and password components passed24
  synthetic cases across light/dark/custom, English/Chinese and1280/320px. Computed
  font properties, enabled/disabled/reset, base slider restoration, masks/reveal,
  detail/table/history/master/editor/protected fields and ordinary code/OTP/
  attachment typography were checked. No page errors or horizontal overflow were
  reported; four representative screenshots were visually inspected.
- Existing replay29 and complete options command selectors38/30 passed.

## Retained failures and scope

The native first failure remains in `full-single-verify.log`. The isolated
original executable SHA256 is
`2c707a460ea59d36c0b9483c6b96318d9b695c55dfb0563cb6c6ead6aa4dfc15`;
`original-native-oracle-v1/isolated-result.json` has SHA256
`f1d8ed5073c26ec573713ddfed19400979082a8f76a411e5f735376c3633f70d`.
This does not establish the cause of the initial intermittent failure.

UI v1–v3 failures are retained: wrong range selector, translated reveal/hitbox
selection and incomplete synthetic HistoryDiff data. V4 corrected preview
selection/data only. No assertion relaxation or product repair followed the
freeze. The composite receipt lists each failure and all continued log hashes.

The UI ran actual components in fresh headless Chrome with synthetic IPC and
vault metadata. It used public samples and masked synthetic passwords, without
real vaults, providers, shared clipboard, OS input or external actions. Native
WebView, installed fonts/glyphs, arbitrary family names, point/unit/DPI,
underline/strikeout, complete AceFont/client semantics and all-platform behavior
remain unverified. Broad TODO items remain partial.
