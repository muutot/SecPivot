# Ordinary custom icon display fallback

Development source, 2026-12-05. Combined runtime, formatting and visual
verification are pending with the sole verifier after the started latest v5
batch. The active freeze is unchanged and no broad TODO is checked.

`CustomIconPreview.svelte` displays an admitted nonempty image URL and keeps
the caller's existing builtin glyph ready as its fallback. A missing image
uses that glyph immediately. An actual image error retires only the current
URL from the current bound image element. Both the URL and element identity
must still match, so a late event from an earlier URL or an earlier element
with the same URL cannot reject its replacement. A different URL can recover
after an error; a previously failed URL remains suppressed in that instance,
matching the existing history preview behavior. History components are intact.

The component's module exports
`ownCustomIconUrl(directory, uuid): string | undefined`. It admits only an own,
nonempty string value from the supplied current directory. Missing/inherited,
empty and nonstring values use the original fallback; the directory and stored
UUID remain untouched. EntryDetail, GroupNode, GroupTree and the group-property
draft preview use this helper. EntryTable retains its existing callback contract
and evaluates the callback once per preview. Root owns the corresponding Page
callback import/lookup seam, outside this source commit.

The five displays keep their original fallback expressions and outer classes.
EntryDetail retains its 30px colored outer icon with a 20px image and 3px image
radius. EntryTable retains its 24px outer icon and 16px image with 2px radius.
GroupNode retains its showIcon condition, 16px image with 2px radius, and trash
fallback for the bin. The root row keeps its 13px image and distinct explicit
group-icon/default-grid rule. GroupPropertiesDialog keeps the 16px image and
its existing builtin-index/48 fallback, picker, draft and save semantics.

Every existing parent style block is byte-identical. The original image classes
now belong to native dimension wrappers where they were needed to retain the
parent layout. The reusable preview owns its image's contain/block styling and
receives the original radius through a prop. Parent scoped CSS never attempts
to reach inside the child. No palette, theme token, border, spacing, font,
keyboard handler, selection contract, mutation or credential path changes.

The base is `97f48fd9e6f9ed560fdc555c97a8d54e96fb18bd`. A direct source review
restores each entire original component by undoing only the preview display
block, new import and, for EntryDetail/GroupPropertiesDialog, the directory
lookup seam. The resulting originals are:

| Component             | Bytes | SHA-256                                                          |
| --------------------- | ----: | ---------------------------------------------------------------- |
| EntryDetail           | 68380 | a995f06fb728195efc689495945fcaec35de7a9520705de61181c68414fde9e3 |
| EntryTable            | 60347 | cfc54b6261c68f375d771a73ebcb959af0b52d34f65ed3ceee0525617a3c9ec2 |
| GroupNode             | 35803 | ea652ed1bab0abfd4398a8675fd8ef1ea541dca09d244047cf1f6595a4e35086 |
| GroupTree             | 29901 | 1bd2d4d9c60777a643bc36ae00330a5dbe470ea0e21a07de96b1d429de157d7e |
| GroupPropertiesDialog | 27742 | e75751b8023293e69f967badb3b9aa5f1ba72f4f80043ad90b94906b85aec557 |

EntryDetail's script has a real change: one preview/helper import and the
customIconUrl derived expression now calls ownCustomIconUrl with the existing
vault directory and entry UUID. Its original 32691-byte script has SHA-256
0fc19668bb44e042e80df4d774c1cd1c06e83576c35c565273e51b320e578e9c;
the 32774-byte revised script has SHA-256
1e16209bb1aadc925be1c48d54ac14db10fba5b6e2256974f87686119f784bd6.
Undoing those exact two seams restores the complete original script, including
all prior nested-keyboard and scroll ownership repairs. EntryTable, GroupNode
and GroupTree scripts gain only the new import. GroupPropertiesDialog gains
the import and the custom draft lookup seam. Existing test files remain intact.

Six new groups are prepared in `tests/custom-icon-preview.test.mjs`: own-value
directory admission, valid-image/fallback prop updates, current-error recovery,
old-URL and same-URL old-element errors, missing images/disconnected targets,
and complete preview/AppIcon markup dimensions. Reactive groups retain both
complete production scripts and the actual component props declaration;
only observations and a synthetic element binder are appended. Markup groups
compile the complete preview and actual AppIcon, cover both theme wrappers,
13/16/20px sizes, original image radii and key/folder/trash/grid/x glyphs.
These are prepared groups, not passes or actual theme/geometry evidence.

This agent ran no tests, checks, formatter, compiler, builds or product UI.
The sole verifier accepts the assembled latest source once, including the Page
lookup seam, real valid/missing/broken image scenes in both themes, narrow/short
windows, replacement/late events, root/bin fallbacks, and unchanged keyboard,
selection and picker behavior. Root owns shared theme/structure documentation
currency updates and integrates the complete source with `git cherry-pick -x`.

Root integration also connects the actual Page table lookup to the same own-value helper. Complete source commits are cherry-picked into Main; parent style and keyboard bodies remain unchanged. The final latest-source build is deferred until this and the atomic group import compose.
