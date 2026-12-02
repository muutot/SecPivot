# Tag storage integrity157–159 (bounded verification)

163–165 adds explicit native tag-only maintenance for157-refused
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

The bounded combined gate reconstructs all60 vendor hashes and10 documented
patches, including the two owned test modules. It executes45 direct dependency
groups, actual local representable save/reopen and explicit tag repair, fixed
refusal in every modeled/nested location, private candidate/source/disk rollback
and protected imported source preservation. Native editor create/import/full/
batch/group paths and browser absent/undefined/clear/stale-hint paths are exercised.
See SEARCH-TAG-MENU-VERIFICATION.md for exact receipts and initial failures.

The guard is shared by other writers, but tag-specific remote target, separate-key
encrypted and scoped XML wrapper cases were not separately exercised in this
batch. Native WebView/provider/foreign-client behavior, automatic remediation,
full Unicode trimming equivalence and process-memory erasure remain open.
