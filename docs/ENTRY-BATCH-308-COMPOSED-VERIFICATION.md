# Fixed entry report batch: composed verification

## Source and integration boundary

This acceptance covers 308+ through Main `a3064f8d08722bf828c73faeaa841c71d6b9bca0`, tree `b951c80e36d4760948214bfd4200fd46de27bad2`. Root at dispatch was `51670c363f85cc5bcd01a6ea2f58d999a47a0d91`. Later website-field, compact import-status, history-count and history-events work is excluded. No broad TODO item is closed by this record.

The immutable B-drive archive contains 1324 tracked files checked against their Git blobs. One unified formatter produced 22 tracked path changes, committed as `550c213baf0194f1ee5ef64c8631d067f1ca8006`. The executable `freeze.json` SHA-256 is `bb2c96a5ac39f84687962768da23593e7a0b4d1d1ebb70333f7d72770933d371`; archive baseline SHA-256 is `21897b0166da316b9bbdeb9774fb00118d0a9866c5d7a9d184ec42265a195402`.

The two original fixture failures were repaired in independent complete commit `bd6b4dac86167917c1351a4ca5093547a9511bbb`, cherry-picked with provenance as `d5a08843f7f92a63d55da0fc6aa962d5e78a3a3a`. Related fixture/document formatting is `5baa1e0ca3726771a7cbe913081a60d8ab673fd5`. Those repairs change fixtures and their dedicated document, not production behavior.

## Composed gate result

Exactly one `npm run verify` and its one product build ran. Provenance gates, full formatting check, Svelte check (zero errors and warnings), DTO contracts and build passed. The original frontend stage registered 1480 tests: 1478 passed and two fixture failures stopped orchestration. Its RED receipt and log remain unchanged; log SHA-256 is `756ab529c0a2cfbbc33a6ada1f330f5c1d95b549a1b098e2e7e91f7e8c71da03`.

All 21 previously unexecuted canonical commands then passed once, including native specialized contracts, options, main Rust and Clippy. Main Rust passed 1548 tests with four declared ignored cases; Android ACL passed two more. The repaired complete accessibility and table files passed 9 + 5 = 14 groups with their related format check. These 14 include replayed accessibility successes; do not add them blindly to the original 1478. No full frontend, build or successful native suite was rerun.

## Actual component and native observations

Complete frozen Layout/Page/EntryTable components were compiled and mounted in headless Chrome with synthetic IPC. Eight dark/light, English/Chinese, 320/1280 px scenes exercised modified, size, quality, similarity-pair and similarity-cluster reports, both saved and automatic layouts and visible/hidden Title. The metric stays first, visible Title stays second, hidden Title stays hidden, report drag cannot reorder the projection, and repeated similarity occurrences retain group/value cells. These observations retain 160 report images.

Two mounted 320 px table scenes exercised foreign pointer refusal, owning pointer cancellation, owner null/object/null retirement and shared horizontal scrolling. Four additional dark/light scenes exercised resize/drag order A-B-A retirement, drag cancellation/owner retirement and same-session `vault.applyChangedFile` epoch replacement. Old phase callbacks, old import results and retired gestures did not revive state or persist layout. All recorded document/menu geometry checks passed without document overflow.

UI v1 preserved eight import timeouts caused by its synthetic setting leaving `showImportStatusDialog` disabled while its IPC expected a Channel. Already successful report/table observations were retained. Only the unexecuted enabled-import portion was continued in v2: all eight scenes passed reading/parsing/applying, malformed/backward refusal, completion and late callback suppression. Across v1/v2/v3, 202 images remain, including failure captures.

Three added private native groups exercised complete 1PUX/Bitwarden/XML workers using actual pinned Tauri Channel serialization, success and real callback-error paths, extension/read/parse/session refusal and 1PUX busy admission. The separate generated-command fixture passed 12 semantic admission/cleanup cases with production CommandArg/Channel/serde/macro bytes and product lock versions. See `NATIVE-IMPORT-CHANNEL-COMPOSED-EVIDENCE.md` for instrumentation limits.

## Evidence and limits

The final ledger is at `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-308-current-gate-20261204-v1/final-evidence-v1/final-evidence-ledger.json`, SHA-256 `ec6df33759d8010820b69465844a7625c783a2868c09a8c4b9ceda2b2c5e79a2`. Its 78 artifact records include original failures, affected/unexecuted receipts, complete image receipts, source freezes, dependency receipts and native instrumentation boundaries.

Frozen source, installed lock, private fixture and registry drift checks are empty. The actual 65 installed package roots match committed versions. Main user `pnpm-lock.yaml` remains SHA-256 `605b9b41b75e38dbd836426269a20bffef1a7dea11aeb50aa944ae3177282b15`. Verifier commits exclude all four protected user paths; later authorized Main reference updates are observations only and are not substituted into this freeze.

No real vault, provider, credentials, OS input or shared clipboard was used. Native OS WebView, whole-process behavior, external provider lifetimes and later source remain outside acceptance. All executable source lived in B-drive archives, with one Cargo job, offline resolution and the shared B target. This is composed final correctness evidence; historical full-verify status remains RED.
