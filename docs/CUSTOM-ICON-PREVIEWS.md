# Read-only custom icon previews192 (development, unverified)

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
cache. Entry/group picker and manager consumers follow in the next frontend unit.

This addresses the PNG-only picker rejecting an entire existing mixed-format
pool without weakening the renderer's PNG-only guard. Snapshot MIME guessing,
other editor/list surfaces and full official GDI+ compatibility remain separate.
Root performed static source/contract/ownership/Git review only. Seven-format,
invalid siblings, byte/dimension/aggregate limits, readonly/old/queued-cancel
origins, raw database unchanged, actual page/UI and real platform evidence are
assigned to the sole assembled-batch verifier.
