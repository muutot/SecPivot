# Complete stored resource history paths196 (bounded composite verified)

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

The former reverse indexes encoded a current entry or one direct history index.
Nested histories could therefore lose resource owners or resolve a different
body. Calling historical on an existing historical handle also started again
from the current entry. A nested XML version with a different UUID could address
the wrong current owner while parsing.

EntryRef and EntryMut now retain the current owner ID and a complete Vec<usize>
path. Empty means current; [2, 0] means the first child of the third historical
version. historical appends to the handle's existing path and checks each slot.
owner_id and history_path expose this identity without reading entry fields.
Mutable historical navigation is public. track_changes and move_to preserve
their documented current-owner semantics even through a historical handle.

Attachment and custom-icon reverse owners use the same complete paths. Iterative
entry-specific and bulk rebuilding visit all stored versions without flattening
their bodies or order. Bulk rebuilding also reconstructs actual group icon owners.
Readonly iterators and mutable callbacks resolve the path and verify its actual
resource before yielding it; missing/mismatched stale paths are skipped. A callback
can alter history, so each subsequent path is checked again and its owner is
reindexed after mutation. This does not promise snapshot iteration if callbacks
arbitrarily restructure other owners' histories.

Attachment name changes and removals rebuild the addressed owner's complete tree.
Replacing one name preserves other names that alias the old payload. Current,
nested and pending owners retain shared bytes.
Before collecting a payload that appears unowned, reindex also recovers actual
nested owners in other entries whose reverse indexes were not refreshed.
Whole-entry removal refreshes its paths, removes the current owner and its history,
then clears all of its resource
references. Standalone custom icons and unrelated orphan attachments stay in the
pool. Explicit attachment removal refuses pending history/merge leases and visits
actual nested records; custom-icon refusal/fallback behavior remains195/183.

XML parsing navigates relative to the appended historical slot rather than using
that snapshot's UUID as the current owner. Its final shared rebuild reconstructs
all paths once. Import preflight includes nested binary/icon resources; successful
import refreshes all owners. Duplicate with history preserves the full nested tree
and remaps every version ID before reindexing. The deliberate flattening in newly
tracked snapshots and History::from_entries remains unchanged.

The vendor debug serialization of reverse indexes now contains index arrays.
KDBX fields, application settings and renderer DTOs have no new schema. The package
still contains60 reviewed files; attachment.rs expands the declared patch scope
to13 and leaves47 upstream files byte-identical. Paths consume memory proportional
to stored path lengths; iterative ownership traversal is not a whole-process
heap/CPU or arbitrary-depth XML reader/writer guarantee.

The designated verifier must exercise real nested bodies rather than construct
them through the flattening factory: branching paths, depth65, differing UUIDs,
current-only/all-owner iteration, targeted mutations, aliases, retention/index
shifts, tracked drop/removal/unwind, explicit deletion refusal, duplicate/import,
and synthetic KDBX/XML save/reopen. Initial failures and affected continuation
remain separate. No complete custom-icon or real-platform TODO is checked.
