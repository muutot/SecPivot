# Custom icon raster pool186 (bounded composite verified)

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

Database::create_custom_icon creates a fresh unreferenced pool record with empty
entry/group owners, absent name/time and no tombstone. It avoids existing icon
and deletion UUIDs and does not manufacture a temporary entry or group. Existing
entry/group custom-icon creation APIs retain their own behavior. This extends
only the already patched icon.rs; the12-file scope and48 untouched files remain.
Static archive/hash/diff preparation is separate from executed reconstruction,
formatting and dependency tests owned by the sole batch verifier.

Native custom_icon_images.rs recognizes PNG/JPEG/GIF/BMP/ICO/TIFF plus WebP by
content, using the pinned image0.25.8. Input is at most8MiB, dimensions at most
4096x4096 and decoder/output allocation accounting requests64MiB. Decoder-internal
accounting is best-effort; this is not a process-memory or CPU deadline guarantee.
Inputs with zero dimensions, unknown/unsupported formats or decode failures refuse.
Animations/multipage formats use the decoder's first image. Later Windows classic
EMF/placeable WMF admission and private GDI+ raster development are recorded in
`docs/CUSTOM-ICON-METAFILES.md`; they are outside this historical raster freeze and
unverified. Unsupported records and complete GDI+ compatibility remain open.

Import normalizes decoded pixels to PNG, stripping source container metadata.
Images with both dimensions at most128 retain their geometry; if either is
larger, resize_exact requests128x128, as the official GfxUtil.ScaleImage call
does. CatmullRom interpolation is a local bicubic implementation; exact GDI+
pixel/color/profile parity is unproved. Each normalized PNG is at most256KiB.
The file's stem supplies an optional unchanged name; numeric names are retained
at import, unlike explicit rename's label normalization. New icons keep absent
modification times, matching PwCustomIcon's constructor and official import.

import_custom_icons accepts up to64 prepared icons and enforces the512-icon pool
limit. Existing catalog bounds and a second candidate preflight cover complete
publication; one private candidate adds all records with fresh UUIDs and publishes
a full-icon snapshot once. No entry/group icon, dates or history are changed,
and the database is not automatically saved. Empty input is an unchanged snapshot.
The reply contains new UUIDs in input order and authoritative state.

The186 export preparation reads selected pool images under native lifetime/
revision validation, re-encodes PNG and retains their original geometry. Existing
icons larger than128 are not silently resized on export; output is at most32MiB.
The187 custom_icon_export_inputs method captures selected bounded labels/images;
encode_custom_icon_png performs the decoder work outside session locks. Native
file/URI reads, destination protection and writes are connected in187; picker/UI
integration follows. See docs/CUSTOM-ICON-FILES.md. No image bytes are exposed
through renderer IPC as file-command buffers; import snapshots retain their
ordinary bounded preview URLs.

Raster decoder feature dependencies already appear in the committed Cargo.lock;
root has not run Cargo resolution, compilation, formatting or product checks.
Direct image-format/geometry/name/pool ownership/rollback tests, disposable KDBX,
official comparison and final combined evidence remain delegated. No broad TODO
is checked from this development commit.
