# Custom icon file jobs187–189 (bounded composite verified)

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

The native import_custom_icons/export_custom_icons commands connect the raster
pool to local files and mobile document URIs. IPC carries selected paths, optional
SAF display names, UUIDs, a revision and the catalog lifetime token. Export replies
contain only exported/failed counts; image bytes remain native. Import replies
contain fresh UUIDs in selection order and the authoritative masked full-icon
state, including the ordinary bounded preview URLs. Raw file/decoder buffers and
export PNG bytes are not returned through the file commands.
Service methods copy the complete request before waiting, validate bounded inputs
and results, strictly flush settings and recheck session/epoch/page admission.
The188 manager connects the visible import/export buttons and guarded pickers.

All catalog, rename, delete, import and export commands share one icon worker
permit. The invoking future owns an OpenGuard; the worker keeps only its origin
view, plus the icon and persistence permits until actual work ends. Active-end
observation rejects A-to-B-to-A, close and abandoned callers before later reads,
publication or writes. Lifetime/revision and writable admission are checked again
under the addressed session locks. Export requires source identity but permits a
read-only database. An already started filesystem/provider write cannot be undone
by dropping the invoking future.

Import accepts up to64 selected files, each at most8MiB, with32MiB cumulative raw
input. Desktop paths must be absolute regular-file selections; mobile URIs use the
existing bounded fs/SAF reader. Desktop names come from the actual path's filename,
while mobile names come only from the picker's display name; neither a full path
nor URI is stored as the icon name. Names and paths are bounded and reject NUL.
Reading and the seven-format content-sniffing decoder run outside vault locks.
Source admission repeats around every read and before the single candidate
publication. A bad read/image or excess aggregate refuses the entire import,
without changing entries, groups, dates/history or saving the database.

Export first copies selected bounded image/label data under catalog admission;
up to512 UUIDs are validated and deduplicated. All selected images are decoded
to PNG outside session locks before the first output write, retaining their
original geometry. Each output retains the decoder's32MiB cap, with64MiB aggregate
prepared PNG data. A decode/aggregate refusal writes no file. Once writes start,
individual I/O/source failures are counted while earlier successful exports remain.
This matches the official per-image failure boundary instead of claiming a
transaction over arbitrary external files. A mobile multi-icon archive is the
exception: it is completed in memory and written once, so a failure returns an
error without reporting partially successful icons.

A single selection uses the chosen file/SAF destination. Desktop writes use the
existing atomic writer; SAF writes use its read-before-truncate verified rollback.
Multiple desktop selections use a canonical existing directory. Multiple mobile
selections use the save picker to create one `application/zip` document containing
the PNG icons. KeePass FilterFileName substitutions are retained:
control/quote/star/colon/question-mark
removal, slash/backslash/pipe to dash, angle brackets to parentheses and trimming
trailing spaces/periods. Local policy bounds the stem to160 UTF-8 bytes and prefixes
reserved Windows device names. Empty names use the supplied localized Export label.
Name collisions receive ` (1)`, ` (2)` and so on, with4096 bounded attempts per icon.
Existing files, directories and symlinks consume names.

Desktop directory export writes a synced private random sibling, then publishes
without replacement: Windows MoveFileExW flags0 or a same-directory Unix hard
link. A raced existing name retries the next suffix. Filesystems that cannot
publish a hard link on Unix report a failed export; no replacing rename fallback
is used. Temporary cleanup and directory synchronization remain best-effort.

Mobile multi-icon export stores already-compressed PNGs with ZIP's Stored method,
with no directory prefix. Archive entry names reuse the same sanitized fallback
and collision suffixes; collision checks fold Unicode case to avoid case-only
collisions on common case-insensitive filesystems. The prepared PNGs and
archive overhead stay within the existing 64 MiB content cap plus 1 MiB of ZIP
structure. After every image has decoded, the archive is written through the same
single-target open-document guard and verified SAF rollback as a single PNG.

Real filesystem race, ACL, symlink, provider, cancellation and platform behavior
still require evidence.

Every actual write reacquires the active/registry locks and the export session,
keeping all open database/mirror paths stable through destination checks and I/O.
The shared reserved-path collector now retains local document URIs as well as
filesystem paths. Filesystem protection resolves file URLs and existing/missing
locations through the existing canonical/case/8.3 guards. SAF protection compares
authority/port and percent-decoded document IDs, including tree-grant URLs, before
the writer runs. Arbitrary provider-specific aliases and native SAF behavior
remain unproved. The mobile ZIP route avoids the unavailable folder picker, but
real SAF provider create/write/rollback behavior remains device acceptance.

