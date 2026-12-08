# Batch convergence verification — 2026-12-08

The final product composition has passing evidence for all 29 canonical verification stages. This is a composition of actual affected executions and source-matched retained successes, not a fresh full-library or full-verify run. The frontend build required two attempts: one environment failure and one successful continuation.

## Source and execution boundary

Product source `819e1763a1c5a988e2ac68f5aa4d76e14b10b5f2` has tree `438daf90b9903317b3f3a24b6335a1dfc9f3c0ba`, exactly matching frozen Main `9a1471de134ef407a8757b94e394d17fd155091a`. `freeze-v2.json` records the complete 1584-file Git/checkout/archive agreement and the same 65 locked dependency manifests.

The complete Main `9966f3195b07d0d5248df2af7f0f571ad95a1810` archive repair was subsequently cherry-picked as `7b68d627`. Its strict recovery-manifest JSON override and two manifest/document updates change no production, fixture or build input. This report and two repaired documentation tables are the only further verifier changes. Main's unrelated existing local files remain outside the frozen source.

Evidence is under:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/batch-convergence-gate-20261208-v1`

## Actual continuation and retained coverage

| Scope                      | Final evidence                                                                |
| -------------------------- | ----------------------------------------------------------------------------- |
| Metadata library           | 23 actual PASS                                                                |
| Explicit file entry values | 5 actual PASS                                                                 |
| Auto-Type replay           | 42 Windows + 1 alternate-platform actual PASS                                 |
| Auto-Type values commands  | 15 actual PASS                                                                |
| Idle exit                  | 22 Windows + 8 alternate-platform actual PASS                                 |
| Clipboard write            | 31 actual PASS                                                                |
| Native library union       | 1714 distinct registrations: 1710 PASS, 4 ignored artifact emitters           |
| Frontend                   | 1830 distinct retained PASS; G5's 12 repeated settings tests already included |
| Type/contract checks       | Retained actual G5 PASS with exact frontend/config inputs                     |
| Clippy                     | Actual final all-target PASS                                                  |
| Formatting                 | Initial whole PASS, final Rust PASS and scoped documentation/config PASS      |
| Build                      | 2 attempts, 1 final successful production build                               |

`canonical-composed-acceptance-final-v1.json` maps all 29 stages to exact receipts and closures. `native-distinct-union-v2.json` replaces only affected names and adds the two new registrations to the previously executed native union. The old full-library execution, remaining bin/ACL/doc target receipts and original failures remain intact. Unchanged scopes are not rerun or counted twice. Idle fixture registrations filtered by its canonical script are not reported as newly executed successes.

The G5 frontend log contains 12 successes. Its original summary misread Node 24's spec reporter as TAP. The corrected metadata receipt preserves the original receipt/log; no test or fixture was changed and no additional frontend groups are counted.

## File URI results

The final complete native metadata probe compares 28 inputs and 156 selectors against unchanged extracted KeePass helpers executed by Windows PowerShell 5.1 / System.Uri: **154 exact values and two explicit compatibility differences**, with no policy reclassification.

All original nine convergence inputs / 81 selectors now agree exactly. The original six G5 file PATH/QUERY failures and the later percent-slash PATH failure are closed by the actual repair continuation. Their original JSON comparisons and logs are preserved.

The two remaining differences are:

| Input / selector                        | Native            | Official   |
| --------------------------------------- | ----------------- | ---------- |
| `file:///C:%2FSynthetic/a` / PATH       | `/C:/Synthetic/a` | empty      |
| `ws://example.com/a%2Fb%5Cc%2Ed` / PATH | `/a%2Fb%5Cc%2Ed`  | `/a/b/c.d` |

These remain TODO compatibility boundaries. This report does not claim complete System.Uri or Spr parity. The original G5 190-input / 1542-selector comparison, historical differences, bounded refusals and character-budget differences remain preserved.

## Rendered layout and build

Actual `SettingsDialog` and `AutoTypeSettingsPanel` rendering passes 34 matrix cases plus four scroll/description cases. Coverage includes standalone/composed modes, English/Chinese, dark/light/custom/liquid themes, 1280/760/320-pixel widths, short windows and enlarged text. Notes/actions do not overlap, cards do not overflow, labels are not clipped, and actions remain fully reachable by scrolling. Representative Tab/Enter, Cancel, Apply, busy and error flows pass. Narrow Chinese and enlarged English screenshots were inspected. The verifier-owned preview server was stopped.

The first build failed with Rolldown `INVALID_OPTION`: the C-drive worktree's dependency junction resolved into B-drive SvelteKit sources, producing an invalid absolute-drive entry name. `build-v1.log` and its RED receipt remain. The successful `build-v2` runs from the already byte-exact B-drive Git archive snapshot with the same locked dependency installation. No production source changed and no successful product scope was repeated. The reusable environment rule is to keep the build source snapshot and resolved dependency root on the same drive.

`production-artifact-manifest-final-v3.json` and `production-artifacts-final-v3.tar` preserve all 86 actual client/server/static output files. This is the Vite frontend production build; native compilation is evidenced by the affected tests and all-target Clippy. Native packaging and the GitHub extreme release profile are not claimed.

The original idle fixture compiler RED from a duplicate `platform` module remains in `idle-exit-v1`. The repair reuses the existing module, preserving the trap and complete prior assertions. Final affected execution passes. The two focused repair documents needed table alignment only; their complete cells, prose and code blocks remain unchanged.

## Limits

Layout uses installed headless Chrome and synthetic IPC. No real vault, password, master key, shared OS clipboard, OS keyboard injection, provider, native WebView/IME, full-client interoperability, Android runtime or release packaging was exercised. The global database change journal remains a recoverable draft with an open TODO. Root separately owns archive restoration and TODO/reference closure; this report checks no broad TODO.

`key-evidence-final-v1.json` records the final source, build, comparison, distinct union, layout, scoped format and original-failure receipts by size/SHA256.
