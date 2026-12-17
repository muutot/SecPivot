Icon-management183–196 bounded composite acceptance is complete; see
`docs/ICON-MANAGEMENT-VERIFICATION.md` for frozen sources, retained original
failures and reviewed supporting-byte reuse. Coverage is1175 distinct frontend
cases,1451 fully exercised non-provider native cases plus ACL2,56 specialized
KeePass cases,11 complete icon-command groups and24 actual-component/Page
scenes/148 PNGs with four manual inspections. Full pinned official method/library
bodies execute69 enum/11 rename/4 depth65 deletion/2 import/partial import/9
filename vectors (4 filename agreements/5 explicit differences). All29 canonical
stages have composed passing evidence; the only full verify remains RED. No
broad TODO is checked. Real native WebView/OS/IME/input/provider/SAF/system picker,
full .NET/GDI+/client parity and whole-process/arbitrary-depth limits remain open.
Earlier development notes below are historical;197 onward is a separate batch.

# KeePass dependency patch

Development260 adds EntryRef::parent_id in the already patched entry.rs. It
returns the current handle's raw parent identity without resolving a group or
reading entry fields. First-party previous-parent movement uses it to reject
broken ownership before cloning or publication; the existing parent() accessor
and all move/history/resource behavior remain unchanged. Only the reviewed
entry.rs zero-context section/hash changes. Product/dependency/formatting/KDBX
acceptance remains delegated and pending; see docs/ENTRY-PREVIOUS-PARENT.md.

Development245 adds Database::duplicate_group and the nonsecret DuplicatedGroup
identity result in the already patched src/db/types/mod.rs. It validates the
complete retained tree and resources before mutation, inserts the copy directly
after its source, creates distinct group/current UUIDs and remaps all retained
history UUIDs to their copied current owner. Only current creation/access times
change; raw location/modified/expiry/usage/previous-parent/last-visible IDs,
fields, Auto-Type and literal references remain. Attachments/custom icons stay
in their existing pools with rebuilt complete owners; unrelated orphan pool
objects and global metadata are preserved. Optional history removal affects
only the copies. Root/missing/link/cycle/resource/lease refusals precede mutation.
First-party candidates own source/session, resource bounds, saved duplication
preferences, publication and rollback. See docs/GROUP-DUPLICATION.md. The
zero-context mod.rs section and its reviewed hash are updated; formatting,
dependency/native/official/KDBX and composed gates remain delegated and pending.
All other patched sections and the47 untouched upstream files remain unchanged.

Unknown-XML preservation development adds crate-private `PreservedXml` sidecars
to Database, Meta, Group and Entry/history and injects captured element subtrees
after serde emits the current model. A context-aware scanner keys repeated
business objects by their key/UUID where available and uses history owner/path or
sibling position where required. Namespace bindings inherited from modeled
ancestors are materialized on unknown roots when needed. Removed modeled objects
no longer serialize their extension paths; missing structural containers can be
recreated once per omitted wrapper, while scalar values are never invented. Keyed
paths do not encode a separate generation, so recreated keys are an explicit
boundary. Merge copies a winning group/current-entry sidecar and keeps each
history version's sidecar; SecPivot's in-place history/bin reconstruction calls
the public `copy_preserved_xml_from` hook. PlainXml merges its generated binary
pool into an existing recreated `Binaries` wrapper and retains unknown children
inside converted scalar values. Raw data is Zeroizing with redacted Debug
output. Seven already-patched sections and their reviewed hashes change; the
other six patched sections, 47 untouched files and 60-file provenance boundary
stay intact. Parser/dependency/formatting/KDBX, PlainXml and official-library
acceptance remains delegated and pending; see
`docs/UNKNOWN-KDBX-XML-PRESERVATION.md`. Unknown attributes on modeled elements
and wrapper-local descendants of KDBX3 inline `Binary` elements remain outside
this retention boundary.

SecPivot keeps `keepass = 0.13.22` and applies a local Cargo patch from
`keepass-0.13.22/`. The complete published package and its MIT license remain
present. It is the crates.io archive with SHA-256
`a845a36b656474a0e73e71bfb7dec34250244df364815b77abe1067f17e59e8e`, matching
the previously locked registry checksum. The original source is available at
<https://static.crates.io/crates/keepass/keepass-0.13.22.crate>.

