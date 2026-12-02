# Read-only custom icon previews192–193 (bounded composite verified)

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

get_custom_icon_previews is a native read-only source-bound command. It accepts
sessionId and expectedRevision and returns the lifetime token, revision, a UUID
map of bounded PNG data URLs and unavailable UUIDs. It never modifies database
images, references, metadata, dirty state or revision and never reads a file/URL.

The caller owns OpenGuard. Capture, queue admission, each image and final reply
check IconOrigin, rejecting cancellation, close/replacement and active away-back.
The same single icon-worker and persistence permits cover the actual job through
completion, including abandoned invoking futures. Under the session lock, only
bounded raw icon bytes/UUIDs are copied:512 icons,3MiB per image and12MiB total.
Private copied byte buffers use Zeroizing; decoding runs outside session locks.

The existing bounded seven-format decoder accepts PNG, JPEG, GIF, BMP, ICO,
TIFF and WebP. Preview-only thumbnails fit inside128x128 while preserving aspect
ratio, without enlarging small icons or changing stored images. GIF/TIFF previews
use the decoder's single-image result; animation/full multi-page behavior is not
claimed. Output is PNG, at most256KiB per image and16MiB of data URLs in total.
Invalid/unsupported/over-budget images have unavailable UUIDs; valid siblings
remain usable. SVG, EMF/WMF, arbitrary data MIME and remote URLs are not admitted.
Decoder dimensions4096 and64MiB best-effort allocation follow the existing raster
policy; this is not a whole-process CPU/heap guarantee.

vault.getCustomIconPreviews checks revision/source/epoch/page before and after
the native reply, validates the returned origin, all PNG URLs, UUID uniqueness,
success/failure disjointness and total count. It returns copied preview data;
it neither publishes VaultState nor changes the existing raw image snapshot
cache. Entry/group picker and manager consumers are wired in193 below.

This addresses the PNG-only picker rejecting an entire existing mixed-format
pool without weakening the renderer's PNG-only guard. Snapshot MIME guessing,
other editor/list surfaces and full official GDI+ compatibility remain separate.
Root performed static source/contract/ownership/Git review only. Seven-format,
invalid siblings, byte/dimension/aggregate limits, readonly/old/queued-cancel
origins, raw database unchanged, actual page/UI and real platform evidence are
assigned to the sole assembled-batch verifier.

## Picker and manager consumers193

Entry/group picker drafts are reactive, preserving their exact object identity
while copied previews arrive. The page checks draft/view/epoch/revision before
and after the read; old replies neither replace another draft nor reset a user's
current selection. Loading state covers preview acquisition. Built-in selection
is available locally, while Apply and manager launch wait for the bounded read.
Invalid/unsupported siblings report a localized count; valid custom previews
remain selectable. A failed read shows the existing generic availability message.

Manager load reads the catalog and then same-revision previews, also requiring
matching lifetime tokens. Both commands run on the existing shared queue, without
overlap. Names/UUIDs and delete/rename/export admission retain the catalog's full
icon set, including unavailable previews. Reload/import/rename/delete refresh
both catalog and previews. Closing back to entry/group reuses only a completed
current-revision preview map; an incomplete/old map triggers a new source-bound
read. The page never replaces the raw native icon cache with thumbnails.

The UI uses existing settings-note/warn/status and shared grid/ModalShell/Button
primitives. No CSS, token, glyph, metric or persisted setting is added. Complete
page/service/component callbacks, seven formats, partial failures, selection
retention, source changes, readonly manager and themes/locale/320px remain for
the sole unified verifier; these are development changes only.
