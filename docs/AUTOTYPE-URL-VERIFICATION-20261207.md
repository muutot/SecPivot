# Auto-Type URL composition acceptance — December 7, 2026

The assembled literal URL, FTP and explicit file-URL batch has passing composed
evidence for all **29 canonical verification stages**. Native acceptance is
**1,692 distinct composed passes and four ignored tests**. This combines the
actual final affected modules (**40 passes, one ignored**) with **1,652 retained
unaffected passes and three ignored tests**. The full library was not rerun.
The original complete run remains **1,694 registrations: 1,689 passes, one
failure and four ignored tests**, with its original RED receipt intact.

Independent comparison covers **63 public synthetic inputs and 399 selectors**:
**327 exact matches, 30 historical compatibility differences and 42 explicit
invalid-file-authority refusal differences**. The four new product differences
are resolved. The original 55-row official execution is retained; only the
additional eight rows were executed against the official adapter. The final
native projection probe executed all 63 rows once.

The final source is verifier commit
`41e32641f2b3a150ce5e99c55f2d3c1751302a23`, equal to Main
`2d8fd52bfb97488c94751e311c479b77bf312c70`, tree
`bc47c25a098c1d0ed31bef0abdfe9013d7f1e6c7`. This report adds only this Markdown
file. The complete `npm run verify` command was not invoked; its exact 29 stages
are composed from executed results and source-bound reuse. **No broad TODO is
checked**: the formal audit remains 72 partial items and eight decisions.

## Accepted behavior

`URL:SCM` and `URL:RMVSCM` use bounded literal first-colon projection. Scheme
case, Unicode, spaces, backslashes, command text and macro-looking source text
remain literal. Removal skips exactly two forward slashes. Recognized
projections reject controls and inputs beyond the native 64 KiB byte budget;
unknown components remain unresolved according to the existing compiler policy.

Parsed components admit the assembled HTTP(S), FTP and explicit file-URL
policies. FTP retains native default and explicit ports, credentials and lexical
source text. Its question mark belongs to escaped PATH text, with QUERY empty,
matching the executed Windows `System.Uri` behavior. Existing percent encoding,
a second question mark, fragments and an empty question suffix are covered by
actual supplemental official and native executions.

Explicit file inputs cover DOS drives, Unix absolute paths, UNC hosts and
localhost. A DOS `C|` projects PATH with `C:` while the lexical source retains
its bar. A validated host discarded by the file parser before a drive path is
restored for HOST; host-prefixed drive PATH retains its slash. File PORT is
`-1`. Credential, port and invalid-host authority forms remain explicitly
refused. See [AUTOTYPE-LEXICAL-URL-PROJECTIONS.md](AUTOTYPE-LEXICAL-URL-PROJECTIONS.md),
[AUTOTYPE-FTP-URL-COMPONENTS.md](AUTOTYPE-FTP-URL-COMPONENTS.md),
[AUTOTYPE-FILE-URL-COMPONENTS.md](AUTOTYPE-FILE-URL-COMPONENTS.md) and
[AUTOTYPE-FILE-FTP-PROJECTION-REPAIR.md](AUTOTYPE-FILE-FTP-PROJECTION-REPAIR.md).

Actual entry compilation and finalization exercise terminal output and
text-only tokens, password-reference flags, complete database/cache/dirty/
revision/time preservation, read-only behavior and HOTP counter zero. New URL
outputs do not recursively execute their macro-looking values. Existing date,
HTTP, IPv6, IDNA, refusal, bounded-input and broader entry-value scopes remain
covered by the executed final affected modules and retained exact-source scopes.

## Independent official comparison and retained failures

The adapter contains the complete original KeePass `UrlUtil.GetScheme`,
`UrlUtil.RemoveScheme` and `FillUriSpecial` component switch. Its thin wrapper
supplies literal input and calls actual `new Uri`, Host, Port, AbsolutePath,
Query and UserInfo with the original first-colon credential split and exception
policy. It never calls recursive SPR compilation or OTP execution.