Only these upstream files are changed:

- `src/crypt/kdf.rs`: reject unrepresentable Argon2 iteration and KiB memory
  values with checked u32 conversions before derivation. Existing Argon2 errors
  carry the failure instead of silently reducing the cost by integer truncation.
  Direct tests cover Argon2d and Argon2id; normal parameters retain their values.
  `KdfConfig::benchmark()` times the same seeded KDF transform with fixed synthetic
  key/salt and black-boxes its result. This exposes credential-free calibration
  without duplicating cryptography; the additional test executes AES/Argon2d/id
  and verifies invalid cost propagation.

- `src/db/types/entry.rs`: lease attachments until tracked snapshots are appended,
  remove only the addressed current/history reverse reference, and reindex after
  snapshot insertion. The shared reindex now refreshes custom-icon owners too,
  including historical index shifts and retention through the existing API.
  Entry removal honors prepared merge leases and visits each
  binary ID once even when filenames alias identical payloads. Dedicated tests
  cover shared attachments and guard unwind. After a tracked removal, dropping
  the snapshot lease collects only its released, unowned binary IDs. Recursive
  current/history owners and remaining leases protect shared payloads; unrelated
  orphan headers are preserved. `content_eq` excludes timestamps,
  history and current/previous parent bookkeeping; callers check expiration
  separately when it forms part of version identity.
  Development183 also retains optional builtin_icon beneath a custom override,
  exposes icon_builtin/set_icon_custom_with_builtin, preserves the number across
  raw/tracked custom replacement and rejects missing custom IDs before removal.
  The corresponding XML reader/writer retains both values; unified proof is
  pending. See docs/CUSTOM-ICON-FALLBACK.md.
  Development195 leases snapshot custom icons until append/removal/unwind too.
  Icon leases are counted independently and never collect standalone pool data.
  Development196 uses complete Vec<usize> history paths in EntryRef/EntryMut,
  with checked relative historical navigation and owner_id/history_path access.
  Attachment edits retain aliases and nested owners; whole-owner deletion clears
  every path. Tracking/moving through historical handles still targets current.
  Unknown-XML preservation adds the private current/history sidecar and a
  doc-hidden public copy hook so SecPivot in-place rewrites keep the same
  fragment; `content_eq` continues to include that retained content.
- `src/db/types/attachment.rs`: development196 stores complete history owner
  paths, resolves actual owners before iteration/callbacks and reindexes after
  mutation. Explicit removal refuses pending binary leases and visits actual
  nested records, preserving unrelated payloads. See docs/RESOURCE-HISTORY-PATHS.md.
- `src/db/types/group.rs`: after tracked descendant deletion, reuse raw group
  removal for final custom-icon back-reference and Meta UUID cleanup. Every
  removed group/entry still receives its own tombstone, and root refusal remains
  atomic. Two direct regressions cover recursive icon owners, all four Meta
  pointers, surviving shared-icon owners, later icon removal and root refusal.
  This newly patched file is formatted without traversing upstream modules.
  Development183 retains the independent optional built-in icon under a custom
  override and exposes the matching raw-pair APIs with atomic missing-ID refusal.
  Unknown-XML preservation stores the private group sidecar and exposes the
  matching in-place copy hook for SecPivot.
- `src/db/types/icon.rs`: development183 raw removal visits actual current and
  nested historical entries/groups, clearing only the removed custom override
  and revealing each owner's retained raw built-in value. This does not depend
  on the flat reverse index or alter other metadata; complete ownership/deletion
  command and unified verification remain pending.
  Development186 adds Database::create_custom_icon for an independent unreferenced
  pool record, with fresh UUID and absent name/time. It creates no fake entry/group
  and leaves validation/publication to native callers; see
  docs/CUSTOM-ICON-RASTER-POOL.md for pending direct/combined evidence.
  Development195 adds try_remove with atomic refusal for pending snapshot owners;
  the compatible remove wrapper leaves a leased icon unchanged. Both preserve
  stored fallback/metadata on refusal; see docs/CUSTOM-ICON-HISTORY-LEASES.md.
  Development196 entry owners use complete nested paths; current-only filtering
  tests empty paths, and callbacks resolve/check actual records before mutation.
