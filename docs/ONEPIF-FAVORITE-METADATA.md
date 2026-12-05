# 1PIF favorite metadata

Development source, 2026-12-05; assembled verification is pending.

Standard 1PIF items now map the numeric openContents.faveIndex into the existing
optional import favorite flag. Zero clears it and any nonzero JSON number selects
it. Missing/null openContents or faveIndex leave the metadata absent. Explicit
nonobject openContents and nonnumeric nonnull faveIndex refuse the complete
source with its existing content-free line error. OpVault overview records keep
their separate schema; an unknown openContents value remains source data and
does not infer a favorite flag.

The pinned primary Bitwarden importer is the same revision referenced by the
original SecPivot parser fixtures:

https://raw.githubusercontent.com/bitwarden/clients/1a8bdbfe625bff90a9c0cabef2002e37f6038fa1/libs/importer/src/importers/onepassword/onepassword-1pif-importer.ts

The complete source is 18158 bytes, SHA-256
f2c21c901b7e182ca7f675a5b5cb396259e00b70027e86020e300d8a36395705.
Its standard-item mapper uses the numeric flag's zero/nonzero truth value.
SecPivot explicitly rejects nonnumeric forms rather than expanding that rule
to JavaScript's arbitrary truthy values. A rank is not inferred or persisted.
The locally retained read-only source and receipt live in
B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/onepif-favorite-official-source.
No third-party fixture or source implementation is copied into production.

The complete protected Source Item remains byte-exact, including the source
flag and unknown attributes. Source custom labels retain their existing
collision-safe 1Password prefix; a label named SecPivot.Favorite cannot control
the managed favorite. Both the legacy ImportRow wire and native OnePifImport
already carry optional favorite. The existing native publisher owns fresh IDs,
one candidate publication, masked snapshots, rollback and no automatic save.
No command/schema/settings/UI/CSS change is required.

Root prepares three complete parser groups and two native plan/wire/KDBX groups
without executing tests, compiler, formatter, build or product UI. All original
23688 parser-test bytes and 9810 native-test bytes remain exact prefixes. Removing
only the new private helper, flag calculation and initializer change restores
the complete original 12207-byte parser, SHA-256
9092095bd4f9a7ef7ae44e7f2080a7036ab2fc248a335399720d76040a311c49.
The sole verifier accepts the later assembled composition once; real failures
go to an independent repair agent. Complete commits integrate by cherry-pick -x.
Real exports/client compatibility, folders, attachments and password-only history
remain separate boundaries; the broad import TODO stays partial.
