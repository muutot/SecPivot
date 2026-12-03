# Entry batch 257–273 verification

Bounded acceptance was composed on 2026-12-04 for the fixed source below. The
batch covers group XML/KDBX menu exports, entry previous-parent movement,
database display order, saved entry rearrangement, captured move-to-group
selection, and current-parent navigation. Development 274–286 is excluded.

One complete formatter, one complete `npm run verify`, and one product Vite
build ran. The original full verify remains **RED**. Its failures, worker
retirement, UI failures, inputs and receipts remain immutable. All 29 canonical
stages now have passing original or affected/unexecuted evidence for this fixed
production source; this is a composed result, not a second successful full gate.
No broad TODO is checked.

## Source identities and reuse

- Baseline commit: `a10c1fb180af7019dc71f3728d493242dc485735`.
- Baseline tree: `a8e4d292355fdbf54ef4585344d340c1e60102f0`.
- Baseline manifest SHA-256:
  `cabd761faf6337b67ae45cbe816cd4bc787ba063f30dd4ca4132eb47476badee`.
- Original freeze SHA-256:
  `bd10c76a50a807195909ddf0dfa19dd801c0424f5b162dd2e6a55ba3ec90fb12`;
  1,240 source records.
- Affected frontend freeze SHA-256:
  `75a651c1fa4f31449e6f283088d1e2408bc90cc61e924586f0eb68958d591045`;
  1,242 source records.
- Affected native freeze SHA-256:
  `37111aa5ccc00180cef358213a0bc51892c4924b4ac894b73aa92e4b956c73da`;
  1,243 source records.