- `src/db/merge.rs`: merge newer same-parent location time and previous-parent
  provenance independently of content. Relocations and newly created groups keep
  the source move's previous parent, including after cycle-safe group staging.
  Content equality ignores both parent locations; true equal-time content
  conflicts still fail. Different-parent moves with missing timestamps retain
  the existing destination and never borrow a time for an unapplied move.
  Group deletion is evaluated after entry and group relocation, from children
  to ancestors. Only an empty group may be removed; surviving entries/groups
  restore their required ancestors. Each object's own deletion timestamp is
  independent, retained ancestors lose obsolete markers, and Deleted events
  describe actual removals. Unknown-XML preservation copies the winning
  group/current-entry sidecar, preserves each retained history version's own
  sidecar, and treats retained-XML-only divergence like other content. Equal
  and missing timestamp policy is otherwise preserved.
- `src/db/types/mod.rs`: track ephemeral leases separately from persisted data,
  clear leases on database clone, rebuild current/history ownership, and collect
  only payloads affected by an explicit entry/history removal. Loading preserves
  otherwise unreferenced header data. Entry-specific and bulk reindex also rebuild
  current/direct-history custom-icon entry references after snapshot insertion,
  history deletion and age/count/size retention, preserving group owners, icon
  data and unreferenced icon pool objects. Historical 166–182 bounded verification
  passes; see `docs/CUSTOM-ICON-HISTORY-INDEX-REPAIR.md` in the repository root.
  Development195 adds pending custom-icon owners. has_pending_history covers
  both resource kinds at existing import/export-copy/duplicate/merge gates;
  constructors and clones start without leases and serde omits them.
  Development196 replaces the direct-history reverse index with iterative
  complete-path reconstruction for attachments/icons and actual group owners.
  Import validates nested resources before mutation; duplicate with history
  retains the complete tree and remaps all version UUIDs. Existing flattening
  History::from_entries remains explicit. See docs/RESOURCE-HISTORY-PATHS.md;
  the new assembled batch remains unverified.
  It also prepares canonical binary IDs for
  merge, applies actual entry winners, copies complete recycle-bin version maps
  and rejects missing payloads before mutation. Exact bytes and protection flags
  determine identity. Prepared leases protect pending merge owners until winner
  maps are installed; existing leases reject preparation. Preparation returns an
  opaque state capturing the prepared pool and original destination orphan IDs.
  Finalization after the caller's history/bin restoration collects only unowned
  prepared IDs, preserving original orphan headers and later-added binaries.
  Active leases or missing final owner payloads fail before collection.
  History::from_entries
  constructs an ordered snapshot list once and strips nested histories, avoiding
  repeated front insertion in the first-party history union.
  169 adds History::retain_indices for index-only in-place history
  membership removal, preserving retained bodies/order/nesting without cloning.
  First-party bounded planning and attachment reindex/publication remain required;
  old-history age maintenance follows170–171. The 166–182 composite covers 47
  specialized KeePass cases, including two direct retention groups with depth65
  and surviving live-owned buffer identity. History factories/XML admission
  flatten nested bodies, so nested first-party age-maintenance KDBX round trips
  and nested icon-path indexing are not claimed.
  The163 extension adds History::try_visit_tags_mut: an iterative tag-only visitor
  preserves snapshot order and existing nested history trees, without exposing
  fields/binaries or reconstructing snapshots through the flattening factory.
  Caller analysis owns resource bounds; an error can leave earlier candidate
  visits changed, so first-party publication/rollback is mandatory. Native repair
  and consent/result UI are connected in164–165. Combined153–165 evidence directly
  exercises depth65 nesting/order/error, candidate/publication rollback and actual
  local repair/save/reopen; see docs/SEARCH-TAG-MENU-VERIFICATION.md. Tag-specific
  nested KDBX/writer wrappers, native WebView and complete memory/heap/time proof
  remain open.
  Database::reorder_groups validates exact sibling permutations without altering
  group metadata or previous-parent provenance. Its direct test covers valid
  order and atomic rejection of incomplete/duplicate/foreign IDs, with full
  database equality before/after a round trip.
  Database::export_plain_xml exposes an explicitly plaintext, credential-free
  in-memory export; caller consent, destination writes and zeroizing ownership
  stay with the native application.
  Database::clone_export_subset copies a validated group subtree or explicit
  entry selection, optionally preserving only required ancestor shells. It
  checks reachability, parent-child ownership, cycles, leases and retained
  resources before owned content copies; current/history fields and required
  attachments/icons retain their source data. Entries flatten into a synthetic
  root without ancestors and retain source traversal order. Out-of-scope
  bookkeeping UUIDs and deletion intent are omitted; other metadata remains.
  Database::export_subset_plain_xml consumes the copy and clears its owned
  unprotected entry/history fields and attachment buffers after serialization
  or unwind. First-party code owns selection/consent/settings/source guards;
  these APIs do not imply full metadata or process-memory erasure.
  Database::clone_export_database rejects active history leases and retains a
  complete modeled export copy. Database::export_owned_kdbx consumes that copy
  through the standard encrypted writer and the shared owned-copy cleanup,
  including serializer failure/unwind. First-party code owns output credentials,
  version policy, source/destination/settings checks and atomic publication.
  Bounded88–90 verification is recorded in
  docs/ENCRYPTED-KDBX-EXPORT-VERIFICATION.md; foreign metadata, native platform and
  full process-memory erasure remain open. Preserve reviewed patched provenance
  and all other upstream files.
  Database::from_unencrypted_inner_xml parses only caller-validated/normalized
  PlainXml with the prepared dense binary pool. Database::import_group_tree
  copies complete current/history trees, binaries and icons with fresh object
  IDs and remapped ownership/internal UUID field/auto-type/OverrideURL references.
  It rejects missing binary payloads and live history leases before mutation;
  source settings/deletion intent are not adopted. First-party candidates own
  target/lifetime/schema/resource validation, protected source archival and
  publication rollback. Owned reference-rewrite buffers use Zeroizing.
  Database::duplicate_entry copies the complete native current/history entry in
  its original parent, with a fresh UUID for current/history and new current
  creation/access/location times. Other metadata, usage/expiry/previous parent,
  fields/protection, binary payloads and Auto-Type remain; existing references
  still point to original IDs. Optional history removal preserves current owners.
  Missing retained resources/parent/entry and live leases fail before mutation;
  new icon/binary owners protect the copy after tracked source removal. Two direct
  tests cover resource lifetimes, missing-resource atomic refusal and unchanged
  self references. First-party code owns preference transforms, batch validation,
  candidate publication/rollback, persistence and credential resolution.
