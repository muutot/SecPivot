# Metafile single-record fixture slices (prepared)

This independent repair starts from the complete formatter
`e5a374e088f93b45120c185b72ab1ac4336d2345`. The latest-v5 sole verifier has
already retained passing native custom-icons, 1Password, command and LastPass
groups. Its Clippy continuation reports four
`clippy::cloned_ref_to_slice_refs` errors in
`src-tauri/src/vault/custom_icon_metafile_tests.rs`. The immutable original RED
log is
`.workbuddy/todo-verification/lastpass-icons-verification-gate-20261205-v5/canonical-29-lint-rust-v2.log`,
SHA-256 `96675f26971ad7c27a1ff988ef27c77757033525eb45ff78a55a88e1a09f47bd`.
This repair does not alter that log or treat preparation as passing Clippy.

Only four fixture expressions change:

| Original single-record slice | Borrowed slice                   |
| ---------------------------- | -------------------------------- |
| `&[save.clone()]`            | `std::slice::from_ref(&save)`    |
| `&[restore.clone()]`         | `std::slice::from_ref(&restore)` |
| `&[record.clone()]`          | `std::slice::from_ref(&record)`  |
| `&[draw.clone()]`            | `std::slice::from_ref(&draw)`    |

The existing `recorded_frame_wmf` accepts an immutable `&[Vec<u8>]`, clones
those records into its local frame through `extend_from_slice`, and returns
owned bytes. Borrowing the same one original record supplies identical bytes
to that complete helper; no reference escapes. The later ownership moves and
all other clones remain in their original positions.

The three original tests retain every assertion and oracle: complete
save/restore ownership and depth refusal, exact header/object/joint resource
limits, and rounded-rectangle weighted work/canvas limits. Neither expected
results nor test declarations, loops, bounds, counts, selectors, production
admission/rendering, command wiring or dependencies change. No lint allow or
additional mirrored test is introduced.

Builtin UTF-8 comparisons invert the four unique expressions and reproduce
the entire original 41,980-byte Git blob. The prepared file is 42,028 bytes;
all other bytes remain unchanged. The staged diff and documentation currency
gate identify only this fixture unit and its focused record. Root owns shared
maintenance currency and integrates the complete commit through
`git cherry-pick -x`.

This repair agent performs source/Git and builtin byte/hash review only, with
no parser, test, compiler, formatter, npm/Cargo command, build or product UI
execution. The sole verifier continues the actual Clippy failure and required
formatting/source-equivalence closure while retaining prior native runtime
passes. The separate late LastPass source-choice frontend RED remains open.
No broad TODO is checked.
