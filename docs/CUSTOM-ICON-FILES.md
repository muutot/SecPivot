# Custom icon file jobs187 (development, unverified)

The native import_custom_icons/export_custom_icons commands connect the raster
pool to local files and mobile document URIs. IPC carries selected paths, optional
SAF display names, UUIDs, a revision and the catalog lifetime token. Export replies
contain only exported/failed counts; image bytes remain native. Import replies
contain fresh UUIDs in selection order and the authoritative masked full-icon
state, including the ordinary bounded preview URLs. Raw file/decoder buffers and
export PNG bytes are not returned through the file commands.
Service methods copy the complete request before waiting, validate bounded inputs
and results, strictly flush settings and recheck session/epoch/page admission.
The visible picker/buttons are connected in following development.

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
transaction over arbitrary external files.

A single selection uses the chosen file/SAF destination. Desktop writes use the
existing atomic writer; SAF writes use its read-before-truncate verified rollback.
Multiple selections use a canonical existing desktop directory. KeePass
FilterFileName substitutions are retained: control/quote/star/colon/question-mark
removal, slash/backslash/pipe to dash, angle brackets to parentheses and trimming
trailing spaces/periods. Local policy bounds the stem to160 UTF-8 bytes and prefixes
reserved Windows device names. Empty names use the supplied localized Export label.
Name collisions receive ` (1)`, ` (2)` and so on, with4096 bounded attempts per icon.
Existing files, directories and symlinks consume names.

Multi-export writes a synced private random sibling, then publishes without
replacement: Windows MoveFileExW flags0 or a same-directory Unix hard link. A raced
existing name retries the next suffix. Filesystems that cannot publish a hard link
on Unix report a failed export; no replacing rename fallback is used. Temporary
cleanup and directory synchronization remain best-effort. Real filesystem race,
ACL, symlink, provider, cancellation and platform behavior still require evidence.

Every actual write reacquires the active/registry locks and the export session,
keeping all open database/mirror paths stable through destination checks and I/O.
The shared reserved-path collector now retains local document URIs as well as
filesystem paths. Filesystem protection resolves file URLs and existing/missing
locations through the existing canonical/case/8.3 guards. SAF protection compares
authority/port and percent-decoded document IDs, including tree-grant URLs, before
the writer runs. Arbitrary provider-specific aliases and native SAF behavior
remain unproved. Mobile directory export remains open.

Official source references are IconPickerForm.cs ImportCustomIcons and
ExportCustomIcons/SaveImageFile, and KeePassLib/Utility/UrlUtil.cs FilterFileName
in the pinned local KeePass2.x-VS2022 source. Raster/GDI+/EMF/WMF boundaries remain
as recorded in CUSTOM-ICON-RASTER-POOL.md. Root performed static source/Git review
only; product checks, synthetic file/source tests, official vectors, disposable
KDBX and mounted/native picker evidence remain with the sole batch verifier.
No broad TODO is checked from this development commit.