Actual execution uses Windows PowerShell **5.1.29712.1000**, Desktop edition,
CLR **4.0.30319.42000**, and the Windows .NET Framework `System` assembly,
version **4.0.0.0**, file version **4.8.10004.0**. PowerShell Core is not the
oracle. Complete UTF-8 input/output, executable identity, runtime versions,
adapter and source hashes, logs and receipts are preserved.

The initial full native run fails at the unchanged file-row assertion for
`file:///C|/Synthetic/a.txt`: native PATH contains `C|`, while its fixture and
actual official PATH contain `C:`. The complete probe additionally identifies
HOST loss for `file://server/C:/Synthetic/a.txt` and FTP PATH/QUERY disagreement
for the synthetic credential URL ending in `/a?q=1`. Official PATH is
`/a%3Fq=1`, QUERY empty; the original native and prepared entry fixture return
`/a` and `?q=1`. All four original differences remain in the raw comparison.

Independent repair `fb18a556f5d31989d51c921d30855cb50828b58d` corrects only those
bounded production paths, adds two complete regression groups, and changes
only the existing entry fixture's official-proven FTP PATH/QUERY expectation.
The original file-row oracle and every other original test body remain intact.
Root independently reviews the complete inverses before integrating through
`cherry-pick -x`. The final native probe agrees with all four original official
values. The complete original 15-row official JSON fixture remains unchanged.

The 30 historical differences remain explicit: compressed native versus
expanded official IPv6 HOST, ASCII native versus Unicode official IDNA HOST,
and seven parsed components for each of four already recorded refusal inputs.
The six new invalid authorities contribute 42 parsed-component refusal
comparisons; their two lexical components each match the official helpers.
These policy refusals are differences, not equality claims. All final prepared
value expectations agree with the actual official outputs. There are zero new
product differences and zero fixture-versus-official differences.

## Source closure, formatting and composed verification

Independent Git blob review compares all **1,556 tracked blobs** with the final
checkout and complete extracted source archive. All bytes, lengths and SHA-256
values agree. All 65 dependency manifests, their pinned versions, installed
lock and committed locks remain exact. Both native probes resolve the same 72
package identities from the committed product lock. The complete final Main
tree matches the verifier source.

The original whole formatter ran once. Its three changed Rust files have a
complete token preservation proof; the original bounded PATH-arm proof-driver
correction is retained. After the independent repair, scoped formatting changes
six files: two Rust files only in whitespace, three currency documents only by
removing one exact excess blank line each, and the focused repair document only
in table padding/rule widths. Complete tokens, textual/code cells and all other
1,550 source blobs remain exact. Style commit
`41e32641f2b3a150ce5e99c55f2d3c1751302a23` is independently reviewed and integrated
as a complete cherry-pick. The whole formatter is not repeated.

Original G3 native fixture functions retain their complete token bodies, with
two obsolete FTP negative-only inputs explicitly replaced by unsupported mailto
inputs when FTP is admitted. A third replacement belongs to a new lexical
refusal group, not an old G3 body. Through the later repair, the original
metadata functions remain intact, and only the one complete FTP entry expected
string receives the official-proven correction. Date functions and the entire
lexical/admission prefix are unchanged. All other **530 native blobs** remain
exact to the initially executed source.

| Scope                          | Final evidence                                                            |
| ------------------------------ | ------------------------------------------------------------------------- |
| Canonical stages               | 29 accepted; 24 retained, five updated                                    |
| Final format check             | PASS                                                                      |
| Metadata module                | Actual 12 PASS                                                            |
| Native entry-values module     | Actual 28 PASS, one ignored                                               |
| Native library union           | 1,692 composed PASS, four ignored, zero final failures                    |
| Remaining targets              | Actual bin zero tests, Android ACL two PASS, docs zero tests              |
| Auto-Type replay               | Actual 42 PASS plus one alternate-platform fixture PASS                   |
| Auto-Type values command       | Actual 15 PASS                                                            |
| Full all-targets Clippy        | PASS                                                                      |
| Official/native URL comparison | 399 comparisons; 327 exact, 30 historical differences, 42 strict refusals |
| Frontend groups                | Retained 1,830 distinct groups                                            |
| Rendered UI                    | Retained 110 canonical PNGs                                               |
| Vite frontend build            | Reused single sealed G3 build, 86 outputs; zero G4 builds                 |