- `src/format/xml_db/mod.rs`: reconstruct attachment ownership on load and map
  every current/history `Binary Ref` to the exact dense inner-header position on
  save. Missing references fail before destination publication.
  The157 overlay refuses nonrepresentable tags before constructing
  owned serialization copies: delimiter-bearing, surrounding-whitespace and
  singleton-empty tags would change on reload. It scans all modeled groups and
  current/nested history entries without mutating them, with one content-free
  error. Existing atomic publication stays first-party; explicit remediation uses
  the163 tag-only visitor and164–165 first-party wiring. Minimal explicit
  remediation and actual local save/reopen/refusal evidence
  are recorded in153–165; foreign normalization and writer/platform limits remain. See
  `docs/TAG-STORAGE-INTEGRITY.md` in the repository root for exact boundaries.
  Serialize raw CR
  as XML character references so text values/keys retain their line endings.
  The model emits text rather than CDATA; literal entity strings and protected
  base64 remain intact, and the reader still applies standard raw-CR normalization.
  Pure-whitespace entry text is handled separately by the entry reader below.
  Validate actual serialized XML against XML 1.0 Char ranges before publication;
  forbidden ordinary text/keys/group/meta/history returns a content-free error.
  Protected values are already Base64 and may retain arbitrary source scalars.
  No silent filtering, reader change or all-Unicode-noncharacter rejection.
  Complete PlainXml export reuses this model and dense map with PlainCipher,
  then converts only controlled protected-string/date events and embeds the
  original binary pool in Meta. Generator identifies SecPivot; protected empty
  values stay marked. Dates are ISO UTC within the official1–9999 range;
  unknown-XML preservation injects retained raw subtrees after the modeled
  children, consolidates reconstructed structural wrappers, and makes PlainXml
  keep retained children while converting Generator/protected/timestamp text.
  every modeled meta/group/entry/history/custom-data/icon/deletion date is covered.
  Output validates plaintext XML scalars and preserves CR references. No input
  mutation, file I/O or key is involved. Four direct tests cover empty/literal
  fields, illegal historical secrets, missing current/history binaries and dates.
  Independent official-library import/resave/native reopen proves selected
  synthetic object fidelity; binary protection, standard-field client resets,
  unprotected newline normalization and foreign metadata semantics remain limits.
  parse_plain_inner_xml scopes the PlainXml CustomData text conversion to this
  prepared import; ordinary KDBX typed decoding is unchanged. Native tests cover
  complete tree copying, sparse/inline/current/history binaries, fresh references,
  protected empty values, icons and failed publication. Independent official
  library read/resave and native reopen use a separate synthetic import fixture.
