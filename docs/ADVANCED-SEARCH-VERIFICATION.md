# Advanced-search 103–129 composite verification

The bounded public-search implementation is verified as a source-matched
composite. There was one full `npm run verify` attempt; it remains failed.
Affected stages were repaired and continued without rerunning the whole gate.
Every one of 27 canonical stages has successful evidence for its final source
bytes. This evidence does not cover the later native 130–135 development.
No broad TODO is checked.

## Frozen source and evidence

The original frozen candidate is 67a1b2723f6f5e08cdd93cb577227e2236be1151,
with 995 source files. Its original freeze hash is
`98040acfd6401e0d657c7e00ff9d98067a01171b9f345f879ba66b8e6d45fd12`.
The final source contains 996 files, including the added contract regression;
application production source remains identical to the original freeze. Final
baseline isd273ee11f48d3bc36fb834f94e2b51acd79bc45b. No source drift is recorded.

The authoritative local manifest is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/advanced-search-103-129-final-gate-20261202-v1/composite-coverage.json`,
SHA256 `b9345fedea437530700b77eed969608e706ac9306d4a58dcac51d9eb55890139`.
It records per-stage source matches, command logs/receipts, UI/official artifacts,
original and affected freezes and the prior 97–102 lineage. Its final affected
freeze is
`advanced-search-103-129-affected-contract-20261202-v1/freeze.json`,
SHA256 `f3ff3d772c4e8e6bd953d6acc46399edfbfdb60ec36a296108442b6d93524529`.

## Results and preserved failures

| Evidence                | Final bounded result                                                                            |
| ----------------------- | ----------------------------------------------------------------------------------------------- |
| Canonical stages        | 27 source-matched successes; one full attempt remains red                                       |
| Frontend                | 1061 distinct passing tests through unchanged-success reuse and affected continuation           |
| Native library          | 1407 passing harness invocations, 3 ignored;1405 fully exercised non-provider tests             |
| Credential boundary     | 2 invocations opt out;3 empty-path guard assertions only, no provider coverage                  |
| ACL/bin/doc             | 2 ACL tests; zero bin/doc tests                                                                 |
| Shared Bitwarden worker | All 13 guarded tests pass in the ordinary parallel harness                                      |
| Type/build/format/lint  | Svelte0 errors/0 warnings, build, final format and Clippy pass                                  |
| Replay/options          | Replay29; options selectors38/30                                                                |
| Actual components       | 24 scenes pass;5 screenshots reviewed                                                           |
| Official corpus         | 68 unique search cases:57 current agreements and 11 explicit differences;15 unique parser cases |

The full verify attempt stopped at `check:contract`. Subsequent canonical-stage
coverage retained initial failures in `test:frontend`, `test:rust` and
`lint:rust`. Contract extraction incorrectly
scanned helper/runtime properties outside AdvancedSearchQuery. The independent
repair now extracts only the actual interface's direct members;15 real CLI
regressions verify missing/wrong members and scope boundaries. It adds no fake
Rust settings or bypass allowlist.

Initial frontend coverage was1043 tests:1035 pass/8 fail. Affected fixture
continuation ran38 tests:37 pass/1 fail, then the four affected expiry tests
passed. Fixture seams were completed without trimming the production bodies;
expiry uses the actual date-aware predicate with a fixed NOW and retains the
old flag-only oracle as a missing-expiry control. The final1061 distinct count
is 1008 unchanged successful tests +38 affected-file cases +15 contract tests.
The failed tree-counts loader sentinel is replaced by its four executed cases.
No second complete frontend suite is represented by this count.

The new native fixture initially supplied Zeroizing<String> where the current
entry API requires a string view; it was corrected to `.as_str()`. The original
compile failures and Clippy attempt remain archived. The affected native suite
then passed in the ordinary parallel harness, with no RUST_TEST_THREADS override.
The13 test-only worker guards keep the original assertions, production worker,
100ms deadline and batch/interruption recovery behavior unchanged. Passing the
suite proves isolation; it does not establish production behavior under CPU or
queue pressure or resolve the earlier aggregate resource-refusal question.

Preparation failures remain separately archived: official helper misuse of the
Search API, missing dependency/plugin formatting preparation and original helper
failure receipts. The succeeding helper uses the actual public SearchEntries
API. Old 983-file103–120 preparation evidence and prior 97–102 evidence remain
lineage records, not substituted final-source validation.

## Covered behavior and honest limits

The actual matcher/filter/config/store/dialog tests cover finite last-used
options without automatic keyword/tag persistence; strict current/named/last-used
normalization and reload; case and date-aware expiry; group searching inheritance;
UUID; root-inclusive empty/newline paths; optional authoritative field selections;
quoted/negative terms and their bounds; real present field-name metadata; separate
public custom values and own/ancestor tags; all/default/none draft actions; array
ownership, browser metadata invalidation and lightweight delta preservation.

Native DTO/save-reopen tests use synthetic vaults and representable tags. Literal
`tagNames` arrays retain their current in-memory boundaries, but the vendor KDBX
writer joins tags with semicolon and its reader splits on semicolon/comma/Tab
then trims. Individual stored tags containing those separators or surrounding
whitespace can lose their boundaries on reopen. Search normalization does not
repair that preexisting storage limitation. Full snapshots rebuild field-name
metadata; favorite/group-expansion deltas retain old entries and do not rebuild
entry metadata.

Actual component scenes cover light/dark/custom, both languages and 1280/320px,
current-query/remembered-option states, local drafts, mode selection, keyboard
focus, Apply/Cancel/Reset and named actions. Chrome component execution and
screenshots are not native WebView, OS IPC or real KeePass GUI proof.

Official 68-case search coverage retains the original18-case corpus, the 30-case
terms/names corpus and 20-case values/tags corpus. The old 18 receipt records seven
differences. Two earlier custom-name/joined-tag expectations now agree under the
new explicit candidate rules; those historical results are retained separately.
The final11 differences are canonical composition, sharp-s collation, dotted-I,
legacy cross-field phrase, extra dashed UUID candidate, 4097-unit and 129-term
refusal, internal and empty field-name exclusion, protected custom and linked
custom exclusion. The repeated15 parser cases count once. Agreement counts are
bounded corpus evidence, not full search-engine compatibility.

Protected/password/history/dereference values, XPath, complete .NET regex and
invariant collation, full SprEngine, native WebView/Windows/Android, real providers,
large real-vault performance and complete process memory erasure remain outside
this batch. No user vault, live provider, shared clipboard or real system input
was accessed. Subsequent native 130–135 work and its intentional invalid-regex
inversion correction require their own assembled-source verification.
