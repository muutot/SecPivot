# Group duplication (units 245–247, development, unverified)

The intended menu operation duplicates a complete ordinary group subtree,
inserts its new root immediately after the original sibling, and selects/reveals
the new root after a current masked publication. Empty groups can be copied.
The existing three duplication preferences apply to every current entry in tree
order: extend its title with the persisted locale's suffix, optionally replace
username/password with full original-UUID references, and optionally retain its
history. The defaults remain true/false/true. Group names are copied unchanged.
The preferences are shared with entry duplication; confirmation updates them,
Cancel does not. Failed strict configuration persistence prevents native mutation.

The implementation follows the locally inspected pinned official source:
MainForm.OnGroupDuplicate, PwGroup.CloneDeep/CreateNewItemUuids/SetCreatedNow/
Duplicate, PwEntry.SetUuid and DuplicationForm.ApplyTo. PwGroup.Duplicate updates
current group/entry creation and access times, preserving location and other
times. This differs from the existing entry-only Duplicate+AddEntry operation,
which also updates current location time. Raw previous-parent and last-visible
entry UUIDs remain original values. Stored REF/Auto-Type/OverrideURL strings are
not remapped; optional new username/password references point to each original
entry. This is static source comparison, not execution or full client parity.

Database::duplicate_group rejects active binary/icon history leases and a root
source before any mutation. It iteratively validates current child/parent links,
unique group/entry ownership, cycles and retained current/nested-history icons
and attachment payloads. Fresh group/current IDs avoid all current object/icon
and deletion IDs, plus IDs generated in this operation. Retained history UUIDs
follow their fresh current entry. Native historical parents become the valid
fresh current owner group; KDBX history has no separately serialized parent.
Current creation/access times share one operation timestamp; modified/location/
expiry/usage, complete fields/protection, custom data, built-in/custom icon pairs,
search/Auto-Type settings, expansion, order and all historical times are copied.
History removal uses an empty history only in copies. No binary/icon pool copy,
garbage collection or source-settings/deletion adoption occurs. Complete resource
owners are rebuilt so source deletion cannot release copy-held resources.

VaultSession::duplicate_group checks revision/lifetime/writability and pending
leases on the actual source before cloning. A bounded raw-child-ID traversal
requires source reachability and refuses a malformed root/tree, bin sources,
bin descendants and selected ancestors containing the configured bin. Exact
subtree counts are added to current totals with checked arithmetic; either final
group or entry total above100,000 refuses. A small copy near the limit is not
rejected merely because twice the entire database would exceed it. All objects
and preference transforms occur on one private candidate. The shared
publish_entry_candidate restores database, dirty/revision/modified/cache/pending
reload on snapshot failure; successful publication changes revision once.
No automatic disk save or secret result payload is added.

The native duplicate_group command accepts only sessionId/uuid/expectedRevision/
token. capture_icon_origin binds actual active source, session lifetime,
revision and writability before worker admission. The group/icon worker permit
and persistence permit stay owned through the blocking job, including caller
abandonment. Final source admission precedes reading the real ConfigStore and
applying saved locale/options. The result is {uuid,entryCount,state}, where state
is the ordinary masked snapshot; original-to-copy pair lists and entry values do
not cross IPC. The existing origin owner handles source cancellation.

vault.duplicateGroup obtains the nonsecret quick-edit offer, validates lifetime,
flushes settings strictly and rechecks active owner/epoch/page admission at each
yield. It admits only a distinct valid UUIDv4 result, bounded integer count and
exact next revision before committing at the captured epoch. The browser path
is unavailable and supplies no persistence evidence. The page owns a raw draft
with view/epoch/revision/root/name/count; snapshot, close/reload, session,
read-only or disposal invalidation clears it. Confirm/Cancel callbacks bind the
exact dialog instance, so a stale callback cannot affect a replacement draft.
Busy requests keep their own operation identity. Completion compares the raw
store publication to service state, then uses the page's Svelte root proxy for
post-tick guards. A newer selection or publication keeps its own selection and
reveal; the new copy is selected only for the still-owned source completion.

GroupReorderContext also contains duplicateEligible, computed once from the
current tree. Reverse preorder uses actual children to aggregate bin ancestry,
even when parentUuid is malformed. Root/bin/bin descendants/bin ancestors and
invalid immediate parent links are excluded. The shared compact menu/dialog
is documented in GROUP-DUPLICATION-LAYOUT.md. The page exposes the callback only
for native runtime. Existing settings primitives and tokens are reused.

The primary thread performs implementation, static source/diff review and Git
integration only. Product checks/tests/builds/Cargo/formatting/rendering stay with
the single verifier. No broad TODO is checked and this work is excluded from
the frozen231–239 and240–244 sources. Requested later evidence includes:

- Direct dependency metadata/time/UUID/history/link/resource/lease refusal,
  complete nested owners, source deletion and original-reference controls.
- Native all eight preference combinations and locale suffixes, empty/nested
  copies, exact counts/limits, failure rollback and retry, stale/read-only/bin
  policy, KDBX save/reopen and retained source/copy independence.
- Complete command source/config/worker admission and permit release controls;
  production service/page ownership, failed flush, stale result, raw/proxy
  completion, replacement dialog and newer selection/reveal checks.
- Actual components across locales/themes/320px/short windows and keyboard/
  focus/long names, plus official library/method comparisons with explicit
  differences for bin policy and native historical ownership representation.

Object-count and single-worker gates do not prove a whole-process memory/time
bound for arbitrary current/history content. Whole-client/native WebView/OS/
platform/provider behavior and such resource proofs remain open.
