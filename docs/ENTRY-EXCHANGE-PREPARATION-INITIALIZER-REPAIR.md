# Entry-exchange preparation initializer repair

Prepared on 2026-12-05 from the complete v6 exchange composition
`bcd28f9e6a4fe2d6aced82c7db5938196817a4c6`, tree
`0d2a64e705b58ba2bc9abf52860e7ab6481cec71`.

The sole verifier's native runtime completed with 1625 library tests passing,
four ignored, two Android ACL tests passing, and empty main/doc test harnesses
passing. The subsequent Clippy stage reported one product error:
`field_reassign_with_default` at the `Preparation::default()` initialization and
immediate `allow_nested_history = entry_exchange` assignment in
`src-tauri/src/vault/import/keepass_xml.rs`, original lines 709-710.

## Equivalent initialization

The repair replaces only those two statements with a struct initializer setting
`allow_nested_history: entry_exchange` and retaining
`..Preparation::default()`. `prep` remains mutable for all existing later writes.
No lint suppression, dependency change, default override or branch change is
introduced.

The actual `Preparation` type uses derived `Default`. Its complete nine-field
layout was inspected and compared as a scoped block, together with the actual
derived `KeePassXmlCounts` layout:

| Field                  | Preserved value after initialization                       |
| ---------------------- | ---------------------------------------------------------- |
| `counts`               | Derived counts with groups/items/history/binaries all zero |
| `identities`           | Default empty UUID set                                     |
| `icons`                | Default empty UUID set                                     |
| `binary_ids`           | Default empty index map                                    |
| `binaries`             | Default empty protected-value vector                       |
| `expanded`             | Zero                                                       |
| `fields`               | Zero                                                       |
| `legacy`               | False, before the unchanged metadata-derived assignment    |
| `allow_nested_history` | The existing `entry_exchange` boolean                      |

The same `Preparation::default()` is called once in both forms. The explicit
field expression only reads the existing `Copy` boolean; replacing the default
false boolean has no destructor or side effect. The ordinary XML entry point
still passes `false`, and the exchange entry point still passes `true`. The
nested-history rejection gate, restoration branches, validation/resource limits,
and publication flow remain byte-identical outside the initializer.

Whole-file raw-byte inverse comparison passed: replacing the single new
initializer with the original two statements reproduces all 30230 original
source bytes. The repaired file has 30258 bytes. The original Git blob also
matches the immutable `final-source-v6` source byte for byte. All existing test
files, registrations, fixtures and assertions remain unchanged.

The source-only repair agent ran no tests, compiler, formatter, npm/Cargo command,
build or UI. Existing domain/security/maintenance references and TODO remain
with the integration owner; this equivalent syntax change alters no documented
type, default, ownership or behavior contract.

## Retained evidence and continuation

Original immutable log:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-exchange-verification-gate-20261205-v1/verify-continuation-v6.log`

SHA-256 independently checked:
`05942e292203644f24f99b1a3992f6b5330bb0b04213291d82f30e0b9abe6b61`.
The adjacent `verify-continuation-v6-receipt.json` records the attempt from
`2026-12-04T23:55:05.700Z` to `2026-12-05T00:03:03.988Z`, exit 101, unchanged
frozen source and all original failures retained. Its freeze SHA-256 is
`c8627b9f1c47a700479cb79e8767ce5d5693a327f4ee18581258e396a86c8625`.

Root integrates the complete repair with `git cherry-pick -x`. The sole verifier
retains the successful native stage, earlier 27 canonical passing stages, one
production build and five official interoperability stages. Only the failed
Clippy stage 29 resumes. This repair does not claim an executed Clippy pass;
the original v6 RED and earlier RED artifacts remain immutable.
