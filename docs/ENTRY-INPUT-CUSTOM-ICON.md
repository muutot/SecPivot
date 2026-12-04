# Existing custom icons in an entry save

The ordinary full entry input now accepts `customIcon`, the UUID of an existing
icon in the same database. It is saved in the existing `save_entry`,
`update_entry`, `add_entry` or `import_entries` transaction. The ordinary editor
selection UI is integrated, and template fallback inheritance is documented in
[ENTRY-TEMPLATE-CUSTOM-ICONS.md](ENTRY-TEMPLATE-CUSTOM-ICONS.md). No new command or
configuration field is introduced.

The input contract is explicit:

- Both icon fields omitted preserve the current icon.
- `icon: 0..68` selects a built-in icon and removes any custom override.
- `icon: null` resets both the override and raw built-in icon to the default.
- `customIcon: uuid` selects an existing database icon and preserves the entry's
  independent raw built-in fallback unless customIconFallback explicitly supplies
  null (clear) or 0..68 (set). That input-only key requires customIcon.
- A custom UUID and a present `icon` value together refuse the entire request.
  Invalid, oversized, missing and foreign custom UUIDs refuse before mutation.

Rust resolves the UUID through the database's actual icon catalog into a native
`CustomIconId`; it does not manufacture an ID from untrusted input. The resolved
`EntryIconUpdate` is consumed by `write_fields`. All writer calls propagate the
native custom-icon error. Full editor callbacks now return a result, so an error
discards the entire candidate before history comparison or publication.

Legacy single and bulk creation now prepare a database candidate and use the
existing publication rollback. Every target group and icon is resolved before
bulk insertion. A later invalid input cannot leave an earlier imported row, and
failed snapshot publication restores database, revision, dirty state, cache and
pending reload. The full edit still creates at most one history backup for a
combined icon/content/movement submission and discards equal submissions.

The browser preview uses `entry-input-icon.ts` to validate the selected UUID
against own catalog entries, reject duplicate case aliases and apply the same
keep/custom/built-in/default distinction. The four complete service methods
exclude all three icon input fields from generic object merges. Custom selection preserves
the old built-in fallback; a built-in/default selection removes the custom
override. Preview changes stay on the existing cloned draft until publication.
This simulation does not prove native KDBX persistence or history behavior.

Five native groups are prepared in `entry_input_custom_icon_tests.rs`, included
by the existing complete native editor fixture. They cover both full editing
routes, one history/revision with content and movement, raw fallback, equal
custom selection, omission/replacement/built-in/reset, invalid inputs across
five routes including a later invalid batch row, creation/import/reopen and
publication rollback. Only disposable synthetic vaults and synthetic icon data
are used. Existing Rust struct literals receive 134 `custom_icon: None` additions;
inverse source comparison preserves every original field and assertion.

Six frontend groups are prepared in `entry-input-custom-icon.test.mjs`. The
complete actual service methods and `applyEdit`/`deepClone`/`pushEntry` functions
are AST extracted without truncating their bodies. Actual icon/tree/tag/search
helpers execute through the existing alias loader; only runtime/IPC/publication
boundaries and synthetic source initialization are seams. Cases cover catalog
refusal, combined save/move/flags, omission/default/built-in, all creation routes,
whole-draft refusal and exact existing native command forwarding.

Root performed source/Git review, inverse comparison and static TypeScript AST
parsing only. It did not execute tests, formatters, Svelte/compiler, build, Cargo,
native commands or actual UI. The sole verifier will accept the next assembled
Main batch, including later editor selection, picker/menu layout and repaired
View preferences, with one combined build. The current frozen preference gate
does not cover these new bytes. No broad TODO is checked from preparation.
