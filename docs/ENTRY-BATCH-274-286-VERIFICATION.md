# Entry batch 274–286 bounded verification

The fixed production Git baseline is 2671685d13f9aebdfef452c07196d085c7fb9a11,
tree c6b3c7faaedfb1691e67627fa8d5aca7fc4e84c5. The original executable snapshot
also includes the 18 preparation paths recorded by its freeze; a Git baseline
alone does not identify every executed byte. Later 287+ development is excluded.
The original full verify remains RED. This record composes successful stages and
failed/affected continuations; it is not a second green full verify.

## Immutable evidence and source ownership

Evidence roots are under B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/.
The abbreviated affected-vN paths below resolve to
entry-batch-274-286-affected-20261204-vN under that evidence root.

| Record                                           | SHA256                                                           |
| ------------------------------------------------ | ---------------------------------------------------------------- |
| entry-batch-274-286-gate-20261204-v1/freeze.json | 59e80a87dd6873b2c50ffe6ad17ad6fcd88ca1df21f457ca24b4c6b182aeb8d4 |
| Original verify.log                              | 249ba4ccc2c0f5c98c701328ed85149a12ca92054fd03453a04c18a4212003e6 |
| Original baseline manifest                       | 2a8d388a1eeec674c52e90ab41d89abee33afc972fef06380dfe4e830037cd6a |
| Canonical TODO bytes                             | 13e3c17e98a6207b39e9d27c5da040de8b2f35e7348825ba30accb96389656c0 |
| Affected v1 freeze: Page/new fixtures/command    | 37a106cb7345502c5054247f8be41a6e436cd752ba941aa3ff27ca6f33c1a659 |
| Affected v2 freeze: nine legacy fixtures         | 87d081a2fefd800557568364bd10945dc19892f6ca963015178c6cc6d590addb |
| Affected v3 freeze: two actual resolver contexts | a964ac0ca38de2ce0af7ea3bd09b84b7c79f94602c52b53bafaea8b10f0d360f |
| Affected v4 freeze: touch source and fixture     | 9180850fab2c22d2989cc283216fce7f6bfe221284ab0fc8e2567e21e8852513 |
| Affected v5 freeze: maintenance consumer context | 582d45942e854eedbb5affff86a351e7e0441d671061642201576083c6f7ba56 |

All 1,267 original source files, the four original emitters, the original verify
log and all 21 continuation logs were independently hashed and matched. Every
continuation asserts its complete snapshot before and after execution. Original
snapshots, failing receipts, screenshots and traces are retained without overwrites.
Installed-lock hash 1fa96d0c21cc0746cb3182815907179a674db4cbc2edbc1f856ee2f190c53981
matches; all 65 installed package roots match the committed npm lock versions.
This compares package metadata, not every dependency runtime byte. Cargo uses the
committed lock, offline dependencies, the existing B-drive cache and one job.

Production filter ABA repair 451d887303867cc5a6efa9994149615e0d5713d9 was ported as
458d2545394de8f6d6d57cab817e4bfda1cfead5 onto the frozen Page only; no later report
feature is imported. Raw fresh entryFilterOwner identity retires captured filters
on real input, group gestures and advanced/profile/clear transitions. Touch source
64005199bf9ff193abecb4e8abb5865cd2161cae is independently ported onto the frozen
ContextMenu. Its exact style block is unchanged; touch clicks own toggling while
mouse/pen hover requires nearest-anchor pointermove. Both repairs retain complete
existing source, identity, disabled, depth, focus and lifecycle guards.

Legacy fixture sources ad974b496e0738704906fb9ece577ec6ecb2ba7d and
b46a46f74a891b7d1833e0b7f2106038eef0489a retain the original 406 assertion lines
and 75 declaration lines. The second repair imports actual metadata/expiry action
resolvers in two VM contexts. These are real helper bindings, not successful
constant stubs. See their independent repair documents for inverse-patch evidence.

## Composed canonical stages and coverage

The sole original npm run verify passes provenance, formatting, type, contract
and its single npm run build, then stops at frontend: 1,449 invocations,
1,413 passing and 36 failing. All 21 previously unexecuted stages subsequently
finish; 20 pass and only native-advanced-search initially fails at a test tuple
accessor. The separate complete command continuation corrects old.cancelled to
old.1, retaining actual cancellation ownership and every assertion.