The final affected module runs replace exactly 39 original registrations with
41 final registrations. The distinct union contains 1,696 names: 1,692 passes
and four ignored tests. No successful unaffected library scope is rerun.
The original full RED is never rewritten as PASS. Final compilation and Clippy
cover the complete repaired native crate; frontend artifact reuse does not
stand in for Rust execution.

The Android ACL fixture's generated manifest is a real non-Git input. Its
complete bytes match the executed remaining-target receipt and are separately
sealed as `android-acl-generated-manifest-v6.json`; other ACL inputs are tracked
and exact. An initial static composer incorrectly looked for that generated
input in the Git map. Its correction is retained; no product test is repeated.
Likewise, an unexecuted continuation draft used Cargo `--tests`, which selects
all targets with `test = true`; explicit bin/integration targets replace that
argument before execution to avoid an unintended full library rerun.

## Frontend reuse, exclusions and sealed evidence

All 282 frontend/script records, 253 Vite inputs, 35 scripts, 112 vendor blobs,
protected theme/settings references and settings cards remain unchanged. The
previous Svelte check, settings contract, frontend and command scopes retain
source-bound evidence. The replay source closure explicitly expands its 17
dynamic production inputs; its changed metadata module receives actual final
execution. The earlier G3 closure omitted that dynamic name expansion while
those modules were unchanged; its historical report remains untouched.

The approved compact layout and existing 110 rendered PNGs are retained from
[ATOMIC-IMPORT-ICONS-VERIFICATION-20261207.md](ATOMIC-IMPORT-ICONS-VERIFICATION-20261207.md).
No frontend production, CSS, markup, configuration or dependency bytes change
in G4, so Root authorizes reuse of that one sealed Vite build. Existing Svelte
warnings remain recorded. The literal native probes emit expected dead-code
warnings for unused date helpers; full product Clippy passes.

Four later URL units remain outside G4:
`2db8bca9c8c54b8b234faace3624d96814945a4d`,
`fe2c9a6d2eba9c0f625649f1823de91b4d37a630`,
`11518ac6648f9522f55218dfe4c65ac1834d4a0a` and
`3ca23e0c4339c26b1299110d67e34cc6f356e717`. Their 14 prepared groups and the
later Auto-Type settings layout composition are excluded, unexecuted here and
reserved for a later assembled acceptance with its own affected frontend build.
No roadmap completion or later-unit acceptance is inferred from this report.

Authoritative G4 artifacts are under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/autotype-url-verification-gate-20261207-v1`:

| Artifact                                        | SHA-256                                                            |
| ----------------------------------------------- | ------------------------------------------------------------------ |
| `freeze-v4.json`                                | `e162eecd2e6aa61a12146c546126a12d71eddd1565ce312d82e941587ff54526` |
| `final-formatted-autotype-url-source-v4.tar`    | `1c6f2ac2c710db1269967803d722173988d68d08486e36091307a7c4317f87db` |
| `final-native-union-and-source-closure-v6.json` | `f45d0a609e71297aa81480cb1031a7016cfe15fe9ce7c1fba072cafc38e2e47c` |
| `url-oracle-final-comparison-v2.json`           | `534d8210a77b01af53e8802b19a359791453f15f419e8e6ac009b7dbbd77475e` |
| `canonical-composed-acceptance-final-v6.json`   | `6bab7e776a9500c0e9cf6f5ff3ff9ae0cc6246635f6159e481cf1cd0d6b22e15` |

The final ledger retains the complete sealed G3 ledger by exact identity and
adds new G4 sources, runners, receipts, original REDs, corrections, official
reference inputs and native probe inputs. Source snapshots are represented by
complete manifests and archives; dependency junctions, caches and temporary
folders are excluded. The final report receipt binds this complete report
commit and hash, stage map, ledger and final source without circular hashes.
Only the new G4 artifacts and their retained G3 references require the final
integration audit; old successful checks and builds are not executed again.

Executed paths use public synthetic data and dedicated temporary folders.
No real vault, live provider, shared OS clipboard, native WebView or OS input
is exercised. URL projection probes open no network or file resources. No push
is performed. Root owns shared
reference currentness and integrates the complete report through
`cherry-pick -x` before admitting the next composition.