- `src/format/xml_db/entry.rs`: deserialize entry values through dedicated
  `$text` and a direct String converter, preserving ASCII/Unicode whitespace.
  This works with the scoped QuickXML patch described in `QUICK_XML_PATCH.md`;
  direct conversion alone cannot bypass upstream blank-event skipping. Empty
  values, missing-Value rejection, protected flags/Base64 and generic optional
  metadata rules retain their contracts. Current/history and external-file
  native regressions accompany two direct tests.
  Development183 current/history conversion also preserves raw IconID beneath
  a custom UUID. Both values serialize together without default materialization.
  Development196 resolves parsed history slots relative to their real owner
  path, preserving nested trees even when historical UUIDs differ. Loading uses
  the shared complete-path ownership rebuild instead of a second flat index.
- `src/format/xml_db/group.rs`: development183 preserves and serializes raw
  IconID beneath an effective custom UUID, including absent versus zero.

- `src/format/xml_db/timestamp.rs`: require exactly eight decoded Base64 bytes,
  validate the signed-second duration and checked addition to the year-one epoch.
  Short/long values and out-of-range dates return fixed errors instead of panic
  or silently truncating trailing bytes. Existing ISO parsing, signed seconds,
  serialization and optional/missing-date rules are preserved. Four specialized
  tests cover small invalid inputs, valid chrono bounds/negative seconds/ISO,
  the complete inner XML reader and a normal AES KDBX save/reopen control.

- `src/db/types/meta.rs` and `src/format/xml_db/meta.rs`: retain optional
  MasterKeyChangeForceOnce in the model and both XML conversions. The existing
  boolean converter preserves explicit True/False; absent remains absent.
  A literal-XML regression exercises all three states through both conversions;
  native temporary KDBX and offline remote tests cover ordinary save, Save As,
  KDF/storage updates and read-only refusal. Expiry enforcement and consumption
  of this flag remain first-party work, not a claim of this preservation patch.
  XML Meta/CustomData also expose an internal PlainXml-only text conversion;
  Base64-looking custom values remain text at this import boundary. Existing
  KDBX read/type interpretation and source archive preserve their separate limits.

The other 47 upstream files are byte-for-byte unchanged. The provenance JSON
records each original hash and the thirteen reviewed patched hashes. Run
`npm run verify:keepass-patch` after any patch edit; it verifies source hashes,
Cargo wiring and formatting of the patched Rust files. Update the thirteen patched
hashes only after reviewing the changes against the original archive. The
ordinary `npm run verify` includes this gate.

`keepass-local.patch` is a zero-context diff against the original package.
Applying it with `git -c core.autocrlf=false apply --unidiff-zero` inside a fresh
original package reconstructs all 60 locally verified files. The explicit Git
option preserves the upstream LF bytes on Windows; automatic CRLF conversion
does not satisfy the hash check. The provenance check remains the source of
truth for byte identity.

Native application regressions cover replacement/removal, history deletion and
retention, lease lifetime, sparse IDs, rejected writes and KDBX save/reopen.
The forty-five dependency-specific tests can be run separately:

```powershell
npm run test:keepass-patch
```

