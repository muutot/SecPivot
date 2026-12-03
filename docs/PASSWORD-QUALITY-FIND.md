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

The shared pure resolver supports its existing standard/custom/URL/REF subset,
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
