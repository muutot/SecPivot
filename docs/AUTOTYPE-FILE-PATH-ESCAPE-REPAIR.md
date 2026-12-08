# Explicit file path escape repair (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original failures and preparation history; use
that report for executed results and the two remaining PATH differences.

## Retained executed failure

The sole verifier retained one actual PATH difference among 81 comparisons from
nine file-query inputs at
`.workbuddy/todo-verification/batch-convergence-gate-20261208-v1/file-query-comparison.json`.
Its independently rechecked SHA-256 is
`3406270618715b9650dcbe73f158a11c2b84786318dc55a8ed0d2388576a0f25`.
The compared source is `ce717c1cd76801e027e6708c92cc534299ee4293`.

The exact failed source is
`file:///C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored`.
Official PATH is `C:/Synthetic/a%3Fb/c%3Fx=/%3Fnext`; the retained native
PATH is `C:/Synthetic/a%3Fb%2fc%3Fx=%2f%3Fnext`. Both QUERY values are empty.
This executed difference justifies the one corrected existing metadata
expectation. The prior file-query repair and its failure history remain in
`docs/AUTOTYPE-FILE-QUERY-REPAIR.md`.

## Official source and delegated characterization

The retained official reference is
`.workbuddy/todo-verification/autotype-url-layout-verification-gate-20261207-v1/official-reference-inputs-v1/Uri.cs`,
SHA-256 `a5ed80fa3cfbe22a018bff93e8ad8326f8b7abf724eba0629bc1bc3825e41d69`.
`GetCanonicalPath` at lines 4573–4677 partially unescapes dots, forward slashes
and permitted backslashes for explicit file paths before compression, while
excluding implicit file paths. `UnescapeOnly` at lines 4734–4793 scans each
percent triplet once, including unmatched triplets. `Compress` at lines
4802–4965 converts backslashes, preserves repeated internal separators and
keeps DOS drive protection. It does not justify arbitrary percent decoding.

The sole verifier, without running this repair source, characterized twelve
synthetic PATH inputs and seven further nine-component controls using Windows
PowerShell 5.1.29712.1000, CLR 4.0.30319.42000 and System.dll 4.8.10004.0.
These are official-only executed evidence, not native repair acceptance:

| Artifact under the current convergence gate | SHA-256                                                            |
| ------------------------------------------- | ------------------------------------------------------------------ |
| `file-escape-supplement-vectors-v1.json`    | `a4a0f758fa9c5bd30d87d6153b3ee7da8f8ae08f00581bd0fc5ea999013bd4a0` |
| `official-file-escape-supplement-v1.json`   | `026a7d5cd5d252bcb347963283b50af13c4632cc8703490ddf85484c9df2675d` |
| `file-escape-controls-vectors-v1.json`      | `074d352b8bf6390b15f86a4470b0c6ce979ccc0555610be6b0865dd6d7e567bf` |
| `official-file-escape-controls-v1.json`     | `8a2a594ca23f12c306f3fc93aff0aba27000dd5ca4ba9f2421ad4d040b820857` |

The explicit-file outputs support single-layer separators, encoded dot
segments, query text joining PATH before compression, case-insensitive file
schemes, UNC paths, embedded encoded dots and preserved `%252F`. The apparent
macros retain encoded braces and repeated internal separators. HTTPS and FTP
keep their separator escapes; the implicit DOS source escapes its literal
percent signs rather than interpreting them.

Two additional official characterizations remain explicit compatibility
boundaries. For `ws://example.com/a%2Fb%5Cc%2Ed`, official PATH is `/a/b/c.d`;
the current native expectation `/a%2Fb%5Cc%2Ed` is an unchanged behavior
control outside this file-only repair and must not be reported as official
equivalence. For `file:///C:%2FSynthetic/a`, official PATH is empty because
the encoded separator is not a valid DOS root boundary; this extra probe is
outside the prepared admitted-file vectors and this repair changes no such
admission rule. Native acceptance for that extra boundary is not claimed.
Full .NET Uri and WebSocket compatibility remain open in TODO.

## Bounded implementation

`platform/autotype/metadata.rs::url_component` preserves its existing
file/FTP query folding. After that fold, only explicit file URLs pass through
the private `unescape_file_path_dots_and_slashes` helper. It decodes one layer
of `%2E`, `%2F` and `%5C`, case-insensitively, and skips each complete percent
triplet once. Other escapes, including `%3F`, `%20`, encoded braces and
`%252F`, stay encoded. The helper returns no replacement when nothing changed.

