# File and FTP Auto-Type URL projection repair

## Evidence and scope

This repair follows the sole verifier's executed PowerShell 5.1/.NET 4.8
`System.Uri` comparison and complete native URL probe. The frozen original
library run reported 1,689 passes, one failure and four ignored tests. The
original failure is
`sequence_metadata_file_url_parts_cover_dos_root_localhost_and_unc_sources`.
Neither that test body nor its expected values are changed.

The comparison covered 55 inputs and 327 component projections: 293 exact
matches, 30 already recorded compatibility boundaries and four additional
differences from these three inputs:

| Input                                                        | Component | Executed official result | Original native result |
| ------------------------------------------------------------ | --------- | ------------------------ | ---------------------- |
| `file:///C\|/Synthetic/a.txt`                                | PATH      | `C:/Synthetic/a.txt`     | `C\|/Synthetic/a.txt`  |
| `file://server/C:/Synthetic/a.txt`                           | HOST      | `server`                 | empty                  |
| `FTP://synthetic-user:synthetic-pass@example.com:2121/a?q=1` | PATH      | `/a%3Fq=1`               | `/a`                   |
| Same FTP input                                               | QUERY     | empty                    | `?q=1`                 |

All credentials in this document and the prepared fixtures are synthetic.
The unchanged 30 boundaries are outside this repair's compatibility claim.

## Bounded production changes

`platform/autotype/metadata.rs::url_component` still returns SCM and RMVSCM
from the original lexical path. Uppercase SCM, literal drive bars, credentials
and fragments in RMVSCM therefore retain their original bytes.

For admitted file URLs, an authority discarded by the file URL parser is
independently validated with the locked `url::Host::parse` before supplying
HOST. This applies only when the original file-DOS predicate is false and the
parsed host is absent. Raw authority is never returned as an unchecked host;
credentials, ports and forbidden host characters must still be refused. The
existing explicit localhost projection remains intact.

The original file-DOS PATH branch still strips its single leading slash.
Within that branch only, an ASCII drive letter followed by `|` is projected
with `:`. Host-prefixed UNC paths do not enter that branch, so the executed
`file://server/C:/Synthetic/a.txt` PATH remains `/C:/Synthetic/a.txt`.

For an admitted FTP URL with a parsed query, the parsed path and `?` plus
query are passed to `Url::set_path`, and the query is cleared. The path setter
encodes question marks while retaining existing percent encodings; authority,
credentials and fragment remain separate. HTTP(S), all lexical projections,
URI admission budgets and the native compiler are unchanged.

The dependency remains the locked `url` 2.5.8, Cargo checksum
`ff67a8a4397373c3ef660812acab3268222035010ab8680ec4215f38ba3d0eed`.
The local locked source was read without execution: `Host::parse` validates
decoded host text with the URL deny list and IP/domain handling; `set_path`
documents preservation of existing percent encoding and retains the suffix.
No dependency is added or changed.

## Prepared regression coverage

The sole authorized change to an existing actual-entry expectation corrects
only FTP PATH `/a` to `/a%3Fq=1` and QUERY `?q=1` to empty. All other original
metadata and actual-entry test bodies and expected values are preserved.

One appended actual-entry group covers both executed file inputs through
`compile_entry_autotype`, token parsing and finalization. It asserts all nine
projections, text-only tokens, unchanged database/cache/dirty/revision/time,
no password-reference flag, no finalization mutation and HOTP counter zero.
The existing terminal file-macro group remains unchanged.

One appended metadata group covers the executed FTP input, an existing
percent-encoding plus query/fragment variant, an empty FTP query, and six
invalid file authorities across every parsed selector. The two added FTP
variants and invalid-authority cases are prepared regression expectations;
they are not additional executed official-oracle results.

The original modules registered 11 metadata and 28 actual-entry groups.
The prepared source registers 12 and 29 respectively, for 41 affected groups.

## Preservation review

Builtin UTF-8/byte/hash review inverted only the bounded production edits,
the two appended groups and the authorized FTP PATH/QUERY expectation.
All three recovered files match both the complete base Git blobs at
`b25b2479a854400a276fdffaf0557f6ef0a744b1` and the frozen
`formatted-source-v2` original files byte for byte.

| File                                                | Original bytes | Prepared bytes | Original SHA-256                                                   | Prepared SHA-256                                                   |
| --------------------------------------------------- | -------------: | -------------: | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `src-tauri/src/platform/autotype/metadata.rs`       |           5818 |           6877 | `e79fae0feb0dc241df81a354bf1ac35148544f2a193b8ad31c70f3d6a4c9558e` | `6a28fdc706eb088765c0d99c4cf59aa49c9d85fff9f28e3b92089759bd001330` |
| `src-tauri/src/platform/autotype/metadata_tests.rs` |          13552 |          16217 | `26070e600ee5bf48a95643f199ba3cf421fba38dc7ccbd62e41e77d87703e89c` | `9c18b51a2ba822c8d48d62e813ece4ccc1901bf69d0f4087b7d6eb344705e398` |
| `src-tauri/src/vault/autotype_values_tests.rs`      |          48964 |          50998 | `be20d54073b92808eb6d34eeb96465937b57262f29a70a500c4b9c3ddf61379d` | `9dbfb16206327c1f9dc95b1781a3eba641d64c4921f54333b622560d7f83cba9` |

The official JSON fixture, Cargo manifest/lock and complete parent compiler
`src-tauri/src/platform/autotype.rs` remain byte-identical. The fixture is
12,738 bytes with SHA-256
`6cb09f7d5b1b749bc62196c1d0e225a4703f1d949f9152d6bec6dd5c5978394d`;
the compiler is 50,539 bytes with SHA-256
`8fd1689cbf70d57299e8033fc101b848f8aae8ef82b144053d02284243fb458b`.

## Retained executed artifacts and acceptance gap

The sole verifier retains the immutable evidence under
`.workbuddy/todo-verification/autotype-url-verification-gate-20261207-v1`:

| Artifact                                           | SHA-256                                                            |
| -------------------------------------------------- | ------------------------------------------------------------------ |
| `canonical-28-complete-rust-v2.log` (176007 bytes) | `e9359b95b9cf8d723752ed3dfad78a1f9f0e01e0ce0feae524e03ee86ab733eb` |
| `url-oracle-raw-comparison-v1.json` (306866 bytes) | `739817659c88b61be00d00c4a58e6a086af02f03c8c01941e2ce6c42c556bf74` |
| `official-url-result-v1.json`                      | `e1a08a571ffc9d32e9810610f33499133b1300cc86afd7b50eeaacda00717d90` |
| `native-url-result-v1.json`                        | `ccc8a88b5f84d685920b27861c9e073d4108fc7285c0817de86504a3bfef350e` |

The repair agent performed only source/Git and builtin string/byte/hash
review. It did not execute a parser, formatter, compiler, test, build, browser,
product UI or independent oracle. These prepared sources have no new runtime
pass claim. The sole verifier preserves the 1,652 unaffected native passes and
continues the affected closure and deferred checks in the assembled candidate.
Its unified acceptance owns formatting, native behavior and the final build.

The documentation currency gate identifies a changed URL projection contract.
Root owns shared `data-contracts.md`, `security-model.md` and maintenance
currency at integration; this focused document supplies the exact bounded
contract and evidence without concurrent shared-reference edits. No broad
TODO is checked. Integrate the complete repair commit with `cherry-pick -x`,
not loose production-file copies. The earlier import/custom-icon acceptance
remains a separate frozen milestone.
