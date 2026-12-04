# Template custom icons and independent fallback

A new-entry template now copies its existing database custom-icon UUID together
with the raw built-in fallback. It uses the ordinary editor draft and the final
single save; no separate icon mutation, command or configuration is introduced.
Built-in templates send only the built-in icon, and blank templates reset the
icon. Selecting a built-in/default after a custom template removes the custom
selection and its explicit fallback from the final input.

## Input and native transaction

EntryInput.customIconFallback is optional and valid only with customIcon.
Omission preserves the current raw fallback, null clears it, and integers 0..68
set it independently of the custom override. A present icon remains mutually
exclusive with customIcon. Native serde preserves omission/null and rejects
non-u32 shapes; the catalog resolver rejects an invalid pairing or index before
any candidate creation/edit. write_fields applies the optional raw fallback
before the catalog-owned custom ID in the existing transaction. Combined
content/icon/movement edits retain one history publication and equal edits
remain a no-op. All create/add/import routes retain whole-candidate rollback.

The browser helper mirrors pairing, catalog and bounds admission on its cloned
draft. Generic save/update field merges exclude customIconFallback, so the
input-only key cannot leak into VaultEntry snapshots. The existing explicit
create/import mappings continue to publish only domain icon values.

## Template source ownership

resolveTemplateIcon performs complete catalog/fallback admission before any
hidden template value is read. applyTemplate captures the exact root identity,
scalar revision, session/epoch/path, selected template identity, target group
and operation. Save, nested picker/sequence, reload, close, read-only, disposal
and source guards bracket the full hidden-read operation. Initial refusal does
not publish a template selection; read failure or late refusal preserves the
previous draft. Only the current operation can restore its selection and clear
loading, so an old completion cannot replace a later blank/template operation.
Session epoch/root-UUID retirement also prevents same-ID source replacement.
The target group remains the caller's choice; attachment payloads are not copied.

## Theme and documentation gate

The complete editor markup and style blocks are unchanged. Existing Select,
shared icon picker, compact representative inline grid, modal and semantic tokens retain
their existing layout. This unit owns the icon DTO/helper/editor/native writer,
complete synthetic fixtures and matching shared references. It changes no
secret logging, OS input, real provider, clipboard or configuration surface.

## Prepared evidence

Five native groups use complete real session/editor/add/import routes and
disposable synthetic KDBX/catalogs: both icon values through creation/reopen,
edit/history/no-op/reset/reopen, invalid pairing/bounds across all five routes
including the later batch row, complete publication rollback, and serde
omission/null/integer/invalid-shape admission. The fixture is included by the
existing full editor history module. Existing 134 EntryInput constructors add
custom_icon_fallback: None without altering their original fields/assertions.

Four added complete-script editor groups cover custom template/fallback and
one save, refusal before hidden reads, late replies across eleven source or
blocker changes including in-place revision, later blank priority, and initial
unknown/stale admission. Two added browser groups cover strict pairing and
all five complete save/update/create/add/import routes with atomic refusal and
no DTO leakage. The original seven editor and six browser group bodies remain.

Root performs complete source/Git and static TypeScript AST review only. It
runs no product tests, compiler, formatter, build, native commands or actual UI.
The sole verifier accepts these later bytes in the next assembled Main batch
with other completed features and one build; the current icon/RPC freeze
excludes this unit. Its new fixtures are prepared, not passing evidence, and
no broad TODO is checked.