| Affected execution                           | Result                             | Log SHA256                                                       |
| -------------------------------------------- | ---------------------------------- | ---------------------------------------------------------------- |
| New menu/Page/service files                  | 26/26 PASS                         | dbd447156203846c580357475787ea23dbe79340b743701d5627b6ff7e789501 |
| Complete native advanced/expiry command      | 18/18 PASS                         | 57122a7721f487ef33ad24a2d86dee5cd61a9f94fdaf7b5d7f93829ff37e4920 |
| Page check                                   | 0 errors/warnings                  | 04594d779aeb52a06cdafcb962bd57ef96335ccf4b3dbe7ce5a78b4895250844 |
| Nine legacy files, first continuation        | 68 PASS/4 FAIL                     | 5951a7f0c15a224befbcff9b0609899a2afff4f6f5e8210f0dfcdedf41cc8a69 |
| Two failed legacy files, second continuation | 17/17 PASS                         | 4c52fea5ba5341461f596153450d7947bc6123d98e57cd324f7aaf86b4125279 |
| Touch/menu/keyboard five-file closure        | 49/49 PASS                         | c89d00bdb7cd058b797d6e97d07baf66ac89ecc641a4abd35e1eed482a4aa6fe |
| Touch source check                           | 0 errors/warnings                  | c467482d07d46df5f551dad54d20cf7cd19b8dbd05579873c07a942a8c73cf7b |
| Remaining Page consumers, 24 files           | 230 PASS/3 FAIL                    | ed7e1a758111942a55d22b5c27788b2b9f1995edc83222df10e781b92c5115f7 |
| Maintenance consumer affected continuation   | 3/3 PASS                           | 0db36378b7fbec5aca7f294402d5e3f8f028e0e1f99f6ecf79c6637895777725 |
| Original completed Rust lib/ACL stage        | 1,528 lib PASS/3 ignored plus ACL2 | dc842e08c0201abe20f1540d9cbe1221e946000bbe96c588e353861efbbb72da |
| Original completed Rust lint                 | PASS                               | da430d442edede5c6e26291b1b6f766540e959d398d602adae4470a768538ecc |

The remaining Page-consumer closure executes 233 existing cases in 24 files.
Its three failures are confined to the maintenance confirmation VM context: the
complete production function now assigns entryFilterOwner before retiring an
invalid group. Fixture source b2ea5f654fd2394daac02de41052c7b6ee51093a adds that
one local state binding; all 23 original assertions and three declarations stay
intact. Its separate three-case continuation passes. No production repair or
assertion weakening is used. Together, every changed Page consumer has current
passing coverage, while both original and additional failure logs remain sealed.

Every original frontend failure now has affected passing evidence. Accepted
frontend coverage is 1,455 distinct invocations: replace the one original
entry-batch-page module-load failure with its seven executed cases; other
continuations repeat existing cases and are not added again. The final touch
contract changes two named assertions explicitly requiring old hover admission;
all existing source/focus/keyboard rejection oracles are retained, and click
open/close/leaf/disabled checks are added within that same case.

Rust coverage is 1,520 fully exercised non-live lib cases plus eight explicit
live opt-outs, one retaining three empty-path guard assertions; three ignored
artifact emitters are separate. The eight opt-outs include the live S3 transport
round-trip and the two credential invocations; the partial credential guard
assertions are not counted as full execution. All nine new expiry lib groups pass, including
all nine windows, calendar clamps, exact now/end boundaries, inherited searching,
TAN/bin/readonly/cancellation/nil and complete KDBX fields/history/dirty/revision/
file-byte preservation. The 18 complete-command groups comprise the existing
11 plus seven expiry/cross-command groups. Other canonical command/replay/vendor/
ACL stages retain their unchanged supporting source bytes; none was rerun.

The original completed native and lint stages are reusable: production repairs
change only Page and ContextMenu; the new command tuple fix changes only its
standalone fixture. Their native domain/dependency closures remain byte-identical.
Likewise unchanged successful frontend/helper/table/vendor stages are reused only
with their supporting source, tests, tools and lock identities. Complete affected
Page and menu checks cover changed frontend source.

