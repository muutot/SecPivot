# Tag storage integrity157 (development, unverified)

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
