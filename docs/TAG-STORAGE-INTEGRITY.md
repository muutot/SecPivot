# Tag storage integrity157–159 (development, unverified)

Development163–165 adds explicit native tag-only maintenance for157-refused
group/current/nested-history lists, with consent and save guidance. See
TAG-STORAGE-REPAIR.md. It preserves nontag snapshot bodies without creating an
invalid-tag history backup. Automatic remediation/full official normalization
remain open; the original157–159 preparation boundaries below retain their scope.

The existing shared KDBX/PlainXml serializer now checks tag representability
before cloning attachments or constructing its XML/protected-field copies.
Every modeled group, current entry and nested history entry is inspected without
changing its stored tags. A single tag containing the vendor reader's semicolon,
comma or Tab delimiter, or surrounding Rust-trim whitespace, refuses output.
A singleton empty tag also refuses because its empty XML element reloads as no
tags. Empty lists, multiple empty elements within a nonempty serialized list,
duplicates, ordering, interior spaces and nondelimiter Unicode remain unchanged.

Refusal returns one fixed content-free error. No tag text, source path, entry
identity, password or master key is logged or returned by this guard. It adds
no normalization, migration or persistent setting. It covers the shared serializer
used by native save/save-as, key changes, close-save, remote writes and encrypted
or XML export; scoped exports inspect only their already constructed output copy.
Atomic destination publication and session rollback remain first-party owners.
The guard is deliberately conservative over every modeled object, including
objects that an invalid disconnected database tree might omit from its XML.

The pinned official StrUtil.NormalizeTag replaces comma/semicolon with dot and
trims before TagsToString joins normalized tags with semicolon. Its reader splits
comma/semicolon, while the vendor additionally splits Tab. This development
does not silently apply official normalization to extant tags or histories.
Nonrepresentable historical/imported tags require correction before saving;
automatic repair and full foreign tag normalization remain open. Preserving a
loaded literal tag DTO alone did not prevent the old save/reopen loss.

Native entry creation/full edit/batch edit and group metadata edit now share
editable-tag parsing on comma, semicolon, Tab and fullwidth comma. Each piece
is trimmed and empty pieces are omitted; order and exact duplicates remain.
Semicolon/comma match the official text-input separators, and Tab/fullwidth
comma are local input conveniences. Interior ordinary spaces stay within one
tag. Absent input still retains stored tags; an explicit empty string clears.
This prevents new editor text from constructing delimiter-bearing tags; it
does not rewrite imported arrays, existing values or historical versions.

Browser entry/create/import/full-edit/batch and group-edit paths use the same
four delimiters through `editable-tags.ts` and retain the existing comma-space
display format. Explicit edits discard stale native tagNames hints. Full entry
edit now excludes tags from Object.assign so both omission and explicit
undefined retain the old display value/hint, matching native optional input;
an actual empty string clears both. Editor/group bilingual hints explain the
expanded delimiters with existing controls. No CSS, surface or metrics change.
JavaScript and Rust Unicode trim may differ; full cross-language whitespace
normalization remains a separate limit.

Only the already patched `format/xml_db/mod.rs` changes inside the published
dependency; untouched upstream files, license and both Cargo locks are preserved.
Patch/provenance metadata records the exact reviewed candidate bytes, pending
the designated verifier's combined gate. Root runs no product or format checks.

The verifier must execute actual native save/reopen of representable tags and
refusal for every delimiter/trim/singleton-empty case in root/child/current/history
locations, including meaningful empty and duplicate controls. It must verify
unchanged database/dirty/revision/history/resources and existing local/remote
target bytes on failure, separate-key encrypted and scoped XML output, the fixed
error's lack of tag contents and protected-source/archive preservation. Compare
literal official normalization/reader cases and retain Tab/ordering differences.
Full client/platform/provider behavior and automatic tag remediation remain open.
The158 edit parser needs real entry/batch/group creation, absent/clear, duplicate/
space/Unicode/mixed-delimiter controls and actual native KDBX save/reopen, with
history and failed-publication rollback. No broad TODO is checked from source.
The159 browser service paths need independent create/import/full/batch/group,
absent/undefined/clear and stale-hint controls. Actual long bilingual labels
must remain contained in desktop/narrow/theme views; no browser preview proves
native persistence, provider behavior or full Unicode trimming equivalence.
