# Password quality find — development, acceptance pending

The native main-only command `find_password_quality({sessionId,revision,requestId})`
returns `{revision,model:"secpivot-pattern-v1",rows:[{entryId,quality}]}`.
Only current UUIDs and integer bit estimates leave Rust. This is SecPivot's own
bounded model, not an implementation of the full KeePass quality estimator.
No external dictionary or new dependency is distributed.

## Membership and ordering

Complete iterative raw topology validation precedes any password read, including
unique nonnil group/entry IDs, exact parents, reachability, totals and pending
history refusal. Inherited searching admits explicitly re-enabled children and
searching-enabled recycle-bin entries. Quality checking must be enabled, the
current title must differ from the exact `<TAN>` marker, and the expanded current
password must be nonempty. Expiry does not add an exclusion. Estimates ascend;
equal estimates retain database preorder. No content, time, revision, dirty,
history, save or preference state is changed.

The shared pure resolver supports standard/custom/URL/REF plus report-only UUID/raw group/date/native path values (development299–300),
with zeroizing temporary values and existing bin-target exclusion. Unsupported
placeholders remain literal. Full official NonActive expansion remains open.

## Explicit estimate model

The model consumes UTF-16 units, with lowercase26, uppercase26, decimal10,
printable nonalphanumeric33 and remaining-unit65441 alphabets. The union sets
the literal unit cost. A minimum-cost prefix segmentation considers literal
units;56 manually maintained common strings with explicit rank/case/leet costs;
constant-difference runs; decimal magnitude and leading zeros; four contiguous
keyboard rows in both directions; and repeated substrings with bounded intrinsic
base/count costs. Each pattern has a segment overhead, and the final ceiling is
capped by the full literal alternative. These are policy heuristics, not measured
guess frequencies, cryptographic entropy, cracking-time promises or a complete
language/password corpus. Non-ASCII units do not receive Unicode case folding.

The fixed model identifier is validated by the frontend. Scores0..4096 cannot
be mistaken for the existing entry entropy or written into entry metadata.
Passwords over256 expanded UTF-16 units refuse the entire report; no truncation,
partial list or made-up fallback score is returned. Raw/resolved fields retain
the shared64KiB value limit. The whole operation has the shared2-second/2-million
step/64MiB processed-text budget and100000 groups/entries limits. Capacity may
therefore refuse a smaller database with expensive patterns or references.

Expanded strings, UTF-16 vectors and DP buffers have zeroizing ownership on
success, refusal, cancellation and unwind. The dictionary is public static policy
data; no matched token, character copy, plaintext, digest or pattern description
enters DTOs, logs, configuration, browser storage or artifacts. Caller Drop,
latest-request replacement, exact cancellation, active-end, native lifetime and
revision guards reuse the advanced-search slot. This proves ownership by static
review; runtime cleanup and whole-process memory guarantees are not asserted.

## Acceptance queue

Root performs development/static review/Git integration only. The sole verifier
will execute the estimator and native membership/refusal/order/cleanup cases,
complete command admission/cancellation, service/Page malformed results and ABA,
and actual dark/light/narrow/keyboard/touch UI in a later combined batch.
Frozen274–286 evidence does not cover this implementation. No TODO is closed.

## Client metadata contract (development294)

`password-quality-find.ts` captures native UUID topology/preorder and public
searching/quality-check/TAN membership without password fields. Whole incoming
rows must use the fixed model, match the captured revision, contain unique admitted
current UUIDs and integer scores0..4096, ascend by quality and use preorder ties.
Sparse arrays, malformed rows, foreign IDs, unknown models and order drift refuse
all output. Omitted entries may have empty expanded passwords; frontend metadata
cannot infer them. Copied Sets/Maps retain only IDs and aggregate estimates.

`vault.findPasswordQuality(revision,requestId,whenCurrent?)` validates native-only
admission/request UUID and brackets IPC with exact raw publication/root, active
session, epoch, topology, revision and caller-current checks. It returns fresh
metadata rows after complete validation and never modifies vault state or config.
Page/menu integration and all runtime/formatter/behavior verification remain later
batch work; no TODO is closed.

## Page result list (development297)

The exact enabled direct `Search/find-password-quality` leaf captures the same
raw source/view/epoch/revision/filter owner as other Find actions. Native-only
capability is repeated after menu close. Entering the report retires the previous
filter owner, clears text/advanced/tag/expiry/browse and selection, and owns one
request plus local reactive pending/error state and a raw report getter.
Retirement cancels the exact request through the shared search slot. Stale or
malformed results publish nothing; optional delayed focus additionally requires
unchanged view/selection/generation and no newer command surface.

Current rows follow the copied ascending quality order. A temporary
`quality-estimate` column displays only `N bit`, has a localized estimated-quality
header and explicit independent-model tooltip, and shows an ascending sort arrow.
It is not sortable into a nonexistent persisted field. Other header actions
leave the report through the existing ordinary sort path. Width is reactive,
clamped30..400 and local to this report; it never enters saved column preferences.
No entropy field or entry metadata is rewritten. Existing entry selection,
context menus, native stored columns, virtualization and Ctrl+G remain shared.
The Page style block is byte-identical. The EntryTable column hint/width layout
is delivered separately by the layout agent before assembled verification.

No browser password-quality fallback is provided. Full official scoring,
NonActive expansion, real WebView/client/provider behavior and runtime cleanup
remain unverified. The sole verifier will accept this together with287–295 and
the later layout changes, outside its frozen274–286 batch. No TODO is closed.