The helper tests a disposable source copy with the QuickXML path override so
Cargo can adjust its standalone lock without rewriting the published package.
The ordinary full verification runs this check and the QuickXML library tests.

An upgrade alone is not a verified fix: the inspected 0.13.25 and 0.17.0 packages
retain the relevant old attachment-removal and tracking logic. Remove this local
patch only after an upstream version passes the same integrity regressions.
History restoration of the whole attachment set is a separate application
contract and must not be inferred from this ownership fix.

## Frozen 245–256 formatting repair (unverified)

The sole full gate for `ec0643cf10038bb9c6b9e222463725e5f451c7bd` stopped at
`verify:keepass-patch` because `src/db/types/mod.rs` needed formatting. Preserve
`group-batch-245-256-gate-20261203-v1/verify.log` with SHA-256
`7d2f3789da38ab9ba4e91959f01300a9d060cda858f322de4d51b6590bfa1e21`.
Only this patched module is formatted with `--edition 2021 --config
skip_children=true`: one extra blank line is removed and one chained assignment
is wrapped. Its non-whitespace bytes are identical. The reviewed file hash
changes from `594fc0c1eac4ead8d74e0510fbe791a7bbbc88d3328f5b4a9845e1951f3d44fd`
to `3525de636cfc9d781e748f9211877d1564093268b62089c6e1a3bf019f637bae`.
Only its zero-context patch section and provenance record change; all other
59 package files and twelve patch sections retain the frozen bytes. Later
entry-accessor changes are outside this repair. Product continuation remains
the sole verifier's responsibility; this repair is not a passing full gate.

Development265 extends only the already patched group.rs with raw parent_id and bounded exact-permutation reorder_entries. It validates complete entry membership and raw ownership before replacing the ordered identity set, without touching entry contents/history/provenance/timestamps/resources. Native first-party planning and candidate publication remain required. Only the reviewed group.rs patch section/hash changes; static reverse reconstruction matches its upstream SHA. Dependency/formatting/native/KDBX/official acceptance is delegated and pending; see docs/ENTRY-REARRANGE.md.

## Complete entry-exchange provenance repair

Main source `7785df66c75063a9b7d663eddfa0b1b04d16d934`, cherry-picked from
`97e84f42c5a9b29c0d82aeec9ad999f2905980bc`, added
`Database::import_entry_selection` to the already patched `src/db/types/mod.rs`.
The complete 53-line insertion was the only change from the preceding reviewed
file, but its patch section and provenance record retained the preceding bytes.
The original exchange gate therefore stopped at this file's hash assertion.

The helper admits a flat, nonempty source selection with a single root, complete
membership and matching raw parents. It reuses `import_group_tree` for fresh
identities, history, shared binaries, custom icons and reference remapping.
Current and historical bodies are rebound to the destination; previous-parent
bookkeeping is cleared, and `SecPivot.OriginalGroup` that identifies the temporary
wrapper is rebound while retaining its protection flag. The wrapper is removed,
selection order is appended to the target, and resource ownership is rebuilt.
First-party bounded preparation, source admission, candidate publication and
rollback remain mandatory. No destination settings or deletion intent is adopted.
See `docs/ENTRY-EXCHANGE-PLAINXML-PASTE.md` for the development contract.

The sole verifier formatted only this module in a separate candidate with
`--edition 2021 --config skip_children=true`. The formatted insertion is 70 lines;
all preceding module and test bytes remain exact. Formatting changes only
whitespace and one optional trailing call-argument comma. The reviewed patched
SHA-256 is now:

`3046912a9bde78619388f46d956ae1bf2125fbe088c75fc9a2fd36517aa9c96a`

Only this file's zero-context patch section and patched hash change. Reversing
the prior patch after removing the helper reconstructs all 60 original upstream
hashes. Applying the updated full patch reconstructs all 60 reviewed package
hashes; the other 59 package files and twelve complete patch sections remain
unchanged, including the MIT license and published Cargo locks. The repair
changes no fixture or oracle. These are static provenance findings; product
verification remains with the sole verifier. Original failure and formatter
artifacts are recorded in `docs/ENTRY-EXCHANGE-KEEPASS-PROVENANCE-REPAIR.md`.