The old build proves its original frozen production bytes only. It predates the
Page ABA and touch repairs and cannot establish their final combined build.
The one next assembled 287–307 build is assigned to cover the entire latest
composition including these fixes. No second old-batch build or full verify runs.

## Actual-component and official evidence

Actual Chrome coverage composes 20 scenes and 74 canonical support PNGs: 16 full
Page scenes/64 PNGs after the ABA repair, two unchanged complete EntryTable scenes/
four PNGs and two real touch Page scenes/six PNGs after the touch repair. Themes
include dark, light, liquid dark/light and custom; locales include English and
Chinese; widths include 1280 and 320, plus 220px and 400px short windows. Four
manual image inspections cover selected menu, narrow report, short custom expiry
and five-column automatic geometry. Headless Chrome does not prove native WebView.

- ABA receipt: affected-v1/entry-batch-ui-results-v6/receipt.json. The full original
  assertions execute through real bound input A-B-A, source/raw-proxy capture,
  metadata ordering/selected state, Ctrl+G, width exits, native late reply and
  exact effect cleanup. The v5 failure is a missing synthetic totp_code response
  exposed after reaching the formerly failing final oracle; v6 adds a strictly
  admitted synthetic result and retains all assertions.
- Touch receipt: affected-v4/entry-batch-ui-touch-results-v8/receipt.json. Real
  pointerenter/down/up/click traces have touch pointer type. First tap opens,
  second closes, a disabled empty-URL leaf refuses, and actual Page username
  dispatch writes once to an explicitly replaced synthetic navigator.clipboard.
  No real shared clipboard is accessed. The v7 incorrect empty-password disabled
  assumption is retained; desktop password lookup is independently guarded, so
  v8 uses the actual empty-URL disabled condition.
- Original centered-tap timeout, startup continuation, full v4 double-toggle
  trace and failure images remain retained. No callback or trace is relabeled.
- The old 320px five-column auto grid has 43px columns and unreadable ellipsis.
  This is an explicit visual limitation, not visual acceptance. The later 298
  layout repair belongs to the new assembled milestone. Ordinary Page horizontal
  scrolling and temporary report widths are independently exercised.

Official evidence retains 16 complete KeePass 2.59 method bodies with 112 actual
KeePassLib same-assembly source files. All 117 method/library source records,
compiler/execution logs, oracle source/response file and original compile refusal
hashes match. The correction only uses the real MemProtCmpMode.Full enum.
The oracle passes 41 vectors/49 assertions; result SHA256 is
451defb3e1f19fbce03a5288d31e56aea19c16424d26e9d83f5786cfc1bada60.
The direct current frozen helper comparison has 39 agreements and two explicit
metadata equal-key ordering differences: .NET List.Sort rearranges ties while
SecPivot preserves preorder. The current native/JS paths and all calendar
primitive inputs retain their separate boundaries; full method clocks are not
replaced. Complete official input, source and receipt files remain under
entry-batch-official-274-286-20261204-v2 and
entry-batch-direct-comparison-274-286-20261204-v1.

## Limits and documentation gate

There is no real vault, credential/provider, OS input, system clipboard or master
key in this fixture scope. Synthetic IPC/config/window seams and disposable KDBX
sessions do not prove native WebView/IME/OS behavior, full client/.NET/SprEngine
parity, arbitrary whole-process memory/CPU/queue behavior or visual readability
outside the recorded scenes. No broad TODO is checked from bounded evidence.

The sole verifier owns fixture and acceptance documents. Root owns shared skill
references and cherry-picks complete reviewed commits. Formatting is a separate
reviewed whitespace-only unit; exact formatted source identities and its final
format:check receipt are sealed with the acceptance manifest. New fixture/context
bindings introduce no production route, command, schema or security change beyond
already documented features and separately reviewed repairs. The documentation
currency gate therefore needs this record and Root's existing shared repair notes,
not an independent competing edit of shared references.

The final source/fixture/document seal and complete format-check receipt live at
entry-batch-274-286-acceptance-seal-20261204-v1. The seal records logical source
commits, every final source hash, all pre-format inputs, the whitespace-only
formatter result and supporting-file identities. Evidence-only documentation
updates do not create a new product gate or upgrade the old pre-repair build.
