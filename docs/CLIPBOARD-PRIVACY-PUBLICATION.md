# Clipboard privacy publication

Development source, 2026-12-05. This unit follows the frozen installed-font
catalog batch. Root prepares and reviews source, Git and static TypeScript AST;
the sole verifier owns later formatting, compiled/runtime checks and one
assembled latest-Main build. No broad TODO is checked by this document.

The official local reference is KeePass2.x-VS2022 under
`.workbuddy/todo-verification/xml-official-source/`, specifically
`KeePass/App/Configuration/AceSecurity.cs` and
`KeePass/Util/ClipboardUtil.Windows.cs` (`AttachIgnoreFormatsW`).
`ClipboardNoPersist` and `UseClipboardViewerIgnoreFormat` both default to true.
Windows documentation names the history/cloud registered formats at
<https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats>.
These are requests to cooperating OS features/viewers, not an enforcement
boundary against a clipboard reader.

`security.clipboardNoPersist` and `security.useClipboardViewerIgnoreFormat`
are strict boolean TS/Rust settings, with true defaults for old, missing or
invalid values. Existing clear interval and exit/lock policies retain their
defaults. `ConfigStore::clipboard_preferences` copies only these two flags
and the nonnegative clear interval; it never clones remote credentials.

`ClipboardPrivacy { no_persist, viewer_ignore }` is a nonsecret Copy value.
Legacy platform wrappers enable both flags. Production text and binary writers
receive explicit current policy. Windows registers and prepares all buffers
before opening/changing the clipboard, then uses the same invisible owner,
OpenClipboard guard and publication transaction for markers and payload:

| Setting       | Registered format                              | Exact bytes                        |
| ------------- | ---------------------------------------------- | ---------------------------------- |
| Viewer ignore | `Clipboard Viewer Ignore`                      | NUL-terminated UTF-16LE `SecPivot` |
| No persist    | `ExcludeClipboardContentFromMonitorProcessing` | `01 00 00 00`                      |
| No persist    | `CanUploadToCloudClipboard`                    | `00 00 00 00`                      |
| No persist    | `CanIncludeInClipboardHistory`                 | `00 00 00 00`                      |

Every requested marker is published before the secret-bearing text or entry
payload. Preparation failure preserves the existing clipboard. Marker/payload
publication failure or wipe-ownership commit failure attempts EmptyClipboard
under the same open lock and returns an error. Unpublished owned buffers are
zeroized and freed; successful SetClipboardData transfers memory to Windows.
Rollback failure remains an error and is not a proof of clipboard erasure.
No live shared clipboard is required by the prepared fixtures.

`clipboard_privacy_supported() -> bool` performs no clipboard I/O and returns
true only on desktop Windows. `clipboard_write_text` accepts text and optional
`windowOrigin { token, sessionId }`; the native handler zeroizes its short-lived
text, reads saved scalars, writes the native text and commits the existing
fingerprint/sequence/generation wipe before returning
`{ clearSeconds, windowToken }`. Unsupported platforms return explicit null.
Publication is released before window-ticket admission takes the active
session mutex. Requested origin tokens survive refused admission so a sensitive
lock cannot fall back to closing an unbound workspace.

The Windows renderer path flushes pending settings successfully, then
revalidates its operation/source immediately before the native IPC. It admits
the complete receipt and executes the existing current afterCopy callback;
it does not create a second renderer timer, re-reserve a legacy wipe or
overwrite the native window ticket. Native errors or malformed/undefined
receipts reject the copy without a Web Clipboard fallback. Only explicit null
permits the existing browser path. Browser/mobile/non-Windows paths retain
their immediate serialized write behavior. `security.copyValue` passes its
visible-lifetime guard through native publication and follow-up admission.

Native all-vault menu copies pass the captured saved flags. Binary entry
exchange snapshots UUIDs/session/epoch/topology, flushes settings and validates
the same source before invoking its addressed native command. Its payload uses
the same privacy transaction. Its native command commits the binary
fingerprint/sequence/generation wipe before replying, and the renderer uses
the shared write queue instead of a second scheduling IPC. See
`CLIPBOARD-ENTRY-OWNERSHIP.md` for the complete transaction and queue contract.

Prepared evidence includes the complete original synthetic writer/publication
and auto-type fixture bodies with explicit import/API seams retained, seven new
writer groups, seven native publication/command groups, two native persistence/default
groups and twelve frontend service groups. These cover four policy combinations,
exact registered-format bytes and ordering, each preparation/publication failure
position, commit rollback, saved scalar use, window-ticket ownership, strict
receipt admission, unsupported fallback, source retirement and explicit clear
while native IPC is pending. Old writer oracles use explicit false/false policy
to continue verifying the single-payload transaction; their remaining oracles
are unchanged. Real OS clipboard/history/cloud/viewer behavior, native WebView
and cross-client ownership remain outside this prepared synthetic evidence.
