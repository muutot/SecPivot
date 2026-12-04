# Individually usable 1PUX website records

This earlier URL/Label unit is extended by the later protected Source/Metadata
and full archive-position unit in `docs/ONEPUX-WEBSITE-METADATA.md`. The notes
below describe the original two-field source freeze; new composed verification
is pending separately.

The native 1PUX mapper now stores every `overview.urls` record as two protected custom fields: `1Password Website N URL` and `1Password Website N Label`. Ordinals follow source array order. Repeated URLs, repeated or empty labels, empty URLs and raw whitespace remain distinct and exact. The shared field-name allocator preserves any collision with later source section fields by assigning its existing suffix.

The existing primary `URL` selection is preserved: nonempty `overview.url` wins, otherwise the first website record supplies it. Unknown website attributes remain in the complete protected Source Item archive. Additional fields use the existing protected custom-field reader and masked snapshot path; values are never returned as plaintext import rows. Both fields count against the existing aggregate text and field budgets before publication.

The mapper does not interpret source website behavior attributes or add native website policies. It does not convert per-website settings into entry-wide flags. Source matching fidelity and actual 1Password client exports remain separate TODO boundaries.

Two complete native fixture groups cover primary selection, source order and duplicate/empty/raw strings, field-name collision, masked publication, encrypted KDBX save/reopen and the actual protected-field getter. They also cover invalid URL/label shapes and aggregate field-budget refusal before publication. All previous eleven native fixture groups remain intact. These checks use disposable synthetic data only.

This development follows frozen Main `a3064f8d08722bf828c73faeaa841c71d6b9bca0` and belongs to the next assembled acceptance batch. Root performed static source/contract review and whitespace checks only. The sole verification agent will execute product, formatter and native checks; no broad TODO is checked from this implementation.
