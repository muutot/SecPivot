# Metafile multiple-check syntax repair

Prepared on 2026-12-05 from the complete formatted import/icons/layout v2 source
`0eefd824b82d0abcd9129a1cb0e8f63e2ef6306c`.

Canonical Clippy stage 29 reported three `manual_is_multiple_of` errors in
`custom_icon_metafiles.rs`, original lines 305, 413 and 414. The repair adopts
the diagnostic's exact predicate replacements:

| Original predicate     | Equivalent replacement           |
| ---------------------- | -------------------------------- |
| `size % 4 != 0`        | `!size.is_multiple_of(4)`        |
| `(count - 1) % 3 != 0` | `!(count - 1).is_multiple_of(3)` |
| `count % 3 != 0`       | `!count.is_multiple_of(3)`       |

For unsigned operands and nonzero constant divisors 3 and 4, a nonzero remainder
is exactly the negation of being a multiple. Each surrounding `size < 8`,
`count < 4`, `count < 3`, `matches!`, `&&`, `||` and parenthesis stays in its
original order. In particular, subtraction is still skipped when `count < 4`,
so the repair introduces no new underflow evaluation. Record/point/work/area
limits, full-file refusal, platform branches and native drawing are unchanged.
No lint suppression, new helper, dependency or default is introduced.

Three exact inverse replacements reproduce the complete original 21835-byte
production file; the repaired file is 21865 bytes. The inverse matches both
the full Git blob and immutable `formatted-source-v2` bytes. All other product
bytes and every original test, fixture and oracle remain unchanged. This is
separate from the two Windows geometry-oracle corrections; it changes no
runtime behavior and adds no duplicate implementation-mirroring tests.

Original immutable log:
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/import-icons-layout-verification-gate-20261205-v1/canonical-29-lint-rust-v2.log`.
Its independently checked SHA-256 is
`2c56844b65c5727817e1626dffcbbcd5741eee900c626bc9ae9194e6c8b257ce`.
The receipt records exit 101 from `2026-12-05T01:48:33.937Z` to
`2026-12-05T01:49:31.041Z`, unchanged frozen source and zero production builds.

The repair agent performed source/Git and builtin static comparisons only,
with no tests, compiler, formatter, npm/Cargo command, build or UI. Existing
domain/security/maintenance references remain current; shared references and
TODO belong to Root. Root integrates the complete commit with `git cherry-pick -x`.
After full source-equivalence review, the sole verifier retains all successful
groups and original RED evidence and resumes only failed/affected or unexecuted
scopes. This source repair does not claim an executed Clippy pass.
