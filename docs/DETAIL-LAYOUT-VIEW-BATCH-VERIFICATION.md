# Detail layout and View batch verification

The fixed detail/View batch has bounded composed passing evidence after two actual UI repairs and one independent test-fixture repair. The only full verify passed on the formatter baseline. The later repaired product has affected formatting/type/frontend and actual-component evidence; its final assembled build belongs to the next Columns/Sorting batch. No broad TODO is checked.

## Frozen sources and execution boundaries

| Source                                  | Commit                                   | Tree / freeze                                                                                                             |
| --------------------------------------- | ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Original Main                           | ace9b0c4d6b74bb2b6d8799a8195b586c15dba47 | 6cb07afe29b8250671397a174e25068c6c1b4803                                                                                  |
| Original Root                           | 3aef49bfc2393d1c4da99d75448ae0443898b873 | integration receipt preserved in the ledger                                                                               |
| Sole formatter / full verify            | d8f26bf2cc4a64f7946a86a3d07a0c7925cc7acf | 546f13af5b281af5a566af299f08e6ce0beaddb2; freeze SHA-256 646c92a6036abc573b50b4f489cf56ecc230e62a03e7ea290f4492a411299307 |
| Repaired product and formatted fixtures | 909f3eb25b7599444ea23b78f3c011e52e235fe8 | 57aa2e950e76ff545b7e76e770df32f9af0170a3; freeze SHA-256 4f48af2645f813021209d33b5dda19f0eb75f1908e7edce3cbda24173a98d639 |
| Final attribute fixture repair          | a50a06716437cbf37f1f1659249a2b81a8700e4c | 545a1babc0030b5978ad4edb111cf912a104bf5d; freeze SHA-256 c02ccbd6e3e1ccb3e0dda2cd6b4acb5ee253c6ef362361f3491f9ae6eeba32d5 |

The fixed source excludes all later Configure Columns, sorting menus and persistence work. Complete repair commits are integrated with `cherry-pick -x`; no product fragments are scattered into Root/Main. Source counts are 1,354 original, 1,357 repaired and 1,358 final fixture files. Every archive member was compared byte-for-byte with its Git blob using `cat-file --batch`, and tracked source hashes were checked around execution.

Product execution uses the B drive snapshots and B dependency junction. All 65 installed package versions and actual package roots were rechecked against the committed npm lock. The package lock SHA-256 is `a3a813d9c708cd054466fe8e20791dba2137ab4888b3f582a5a0ffdd7be2c6af`; Cargo lock is `63cfd640f8c4bf8aaa7fadef93e2c4fe63065aa08e9b61a4c907d5051af33e28`; installed lock is `1fa96d0c21cc0746cb3182815907179a674db4cbc2edbc1f856ee2f190c53981`.

`CARGO_BUILD_JOBS=1`, `CARGO_NET_OFFLINE=true` and `CARGO_TARGET_DIR=B:/Program/Project/Open/SecPivot/src-tauri/target` remain the native boundary. TEMP/TMP are on B for this batch. Credential and clipboard live opt-ins are unset. All UI IPC, vaults, session IDs and values are synthetic; no user vault, real provider, OS input or shared clipboard is used.

## One full verify and affected continuation

The original `npm run verify` ran once from 2026-12-04T07:09:36.582Z to 07:30:45.844Z and returned 0. All 29 canonical stages passed, including the single `npm run build`. Its SSR/client output is two phases of one build invocation. The retained log SHA-256 is `8b5a94a9700dc43fb4fd2b7d636f22a12e68de0008a96300409a8ea0867bc93a`; the corrected 29-stage matrix SHA-256 is `9aa67fd623c36fcc79247859d5ce1dfbca5cbdf2145549cda5f76deeed2423b2`.

The original frontend summary is 1,528 passes in 202 files. Rust reports 1,560 raw passes and four ignored synthetic artifact emitters, plus the separate two ACL passes. Default credential/clipboard guard invocations are not live provider or clipboard acceptance. Clippy and all complete native command stages pass. The three actual native detail-config normalization, legacy/malformed load and real save/reload groups pass without reusing a browser model.

After the UI repairs, only six repair files were formatted. Product CSS/controller bytes did not change in that formatter; two fixtures received line wrapping in `909f3eb2`. Their affected format check and `npm run check` pass. Nine complete affected frontend files ran 88 groups: 85 pass and three new fixture groups fail before assertions because the reader omitted the modern single ExpressionTag attribute form. The independent one-line fixture repair preserves every original group/assertion and complete production callback. Only those three original failed groups run again, and all three pass. The original failure receipt/log remains unchanged. No unrelated successful group, full suite, build, Rust stage or successful product check is repeated.

Final distinct composed frontend coverage is 1,553 groups: the original 1,528 plus 18 real-controller viewport/content boundary cases and seven detail-content groups. This is composed evidence, not a new full-suite run on the final source.

Both original and affected Svelte checks report zero errors and two existing warnings for the focused `span role=separator` element. Actual separator keyboard behavior passes, but these warnings and untested assistive-technology/native behavior remain recorded. The existing vendor warnings are retained.

## Actual product failures and repairs

At viewport 721px, the shell borders leave the measured main content at 719px. CSS displays the desktop separator, but the original controller used content width for admission and refused ArrowUp/other resize intent. The independent repair changes only desktop admission to `window.innerWidth > 720`, leaving content bounds, ownership, pointer identity, cancellation and persistence bodies intact. The original four dark/light and EN/ZH failures remain in the v4 receipt.

