# Custom icon management184–185 (bounded composite verified)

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

Native catalog, rename and deletion commands are connected to the vault service.
The catalog is metadata only: each UUID has its optional exact name/time and
separate current-entry, recursive-history and group reference counts. It scans
all stored records, including recycle-bin contents, rather than trusting flat
dependency reverse indexes. No entry string values or image bytes enter this DTO.
Read-only sessions can inspect it. The immutable native lifetime and expected
revision bind subsequent writes; close/reopen, revision changes and invalid
targets refuse instead of retargeting another session.

All three commands share one worker semaphore and acquire the existing native
persistence permit. The worker retains both through analysis/publication even
if its invoking future is dropped, and checks the native origin again after
waiting. Renderer services capture session/epoch and copy scalar origin/args
before yielding; mutations strictly flush settings and recheck active/page
admission before invocation and reply adoption. Catalog replies are bounded,
validated and copied before use. Browser previews refuse these native operations.

Rename changes only the icon's name and its own modification time. Effective
empty names compare against either absent or empty storage without rewriting
no-ops. Names preserve whitespace and Unicode; decimal-digit-only labels map to
an empty name, including .NET's final-LF boundary. The literal official
IconPickerForm.OnCustomIconsAfterLabelEdit is the intended comparison. This
single-icon editor has no synthetic localized multiple-values cue. Full Unicode
version/culture and official UI parity remain unverified.

Delete resolves every selected UUID before cloning, deduplicates aliases, and
removes the icons from one private candidate. Dependency removal reveals each
owner's raw built-in fallback across groups/current/nested history. One captured
native UTC value records each actually deleted UUID in DeletedObjects. Current
entry modification/access dates and history membership stay untouched by the
raw removal. The application publishes a full-icon snapshot once; snapshot
failure restores database, dirty/revision/time/cache and pending reload state.
Empty deletion and effective same-name rename use the existing no-op snapshot.
Neither operation automatically saves the database or applies an icon to entries.

Analysis refuses more than512 icons,100000 current entries/groups,2M charged
steps or5 seconds. Icon names are at most4096 UTF-8 bytes without NUL; each
existing image is at most3MiB and aggregate raw images at most12MiB before a
full-icon publication. Repeated raw deletion scans are charged before cloning;
deadline failure after candidate work still prevents publication. These are
explicit local resource limits, not assertions about decoded image validity.

CustomIconsDialog185 now connects catalog/rename/delete from the entry icon
picker. The 2026-12-18 manager layout presents icons as a responsive thumbnail
tile grid with optional name, compact total reference count, selection check
badge, and UUID/time/full reference breakdown in the tooltip and ARIA label. It
supports name/UUID search, unnamed-first natural sorting, multi-selection and
column-aware arrow/Home/End focus; see `docs/CUSTOM-ICONS-MANAGER-LAYOUT.md`.
Inline rename and deletion steps keep exact catalog identity; deletion shows
copied selected names and aggregate current/history/group counts. Cancel
changes no icons. Mutations disable dismissal until their source-bound reply
and metadata refresh complete; loading-only dismissal may retire the read.

The page captures view/epoch/revision and selected UUIDs, retires the entry picker
while managing icons, and guards keyed draft identity and request generations.
An external revision clears stale metadata and requires Refresh; tab/close/reload
retires the manager. After its own mutation, it adopts the returned revision
and reloads metadata. Close recreates the entry picker with latest revision and
images only if all original entries still exist in the same view/lifetime; a
deleted selected custom icon reveals the first entry's current fallback. No
manager action implicitly applies an icon to selected entries.

Image import/export pickers and group-editor access remain subsequent work.
Pending tracked-snapshot ownership and general nested-history
handle APIs remain separate boundaries. Direct native/command/service/UI tests,
disposable KDBX save/reopen, official comparison and final combined verification
are delegated to the sole verifier. No broad TODO is checked from this commit.
