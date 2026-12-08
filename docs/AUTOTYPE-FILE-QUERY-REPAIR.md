# File URI query projection repair (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original failures and preparation history; use
that report for executed results and remaining compatibility/platform boundaries.

## Retained executed failure

The sole verifier's G5 comparison reports six product differences and six
prepared-fixture differences from three explicit file URI inputs. Its original
report remains unchanged at
`.workbuddy/todo-verification/autotype-url-layout-verification-gate-20261207-v1/url-oracle-raw-comparison-v1.json`.
The independently rechecked SHA-256 is
`ecf0132f4b039670069df67dc28fd9d3b47aed037a03e523a9379e92881f0515`.
Its source is `548d0617b93a9149d370c7fe01b4284f56c8aea3`, tree
`9bf34d149252d483dc2a7c808fb66ed962fe6210`. The official runtime is Windows
PowerShell 5.1.29712.1000 with System.dll file version 4.8.10004.0.

The exact executed inputs are:

- `g5-explicit-file-normalization-20`:
  `file:///C:/Synthetic/a%20b.txt?x=1#fragment`.
- `g5-implicit-explicit-reserved-35`:
  `file:///C:/Synthetic/a%20b.txt?x=1#f`.
- `g5-explicit-entry-terminal-39`:
  `file:///C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f`.

The first two official PATH values are `C:/Synthetic/a%20b.txt%3Fx=1`.
The third is
`C:/Synthetic%20Path/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D%20.txt%3Fx=1`.
All three official QUERY values are empty. The original native PATH values omit
the `%3Fx=1` suffix and return `?x=1` as QUERY. These actual outputs justify
correcting the corresponding two old metadata rows and one old entry expectation.

## Bounded source change

`platform/autotype/metadata.rs::url_component` extends the existing FTP
path/query folding branch to admitted file URLs. When a parsed query exists,
the current path and `?` plus query pass through `Url::set_path`, then QUERY is
cleared. The locked url 2.5.8 source documents retention of existing percent
encoding; its setter preserves the suffix separately, and its path encoding
includes question marks. No dependency changes or parser execution were used
for this source review.

SCM/RMVSCM still project the original literal source. Existing percent escapes,
fragment separation, DOS versus UNC path prefixes, drive bars, host admission,
localhost, credentials, input limits and terminal output ownership retain their
current paths. Implicit file sources already escape `?` before parsing, so they
have no parsed query to fold. Network URL query handling outside FTP is unchanged.
No file, share, network, provider, command or native input operation is added.

The earlier normalization document's prepared query expectation is superseded
by the executed G5 result above; its prior preparation remains historical.
G4 acceptance stays sealed in `docs/AUTOTYPE-URL-VERIFICATION-20261207.md`.

## Prepared complete regressions

One appended metadata group,
`sequence_metadata_file_queries_join_escaped_paths_without_absorbing_fragments`,
covers all nine selectors for the three exact failed inputs and six further
variants: an empty query, repeated question marks with retained percent escapes,
UNC, localhost, a fragment containing a question mark, and apparent macros in
query text. It prepares 81 component comparisons. The six extra variants are pending
regression expectations, not additional executed official comparisons.

One appended actual-entry group,
`entry_values_file_query_paths_remain_terminal_read_only_and_source_preserving`,
uses the three exact failed inputs and a UNC query containing
`{PASSWORD}{HMACOTP}{ENTER}`. Each runs through protected and unprotected URL
fields, native compilation, token parsing and finalization in a read-only
synthetic session. Complete expected projection text, Text-only tokens before
and after finalization, no password-reference flag, no mutation result, HOTP
counter zero, whole Database equality, cached snapshot and session metadata
equality are asserted. These sources send no OS input and use no user vaults.

All original test bodies remain except the three official-proven expectation
corrections. Static registration counts change from 21 metadata plus 34 entry
groups to 22 plus 35. These are source counts, not executed coverage; the
existing ignored artifact emitter remains ignored.

## Static preservation review

Against complete base `bcf81faec5764bbda77c08f0bbb54dc08fa4b1ce`, builtin
UTF-8/string/byte/hash review removed each complete appended group and reversed
only the stated production edits and expectation corrections. All three
recovered files match their whole original Git blobs byte for byte.

| File                                                | Original bytes | Prepared bytes | Original SHA-256                                                   | Prepared SHA-256                                                   |
| --------------------------------------------------- | -------------: | -------------: | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `src-tauri/src/platform/autotype/metadata.rs`       |          11452 |          11458 | `ffcae6bcea89cb3a4499c827d9a450caf39377766b2d55f88745bd605f736fdf` | `64c1bfea293eb2ab819c2f931d79364513f53d6fc4755eceb3edfdb3faaba9d8` |
| `src-tauri/src/platform/autotype/metadata_tests.rs` |          34458 |          37401 | `0799eeb5fb29ceaff70c51b2979386ad8d8543fe537df2ecf98683ff6de2aee0` | `268bb524f362ae329b511011c1a6c5ebb3382df4d7104248d320b44b8bde0599` |
| `src-tauri/src/vault/autotype_values_tests.rs`      |          63090 |          66378 | `26c0fed252394e199acbc197f27ed9941b564b75ffa5433ef1f805c1eedaa408` | `1d1ba3f1f537c6ecaecd2fb26d9f6210a059182455d450943d6cfad3de9ae328` |

## Delegated acceptance and integration

The repair agent performed source/Git and builtin static preservation review
only. No product test, compiler, formatter, build, UI or new official oracle
ran here. Formatting and runtime acceptance remain with the sole verifier on
the assembled G5 candidate. Preserve the original six differences and continue
only affected or previously unexecuted scopes, including file component
comparisons, the prepared groups, terminal/HOTP/replay/command regressions,
compact settings layout and the single final product build. No broad TODO is
checked by this repair.

The documentation currency gate identifies a changed URL projection contract.
Root owns shared `data-contracts.md`, `security-model.md` and maintenance updates
at integration, including removal of the stale explicit-file query assumption.
This focused document supplies the contract and evidence within the repair
agent's non-overlapping ownership. Integrate the complete logical source commit
with `cherry-pick -x`; do not copy loose production files into Main.
