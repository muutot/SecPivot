# Group Auto-Type and shared Select verification231–239

Fixed scope231–239 was accepted on2026-12-03 against product baseline
`ef56df0b2210d43ed5fe2fe1c1ee3613d2b19858` (tree
`2dd2e7b3bf79e44d7a5ccbcbda6f1640760afbdc`). The assembled verification HEAD
before this acceptance commit is`7cd2579310824aa6bfd200ee36816bce9835f7f5`.
The previously sealed210–230 evidence is retained separately.240+ is excluded.
No broad TODO has been checked; the baseline TODO bytes are preserved.

Root integration preserves the newer240+ production implementations in
`AutoTypeSequenceDialog.svelte`, `i18n/en.ts` and `autotype-sequence.ts` where
this acceptance commit carried only formatting of the older baseline. The
eight conflict inputs and reviewed resolutions are archived in
`group-autotype-231-239-root-integration-20261203-v1/resolution.json`.
This seal proves its frozen scope, not the latest combined source tree; later
development and its formatting remain assigned to subsequent batch acceptance.

## Fixed source and dependency provenance

The immutable initial archive is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/group-autotype-231-239-gate-20261203-v1`.
Its freeze SHA-256 is
`8811804925b1ab3135aa1004af9d40c1d5a2d04e8bf5372f2b4f8414e9086b01`.
It records1156 source files and65 installed npm package roots/versions/integrities
against the committed lock. Cargo/npm locks and vendor/license sources match
this batch and the prior seal. Every runner verifies its source hashes; all
completed gate receipts report no source drift. All Cargo stages ran serially
with jobs1, the pinned toolchain and offline dependency mode.

The exactef56 product files were retained across integration overlaps; conflict
inputs and resolutions are preserved in
`group-autotype-231-239-integration-20261203-v1`. The only subsequent production
file changes in this acceptance unit are reviewed unified formatting. Tests and
related documentation comprise the remaining changes.

## One full gate and one product build

Exactly one`npm run verify` was invoked. It reached the frontend suite after
successful dependency checks, format checks, Svelte/type and IPC contract checks,
and the sole product build. The original full gate remains RED:
`verify.log` SHA-256
`1a56289191297008ca5981892e3144d110391d4fba91919838f50e53b4b84586`.
The successful build stage is extracted in`build-receipt.json`; no standalone
or repeated product build occurred. It retained the existing advisory large
chunk warning. Subsequent validation ran only failed/affected or unexecuted
stages, rather than another full gate.

| Evidence                                    | Result                                                                                                   |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Frontend initial                            | 1265 tests,1249 PASS and16 fixture/oracle FAIL                                                           |
| Frontend affected                           | Three repaired test files,30 groups PASS; includes all16 original failures, aggregate1265 accepted cases |
| Remaining canonical stages                  | 21 first continuations;20 PASS and one preserved replay oracle FAIL                                      |
| Native library                              | 1494 PASS; three synthetic official-artifact emitters remain intentionally ignored                       |
| Android ACL                                 | 2 PASS                                                                                                   |
| Replay after affected oracle repair         | 42 PASS plus1 separately selected other-platform input boundary                                          |
| Rust lint                                   | PASS                                                                                                     |
| Actual compiled component UI                | 24 cases PASS,96 hashed PNGs                                                                             |
| Official complete-method bounded comparison | 16 CLEARFIELD vectors,9 literal vectors,12 selection replacements and3 fixed guide examples PASS         |

The three ignored native emitters require separate export/password-reference
artifact directories; they are outside this acceptance scope and are not counted
as executed. Native binary/doc selectors contain no tests. All29 canonical
stages have a bounded composed PASS; this does not rewrite the original RED.

## Preserved failures and exact repairs

Frontend failures were uninitialized metadata in older editor fixtures, an
outdated13-category/43-total-none oracle and a missing Select`pos` fixture
initializer. The repaired literals retain the original43 value items while
independently admitting11 additions,15 fixed categories and54 none items.
The repaired editor executes the complete production literal helper; the Select
fixture checks actual134/10/200 position output. No assertion was deleted and no
production guard was changed. Repair source commit
`333ff7dc97dabbbea925e77615e75d0ceee36a71` is recorded in the affected-v1
freeze (SHA-256`05b9fd542e4374579c255de72ac984c66a7d2c1ae047044e9a03bb4c839bbcba`).
The emitted affected-stage receipt's generic command label is corrected by a
separate immutable command-label record; the real command was Node's three-file
`--test` selector.

The replay test initially expected cancellation at Shift press to suppress End.
Production synchronizes modifiers and clicks the key in one owned operation;
it observes cancellation before the next token and releases the owned Shift.
The independent repair retains all three scenarios, exact action vectors,
Backspace refusal after cancellation, final Shift release and separate replay/
input permit reacquisition checks. Repair source commit
`4073a15015cab261dd145b0cd3e0e029ae0d5672` and the original RED log are
preserved. Affected-v2 freeze SHA-256:
`a7151af840c992e324038b598166578576df6af0862af632532fa4b4cf4b6219`.

UI emitterv1 read button chrome whitespace as literal label data;v2 invented a
dedicated CLEARFIELD expansion hint absent from the approved guide;v3 used an
unsupported Playwright physical-key name for`é`. These harness failures and
all receipts/PNGs remain archived. Correctedv4 reads exact label spans, verifies
the real shared hint, dispatches the Unicode keydown to the compiled handler and
uses the actual five theme names. All previously failed cases pass. The labels,
production guide and product code were unchanged by those emitter repairs.

## Direct behavior evidence

Names-only custom catalogs cover exact Unicode/colon/internal-space spelling,
exact duplicate versus ASCII ambiguity, standard names, sparse/malformed arrays,
invalid UTF-16 and control/braces. Exact4096 item,4096 UTF-8 bytes/name and1MiB
accepted-name limits have independent boundary tests. Value/protection getters
throw in parent projection fixtures, proving the capture reads only names.
Default/association/new/existing drafts retain source/revision/session/template/
member ownership. Original catalog snapshots survive array/prop changes.

The fixed catalog has15 categories and156 tokens:100 repeat,54 none and2 timing.
All eight literal-symbol examples, CLEARFIELD and two modern PICKCHARS examples
refuse numeric/mask parameters. Actual dialog preview and insertion share the
literal helper; dormant modifier choices restore for repeatable keys. Scalar,
UTF-8, actual textarea-selection, busy/disposal/connection/request/focus guards
remain covered.

Native tests independently check exact Home/Shift-End/Backspace/50ms tokens,
all eight outer masks/nested scopes and explicit canonical equivalence. The
pure planner admits256 CLEARFIELD commands and refuses257; temporary groups,
placeholder count and16384 total-key budget remain bounded. Configured commands
bypass the field resolver. Custom/REF/transform results remain terminal text,
comments cannot execute commands, picker sources refuse CLEARFIELD and literal
escaped spellings remain text. Disposable real KDBX fixtures prove complete-plan
HOTP refusal before mutation and valid finalization consuming the counter once.

The compiled Layout/AutoTypeSequenceDialog/Select/EntryEditorDialog UI ran with
synthetic IPC in headless Chrome. Five themes are dark, light, liquid-dark,
liquid-light and custom; both locales, desktop/481/480/320 widths, maximum
configured text and220px short height are covered.481px keeps two category
tracks;480px and below use one. All literals and insertion controls were
explicitly activated; full preview/draft text is preserved despite bounded menu
ellipsis. Long-list End/Home/prefix/repeated-character/Unicode navigation reveals
only the portal, retains28px rows and commits only explicit selection. The real
parent entry retains its raw custom-field draft after cancelling the nested
sequence editor. Four PNGs were manually inspected: desktop dark repeat,
481px light repeat,480px light repeat and320px liquid-dark Chinese PICKCHARS.
Headers/footers remain reachable while the body scrolls in short windows.

## Official comparison and limits

The pinned official archive contributes118 rechecked source hashes: complete
KeePassLib112, complete SiCodes and existing parser sources, plus SprEngine,
SprContext and EditAutoTypeItemForm. Exact complete methods retained are
CompileInternal (7905 characters), InitPlaceholdersBox (4491) and
OnPlaceholdersLinkClicked (548). Full Parse/EnsureKeyModifiers/ParseSpecial/
CreateVKeyEvent remain in the comparator. Compile/execute and comparison
receipts are under`autotype-official-v1` with result SHA-256
`46cf55c14c5b1b31f0f6edd59bfee0823d12d786f41b178f96fc1018dcd5d9d1`.

CompileInternal runs the exact body with AutoType or None and null Entry/Database.
Unrelated branches throw; its unconditional EntryUtil boundary returns unchanged
synthetic text. Catalog rich-text/focus controls are synthetic. The native
canonical tests and official parser outputs agree on exact independent expected
vectors; product builder/selection functions are directly compared to official
catalog/link results. SecPivot deliberately filters ASCII-ambiguous names and
adds finite name/sequence budgets. This is bounded semantic evidence, not full
SprEngine/client/WinForms/WebView/IME/real destination-input parity.

All IPC, vaults, credentials and events used for tests are disposable synthetic
fixtures. No user vault/provider credentials/shared clipboard were accessed,
no real OS keystrokes were sent and no user process was terminated. Real desktop
WebView/IME/a11y/platform integration, packaging and extreme release profiles
remain outside this acceptance. No broader TODO completion is inferred.

Coverage clarification recorded by the240–244 verifier: the1494 native PASS
invocations above comprise1492 fully exercised ordinary native cases and two
default provider opt-out invocations. No live credential-provider coverage was
exercised or claimed. The original231–239 archive and seal remain unchanged.