The original 220px bottom pane gave the fields a zero-height viewport because the notes surface retains a 140px minimum. The 33px mobile and 55px desktop short panes also clipped header/tabs/body with no reachable overflow path. Four direct original content oracles fail. The independent scoped CSS repair lets the outer detail surface scroll, preserves natural nonshrinking header/tabs/fields/body and wraps complete tabs. The complete original script/markup and notes behavior remain unchanged; normalized pre-style SHA-256 is `2b046e49da2a52bae47972dab0913ed7ae52d84a501ceb3364ef3d936dc88762`.

The theme gate adds no palette/token aliases or replacement controls. Existing compact field metrics, semantic surfaces, notes minimum and inner long-text scrolling remain. The four source-protected user paths retain their frozen bytes; Root owns preservation of its separate user changes and pnpm lock.

## Actual-component acceptance

The repaired product runs through complete frozen Page/Layout/Toolbar/Table/EntryDetail/controllers and actual JS settings/vault/bootstrap bodies. Observation hooks and synthetic native IPC are the only added seams. Headless Chrome supplies actual mouse, touch, keyboard, pointer capture and rendered tab handlers.

| Purpose                     | Executed evidence                                                                                                                                                                                                                                                                                                       |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Original workspace geometry | 20 theme/locale/width/height scenes, including toolbar/two-tab/header/main/status chains, hidden/right/bottom tracks, actual entry-table scroll and bounded View cascades; only purpose-matched unchanged support is reused                                                                                             |
| Repaired content            | 40 scenes: dark/light x EN/ZH x 320/720/721/1280, both right/bottom, plus short mobile/desktop and large-font scenes; 40 pass and 80 final content images                                                                                                                                                               |
| Content interaction         | Real wheel and hit testing reaches Username, Password and last actual field, Metadata/last UUID, Attachments and History empty content, all four tabs, Notes view/Enter-to-textarea focus and header Collapse; original positive-field-viewport/body-inside oracles remain                                              |
| Separator keyboard          | All four originally failed 721px scenes pass Up/Down, Shift50, Home/End and cross-axis refusal; successful keyboard work is not repeated while completing the later menu                                                                                                                                                |
| View topmost                | Four previously incomplete 721px scenes pass only after actual pending config ACK plus Svelte settlement, with four menu images; settings bootstrap observes synthetic `set_always_on_top` and config persistence                                                                                                       |
| Pointer lifecycle           | Eight theme/locale x 721/1280 scenes have composed passes for right/bottom owned release and one save ACK, foreign pointer refusal, real CDP touchCancel, actual capture loss, placement ABA, rendered tab/service A-B-A, keyboard takeover, viewport cancellation and group save; 24 purpose-matched supporting images |
| Appearance settings         | Ten complete core scenes pass independent right width/bottom height, actual RadioGroup keyboard/touch/mouse choice, topmost toggle, synthetic IPC/save/reload; six ambiguous Chinese Close locators are completed in a header-scoped continuation; 20 supporting images                                                 |

Appearance/settings evidence is reused only after comparing 227 unchanged source blobs and rechecking all 65 B package roots/versions. It does not certify changed detail content or upgrade the pre-repair build.

Eight representative repaired images were manually inspected across normal right/bottom, 721px, mobile, short desktop, dark/light and enlarged fonts. A 33px pane necessarily shows only a slice at a time; actual wheel/hit traces establish complete reachability. The corrected layout retains the compact shell and bounded status chain instead of requiring simultaneous display of every section.

## Retained failures and harness boundaries

All original failures and inputs remain in the immutable artifact inventory. The actual 721px and inaccessible-content REDs are not relabeled as passes. Their successful repairs have separate source-bound receipts. The new attribute fixture keeps its original three failures and separate three-pass continuation.

Earlier emitters with syntax errors never started the product. The first UI launcher used inconsistent ports and executed zero cases. Earlier menu continuations corrected checked-leaf roles, actual hover/click cascade behavior and the real `.entry-table` scroll owner rather than weakening production gates. The six Chinese settings Close failures occur after all core setting assertions and are resolved by selecting the actual header close control.

After the repaired 721px keyboard assertions passed, pending settings persistence retired an open captured View menu. The timeout remains; only the incomplete topmost chain continues after actual flush/tick. The first gesture capture-loss oracle inspected before Chrome processed pending pointer capture. The timeout/assertion remains; continuation sends a real next mouse move, observes the actual `lostpointercapture` event, and retains the original cancellation/no-save oracle. Successful right/bottom/touchCancel stages are not rerun.

## Evidence inventory and remaining boundary

Primary inventory: B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/artifact-ledger-v2.json

SHA-256: 97abf185ff84b1ede01252cd66920760241091297cb1c3ab4985198612bd05f0

The primary v2 ledger contains 573 hash/size records, 337 retained UI images and 86 original sole-build files. Every entry was rechecked with zero mismatch. V1 is retained because its first classification included two static build PNGs among UI images; v2 corrects only classification. Retained images include failures and transient harness support, so 337 is not an accepted-image count. The current detail-content acceptance is the 80 purpose-matched images with 40 passing scenes.

Execution summary: B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/affected-repair-v1/execution-summary.json
Manual visual review: B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/affected-repair-v1/manual-visual-review.json
Settings byte/dependency reuse: B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/affected-repair-v1/settings-evidence-reuse.json

The sole build belongs to the original formatter source and cannot certify the later two product repairs. The next latest-Main Columns/Sorting batch must include their final bytes in its own single assembled build. No native WebView, actual OS topmost, live vault/provider/input/clipboard, packaged release, screen-reader or full-client parity is claimed. These boundaries and broad TODOs remain open.
