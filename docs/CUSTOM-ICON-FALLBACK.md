# Custom icon fallback183 (development, unverified)

KeePass stores IconID independently of CustomIconUUID. MainForm.OnEntryMassSetIcon
changes only the custom UUID when selecting a custom icon, and clears it when
selecting a built-in icon. PwDatabase.FixCustomIconRefs clears missing custom
UUIDs through groups/current entries/recursive history without rewriting IconID.
These pinned official methods are the intended comparison, not executed proof.

The native dependency now retains optional builtin_icon beneath an effective
custom override on Entry and Group. icon() remains the effective icon API;
icon_builtin() returns the raw built-in number, including absent versus zero.
set_icon_custom and set_icon_custom_new retain the prior raw built-in number;
set_icon_builtin/set_icon_none replace/clear the complete pair. Invalid custom
IDs reject before altering either icon or its reverse owners. Raw
set_icon_custom_with_builtin explicitly restores a complete icon pair.
Tracked entry creation/replacement retains the prior pair in its full backup.

XML current/history entry and group conversion now carries both native values.
Copy/duplicate/import/export-subset clones retain the optional field; explicit
vendor merge winner branches copy it too. Full-editor/batch effective-change
and history-diff comparisons include the dormant number. Native history restore
and recycle-bin merge restoration copy the complete source pair; a missing
legacy custom icon reveals the source's raw fallback. Internal entry exchange
emits both XML values and installs the built-in number before a fresh custom
image. Frontend snapshots continue exposing the effective icon contract.

Raw custom-icon removal visits actual stored groups and an iterative stack of
current/nested historical entries instead of trusting the flat reverse index.
Only references to the removed UUID switch to their own raw built-in fallback;
all non-icon fields, timestamps, history order/bodies and attachment IDs stay
untouched by this method. An absent raw number stays absent. This raw dependency
operation does not add application history backups, publication or tombstones.
First-party184 explicit icon deletion now adds source/candidate guards and
deleted-object bookkeeping;185 connects reference-count confirmation UI.
See docs/CUSTOM-ICON-MANAGEMENT.md; combined proof remains pending.

The vendor scope grows from10 to12 reviewed files: db/types/icon.rs and
format/xml_db/group.rs join the previous explicitly patched set. The published
60-file archive/license and48 untouched source hashes remain required. Static
hash/diff preparation is separate from executed provenance reconstruction,
formatting and product verification, which belong to the sole batch verifier.

Direct dependency/current-history/group tests, disposable KDBX/PlainXml/exchange
round trips, official-library comparison, merge/restore/no-op/rollback and the
final combined gate remain pending. General nested-history handle/index and
pending tracked-snapshot icon ownership are still independent boundaries.
Image import/export, group-editor access and full management remain open. No broad TODO
is checked from this development change.