Artifacts are under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification`. The original
archive is `entry-batch-257-273-gate-20261203-v1`; continuations are
`entry-batch-257-273-affected-frontend-20261203-v1` and
`entry-batch-257-273-affected-native-20261203-v1`. Each has a fixed `source/`
and `freeze.json`. The final `entry-batch-257-273-seal-20261204-v1.json`
rechecks all 3,725 source records across those three snapshots with zero drift
and records 209 evidence artifact hashes. Repeated records across snapshots are
not additional coverage.

The affected frontend snapshot changes only six test files and two repair docs.
The native snapshot adds only the repaired native fixture and its doc. Every
production file remains byte-identical to the original formatted freeze. Thus
the original successful type check, contract/provenance checks and sole product
build apply to the final production composition. Only the changed test/fixture
closures were repeated; no repaired production was silently substituted.

The pre-format manifest, binary diff and changed input bytes were retained in
`pre-format-source-manifest.json`, `pre-format.diff` and
`pre-format-inputs/`. The independently reviewed formatting commit
`4975281d3a2f3bf29e68f0ab8acf183ed1a7a05c` contains 18 paths whose exact
pre-format SHA equals the baseline SHA and whose output equals the sole
formatter's frozen output. The other eight formatted acceptance paths are
excluded from that commit. Five references and `KEEPASS_PATCH.md` only lose
duplicate blank lines. The latter is explicitly reviewed as `\n\n\n → \n\n`;
all other protected vendor, license and lock bytes remain unchanged. See
`entry-batch-257-273-formatter-only-review-20261204-v1.json`.

The npm dependency junction points at the existing
`group-properties-dependencies-20261203-v2/node_modules`. Freeze preparation
checked the actual package-root versions and installed metadata against the
committed npm lock for 65 package records; installed-lock SHA-256 is
`1fa96d0c21cc0746cb3182815907179a674db4cbc2edbc1f856ee2f190c53981`.
This is package/version/provenance evidence, not a hash of every installed
runtime byte. Rust uses the committed Cargo lock, offline resolution, one
Cargo job and the existing B-drive target serially. Source and emitter identities
are recorded before and after checks. No user dependency installation is replaced.

## Canonical gate and coverage

| Evidence                              | Composed result                                                                                                                         |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| Formatter and format check            | PASS; one complete formatter, followed by targeted formatting of received files/new report only                                         |
| Type check                            | PASS; zero errors and warnings                                                                                                          |
| Settings contract                     | PASS; 274 TS keys contained in Rust                                                                                                     |
| KeePass / QuickXML / tldts provenance | PASS; 60/43 package files, 13/1 reviewed patches, unchanged tldts bundle/license                                                        |
| Product Vite build                    | PASS; one build of the final fixed production bytes                                                                                     |
| Frontend                              | 1,366 distinct real cases; failed closure 75/75 PASS                                                                                    |
| Native lib                            | 1,519 passing invocations composed; 1,512 fully exercised non-live cases, seven explicit live opt-outs, three ignored artifact emitters |
| Android ACL                           | Two previously unexecuted cases PASS                                                                                                    |
| Complete command fixture              | 27 groups PASS                                                                                                                          |
| Replay fixture                        | 42 Windows/synthetic cases plus one other-platform case PASS                                                                            |
| Official methods/library              | 45 vectors / 128 assertions PASS                                                                                                        |
| Direct metadata comparison            | 40 vectors / 80 assertions; 31 agreements, nine explicit differences                                                                    |
| Actual-component/Page UI              | 22 distinct scenes; 81 PNGs retained, 61 non-failure supporting PNGs, 54 selected canonical supporting PNGs                             |

The first seven canonical stages passed inside the sole verify: KeePass and
QuickXML provenance, tldts, format check, Svelte check, contract and build.
Frontend then reported 1,361 cases: 1,334 passes and 27 failures. Twenty-six were
old source-extraction fixture failures. The last was the file-level pseudo-case
reported after controlled retirement of the held service-fixture worker; it is
not treated as a demonstrated production failure. Its first two real service
cases had already passed. The retirement's process ancestry and original RED
are in `entry-batch-257-273-services-worker-retirement-red-20261203-v1.json`.

The affected six-file run contains 75 passing cases. The complete original
functions and old assertions remain: missing derived/export dependencies are
supplied to five old fixtures, while the old XML database call is now its actual
no-argument signature and event-shaped input has an additional refusal case.
The service repair preserves all seven registered tests, all original assertions,
45 yield/source/ABA matrices and four export ABA matrices. Actual refresh/close
transitions finish their strict settings flush before only synthetic native ACKs
are held; actual `setActiveSession` performs the active-away/ABA transition.
No epoch is manufactured or rejection cleanup weakened. See
[legacy repair](ENTRY-257-273-LEGACY-FIXTURE-REPAIR.md) and
[service repair](ENTRY-SERVICES-HELD-ACK-FIXTURE-REPAIR.md), whose preparation-only
status is superseded here for these exact bytes.

The distinct frontend count is `1361 - 1 + 5 + 1 = 1366`: remove the retired
file pseudo-case, add the five service cases that were not originally reported,
and add the explicit XML event-argument refusal. Repeated successful affected
cases are not counted twice, and same-titled tests in different files are not
collapsed by title.

The other 21 canonical stages had not run after the short-circuited verify.
`unexecuted-stages-receipt.json` records their one execution each: KeePass and
QuickXML patch tests, credentials, clipboard write, entry-menu focus, Auto-Type
safety/replay/OTP/values, tray, system lock, idle exit, window search, maintenance,
custom-icons/entry commands, native advanced search, entry publication, Android
TLS, unified options, Rust tests and Rust lint. Twenty passed; Rust lib initially
reported 1,517 PASS, two RED and three ignored before ACL could run. Full lint
already passed. The nine-case affected native selector and affected test lint
then passed; ACL2 ran once as previously unexecuted coverage.

Both native failures were complete modeled-value comparisons after actual
KDBX save/close/reopen. The XML Entry DTO has no parent field; reopening builds
historical slots with `Entry::with_id(id, target.parent)`. Expected historical
parents now bind recursively to the explicitly chosen final live destination.
Only expected historical parent fields change; the known current parent is
asserted first. Complete pre-save history equality, all current/history values,
protection, attachments, provenance, timestamps, shapes and order remain in the
original full equality. All nine registrations and 58 original assertions remain;
one known-parent assertion is added. No serializer, production helper or modeled
projection is replaced. See [history repair](ENTRY-HISTORY-OWNER-FIXTURE-REPAIR.md)
and the affected native receipts.

Passing invocation count is `1517 + 2 = 1519`. Two credential tests and five
shared-clipboard tests explicitly return without live opt-in. One credential
guard still executes three empty-path assertions, but its provider branch is
unexecuted. Therefore fully exercised non-live lib coverage is `1519 - 7 = 1512`.
The three ignored tests are artifact emitters. These seven opt-outs and three
ignored cases are not live/provider/clipboard acceptance.

## Official comparison

`entry-batch-official-257-273-20261203-v1` compiles complete bodies of 16 actual
official methods together with all 112 pinned real KeePassLib sources in one
assembly. UI/list/document/sorter/message seams are synthetic. It executes
public selected-entry overloads, movement/copy dispatch, sorting, parent
navigation, previous-parent resolution/confirmation/movement and exact selected
group export. The 24 reorder vectors use independently written fixed expected
arrays. Root/bin movement, mixed selection, sorting confirmation/cycle,
previous-parent toggling/refusals and exact root/group export are also exercised.
The result is 45 vectors and 128 passing assertions, not full KeePass client parity.

The additional direct comparator imports byte-verified complete frozen
SecPivot metadata helpers through the actual alias loader. It compares 40 of
those vectors using 80 assertions: 31 agreements and nine explicit differences.
Six unchanged-order vectors agree on order but official KeePass still touches
location/dirty; SecPivot's `changed=0` corresponds to its separately exercised
native clean no-op. The other differences are official bin reorder, move into
bin and confirmed previous-parent movement into bin; SecPivot refuses all three.
The `entry-batch-direct-comparison-257-273-20261204-v1/receipt.json` records each
result, seam and supporting source SHA.

Three sorting and two export vectors use already passing complete Page tests
and actual UI receipts, rather than being presented as a metadata comparison.
The three-round previous-parent metadata comparison applies each real planner
result to disposable synthetic metadata; native publication and KDBX reopen
belong to the real Rust tests. Explicit-identity parent resolution does not prove
full-client focused-versus-selected preference parity. Native same-parent/all-no-op
move tests prove SecPivot stays clean; this is not an extra official comparison
vector. No official KDBX reopening occurred in this oracle.

## Actual UI and retained failures

Complete frozen Layout, EntryMoveGroupDialog, Select, GroupTree/GroupNode,
ContextMenu and Page compile in headless Chrome. Appended observation/actual
invocation hooks do not replace production function bodies. IPC, config,
window/events and data are synthetic; browser pointer/keyboard input does not
submit native OS input.

The 16 standalone chooser scenes cover five themes and two locales at 1280×800,
dark/light locales at 320×550, custom 1280×220 and liquid-dark Chinese 320×400.
They exercise all 130 destinations despite a 100-row presentation cap, Unicode
full paths, search/selection invalidation, rejection/retry, busy Escape, stale
retired targets and cancellation. Six actual Page scenes cover dark/light and
both locales wide plus dark/both locales narrow: raw/proxy source ownership,
sorting deactivation before mutation, reorder publication, captured chooser
move/retry, query/selection retention, root-null/bin parent navigation,
previous-parent publication, bin/readonly refusal and exact group/root XML scope.

Original v1 retains six global-role locator failures and one short-window timing
failure. v2 scopes the actual `.select-option` rows and runs only failed main
scenes/short coverage; it verifies the main mutation/navigation stages before
incorrectly attempting to inspect children of an intentionally disabled bin
parent. v3 tests the disabled parent directly and settles actual keyboard opening
for the short chooser; its six main failures come from expecting same-ID
`setActiveSession` to refresh an already cached synthetic readonly snapshot.
v4 initializes that readonly snapshot through actual `vault.open` and runs only
the six remaining readonly/export scenes, all PASS. Original receipts and PNGs
are retained, never rewritten as successful attempts.

`entry-batch-ui-composition-257-273-20261204-v1.json` maps the 22 unique scenes
to these passing sub-stages. All 81 PNG artifacts remain; 20 are failure images,
61 are non-failure supporting images and the selected unique scene support uses
54 PNGs. These are evidence-image counts, not additional test cases.

Four final representative PNGs were manually inspected: dark wide entry
rearrangement, light Chinese group XML export, dark Chinese 320px full path,
and custom 220px chooser. The menu preserves six compact ordered leaves and
visible keyboard focus; the narrow chooser fits horizontally and wraps its
readonly path. At 220px height the dialog uses internal scrolling and the
retained position shows only a body slice while move/cancel remain visible;
full stored path and searchable/capped/retry behavior are asserted separately.
No new theme token, layout metric or parallel settings primitive is introduced.

## Key retained log identities

| Artifact                  | SHA-256                                                              |
| ------------------------- | -------------------------------------------------------------------- |
| Sole formatter            | `b02505084add0cadea1eea1b27bcaafa17f1b0b2d7e3958c394b06e1c8bcdb9b`   |
| Sole RED verify           | `35b707534fcabbb424f71898ec683d27139c2011de0e3cc867d1a0e0959315c9`   |
| Original RED native       | `c3d2958c5989af0b0a0fbb3c0aabc7ec2e2a78fd651684f6a5ecf75e80e2c4ae`   |
| Affected frontend         | `9f7dd7b7af06fce12ecd1ad12bc2858186b6ae48dcbdc86f5fc041923bced29e`   |
| Affected native           | `1b3daf0a3da003418a5c8788b1918fca21bb002691cade028bb5328628ca1ee9`   |
| Full native lint          | `9d6c4b5b53009dddc0014d9d8b9b6a5fdab370b23c3b0f3de9949688ad652081`   |
| Affected native lint      | `e45b10e78003b02133fd888717f178017bb11ad1cb26eb2098070dd38828bbf101` |
| Previously unexecuted ACL | `e7c6bde88c4d04ad2d05276509db38d55322a628e5e4c2768a5b9eb4c1dc1348`   |
| Official execution        | `8c9edacf2e8744033e913a23b30e3f45d343dd2b1bdc47f6c8e7d0b3f08b521c`   |

## Limits and TODO discipline

Native WebView, real IME/native OS input, WinForms/full-client behavior, real
credential providers/shared clipboard, system picker/SAF and whole-process
memory/CPU/queue behavior remain unverified. Disposable encrypted native KDBX
save/reopen proves its exercised domain cases, not arbitrary foreign-client
round-trip parity. Browser/source tests do not close platform TODOs. Later
274–286 source has different behavior and requires its own combined milestone;
none of this fixed-source evidence is extended to it.

TODO SHA-256 remains
`13e3c17e98a6207b39e9d27c5da040de8b2f35e7348825ba30accb96389656c0`.
The report and targeted acceptance formatting create no additional full formatter,
verify or product build. Original REDs and all successful evidence remain sealed.