Official source references are IconPickerForm.cs ImportCustomIcons and
ExportCustomIcons/SaveImageFile, and KeePassLib/Utility/UrlUtil.cs FilterFileName
in the pinned local KeePass2.x-VS2022 source. Raster/GDI+/EMF/WMF boundaries remain
as recorded in CUSTOM-ICON-RASTER-POOL.md. Root performed static source/Git review
only; product checks, synthetic file/source tests, official vectors, disposable
KDBX and mounted/native picker evidence remain with the sole batch verifier.
No broad TODO is checked from this development.

## Manager and picker188

CustomIconsDialog adds Import and Export alongside the existing actions, reusing
Button, ModalShell, settings-note/Feedback and the responsive icon manager
toolbar/footer. Refresh and Import sit in the selection toolbar; Export, Rename
and Delete form the footer selection group with Close at the right (see
docs/CUSTOM-ICONS-MANAGER-LAYOUT.md). No theme token, settings field or glyph is
added. File work shows a generic processing status and disables dismissal and
further actions until it settles. Rename/delete retain writable admission;
selecting/searching and exporting an already opened manager also work with a
read-only snapshot. The entry-picker management launcher still requires an
editable entry context. The189 standalone entry supports readonly and empty
databases;191 adds the group picker entry and explicit management return
described in docs/GROUP-ICON-SELECTION.md.

io::pickCustomIconFiles returns only copied native path/SAF-name selections.
Desktop uses a multi-file image/all-files dialog; Android uses one SAF document
per import action, accepting image and generic-binary MIME types. No FileReader,
browser demo import or image-byte IPC path is added. A single export uses the
save picker and PNG MIME mapping, with KeePass-derived sanitized default names.
Desktop multi-export picks a directory; mobile multi-export creates one ZIP
document and explains that selection outcome in the manager. The filename helper
mirrors the native substitutions,160-byte bound and Windows device-name prefix
policy.

Page customIconFileDraft captures the actual reactive manager and catalog
identities, revision, view/session epoch and exact exported UUIDs before picking.
Exports preserve the manager's name/UUID display order, including selected rows
hidden by the current search, when assigning collision suffixes.
It owns the existing busy token across picker and service awaits and rejects
late selections before sending a command. Import also rechecks writable state;
export uses read admission. Cancel returns without a command. A tab/close/reload
or different revision/catalog cannot reuse the captured selection or clear a
newer activity's busy flag.

Import adopts the authoritative new revision, refreshes the catalog and selects
the first imported UUID once. It clears the manager search so that new selection
is visible and seeds that UUID when returning to the entry picker, without
applying it to entries. Later refreshes retain user selections instead of
reselecting that imported UUID. Export keeps the source state/revision untouched
and reports complete or partial counts; partial output files are not described
as rolled back. A successful archive export reports its bundled icon count
explicitly. The new archive hint and completion text have English and
Simplified-Chinese values.

Root performed static source/identity/contract/theme/Git review only. Full picker
callbacks, readonly/stale/busy behavior, actual-component themes/locale/320px,
official filename vectors and native/provider dialogs remain for the sole
assembled-batch verifier.

## Standalone management189

The toolbar overflow menu has a Manage custom icons action beside database
maintenance. Its independent canManageIcons admission defaults false and requires
native runtime/current database and no busy/reload/close state. It does not
inherit maintenance's writable requirement or need a selected entry. No toolbar
preference/pinning/schema field is added; the normal overflow order retains it.

openStandaloneCustomIcons rechecks native/current source and command-surface
admission after the toolbar menu closes, captures the current view/session epoch
and revision, and loads the same manager through its actual reactive identity.
The draft's explicit entry/standalone return mode ensures closing a standalone
manager does not open an entry picker or apply its pending icon selection.
Existing entry management retains its return behavior. Empty databases can
import into their icon pool, and readonly databases can select/search/export;
rename/delete/import continue to require writable admission. Source switches,
revision/catalog changes and busy ownership use the same188/187 guards.

This is an extra management entry point, not a claim that KeePass's complete
group picker/editor/icon/codec behavior is implemented. Root performed static
menu/call-chain and Git review only; empty/readonly/native/browser/busy/stale
menu, complete page and actual-component behavior remain delegated.