When replacement is needed, the pinned url 2.5.8 `Url::set_path` applies the
existing special-file path normalization and dot-segment compression while
retaining authority, credentials, query and fragment ownership. SCM/RMVSCM
still use the original source before parsing. Implicit DOS/UNC paths retain
literal percent treatment; HTTP(S), FTP, WS(S), mailto, unknown selectors,
bounds, host admission and terminal-value ownership retain their existing
paths. No filesystem, share, network, provider, clipboard, OTP or OS-input
operation is added, and no dependency, IPC type, config or vault schema changes.

## Prepared complete regressions

The one appended metadata group,
`sequence_metadata_explicit_file_escape_normalization_keeps_path_and_source_boundaries`,
contains eight explicit-file sources with all nine selectors (72 checks),
plus HTTPS, FTP, WS and implicit-DOS preservation controls. It covers the
exact retained RED, decoded forward/backslash dot segments, double escapes,
query-derived dot segments, UNC, embedded encoded dots and literal macros.
The WS control explicitly documents its known official mismatch.

The one appended actual-entry group,
`entry_values_file_path_escapes_keep_terminal_text_and_complete_read_only_state`,
contains five sources through protected and unprotected URL fields. It uses
real native compilation, parsing and finalization in a synthetic read-only
session. Complete Text-only projections, false password-reference flags, no
mutation state, HOTP zero, whole Database equality, cached snapshot equality,
session metadata equality and unchanged read-only state are asserted.
No test sends OS input or reads user vaults.

Only the one official-proven old metadata expectation changes. All prior
metadata and actual-entry bodies remain otherwise intact. Static registrations
are 23 metadata and 36 entry groups, including the pre-existing ignored emitter.
These are prepared source counts, not executed coverage.

## Static whole-file preservation

Against complete base `31a1b7ebe4e13d531af346321ca76484be288b60`, built-in
UTF-8/string/byte/hash review removed the complete 335-byte production call
and 1002-byte helper, removed the complete 3018-byte metadata and 3283-byte
entry groups, and reversed only the one corrected old metadata expectation.
All three recovered files match their complete original Git blobs byte for
byte, with the original hashes below. No selective test-body restoration or
product execution was used.

| File                                                | Original bytes | Prepared bytes | Original SHA-256                                                   | Prepared SHA-256                                                   |
| --------------------------------------------------- | -------------: | -------------: | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `src-tauri/src/platform/autotype/metadata.rs`       |          11458 |          12795 | `64c1bfea293eb2ab819c2f931d79364513f53d6fc4755eceb3edfdb3faaba9d8` | `cd2dad647aa918a4f41acf2827cf0bac9d922770bdedb3ecfb84178559f934a8` |
| `src-tauri/src/platform/autotype/metadata_tests.rs` |          37401 |          40415 | `268bb524f362ae329b511011c1a6c5ebb3382df4d7104248d320b44b8bde0599` | `aec6e3a7cb211fff2581e3b29d04b3066f0e4c4ca6fd04816cd962685388567d` |
| `src-tauri/src/vault/autotype_values_tests.rs`      |          66378 |          69661 | `1d1ba3f1f537c6ecaecd2fb26d9f6210a059182455d450943d6cfad3de9ae328` | `a3b514633d9db60cd66002e3d211ce06b166c46749585ee83aa15d482803a470` |

## Integration and acceptance ownership

This repair agent performed source/Git and built-in static preservation review
only. No product test, compiler, formatter, Cargo command, build, UI or official
runtime ran here. The sole verifier owns formatting and affected native
file-component, terminal/HOTP/replay/command acceptance together with the
remaining composed batch and its one final build. Preserve the original RED
and the extra official mismatches; continue affected or unexecuted scopes
without rerunning unrelated successes. No TODO item is closed here.

The mandatory documentation currency gate identifies a changed file PATH
contract and a documented WebSocket compatibility boundary. Root owns shared
`data-contracts.md`, `security-model.md`, `project-structure.md` and
`maintenance-workflow.md` currency at integration; this focused document supplies
the exact contract and evidence within non-overlapping repair ownership.
The theme-token gate is not applicable because no CSS or markup changes.
Integrate this complete logical commit through full-hash `cherry-pick -x`.
