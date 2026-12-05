# Bounded WMF rounded rectangles

Development source, 2026-12-05; assembled verification is pending.

The common WMF admission now accepts META_ROUNDRECT (0x061c). Its complete
18-byte record contains six signed 16-bit parameters in height, width, bottom,
right, top, left order. Corner dimensions must be positive and at most 4096;
the ordered rectangle uses the existing dimension/area bound. Each primitive
charges 32 work units, retaining the original aggregate and canvas/work limits.
This intentionally admits a bounded subset rather than every native drawing
parameter. Ordinary WMF frame observation includes the new drawing record, so
its stable anisotropic origin/extent must exist before every rounded rectangle.
SaveDC/RestoreDC, object ownership, header/record/EOF gates and unknown-record
refusal remain. Placeable WMF uses the same common record admission.

The existing private Windows memory renderer already plays admitted WMF records;
its complete source is unchanged. Import/preview/export geometry, fresh icon IDs,
one candidate publication, no automatic save and masked vault state remain the
existing paths. No HDC/device/file/stream decoder, external codec, command/schema,
setting, UI or CSS path is added. Other platforms still refuse native decoding.

Primary sources inspected without execution:

- Microsoft SDK RoundRect documentation, commit 656e9656bfaef34dd29cd7ee9e1146aec17e924c:
  https://raw.githubusercontent.com/MicrosoftDocs/sdk-api/656e9656bfaef34dd29cd7ee9e1146aec17e924c/sdk-api-src/content/wingdi/nf-wingdi-roundrect.md
  SHA-256 d79b4ec963b475775f8abc1a59183ad76f1143899d4d53b4a799b5cc65409da4.
- Wine's native WMF reader and type definitions, commit 42c95e676ec8d00245af5839d39ba330dc6576d0:
  https://raw.githubusercontent.com/wine-mirror/wine/42c95e676ec8d00245af5839d39ba330dc6576d0/dlls/gdi32/metafile.c
  SHA-256 4444eb2a5b0d5b1deb646913a4e8f29295df7fce63ce4ad91e9c519612812b90;
  include/wingdi.h SHA-256 7b2ef011171769457253034c9e209fa37445b3e19b5decb91e15ee564ddaa59c.

Read-only copies and a full receipt are retained in
B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/wmf-roundrect-primary-source.
No third-party implementation or fixture is copied into product code. These
sources explain the parameter contract; actual Windows decoding remains pending.

Root prepares three portable admission/resource/frame groups, two Windows
pixel/PNG/publication/KDBX groups and one other-platform refusal group without
executing tests, compiler, formatter, build or product UI. All original 31798
test bytes remain an exact prefix. Removing only the admitted record case and
its frame-observation alternative restores all original 26201 source bytes,
SHA-256 c720ab98902a4a9c608be099478ca2dcd15753e991a415e39ab7ca55929d9bcb.
The sole verifier accepts the later combined composition once; actual failures
go to an independent repair agent. Full commits integrate through cherry-pick -x.
The broad icon compatibility TODO stays partial; other curves/records, complete
GDI+ and real-client compatibility are not claimed.
