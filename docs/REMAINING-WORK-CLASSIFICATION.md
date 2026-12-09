# Remaining work classification

Classifies every open TODO item so the next round can pick work with a
reachable evidence path instead of retrying items that need a device.

## A0. Synthetic coverage exists, real-device rehearsal still owed

These behaviours already have executed synthetic evidence through the fixture
harness (the `tests/fixtures/*.rs` files driven by the `scripts/test-*.mjs` npm
targets). What remains is a rehearsal on a real desktop, not proof that the
logic is unwritten.

| Behaviour                                                                       | Harness                                           | Assertions / functions                                                                   |
| ------------------------------------------------------------------------------- | ------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| idle and exit lifecycle                                                         | test:idle-exit                                    | 206 / 146                                                                                |
| tray paths, click, hook failure                                                 | test:tray-paths                                   | 95 / 54                                                                                  |
| window search and focus                                                         | test:window-search                                | 49 / 47                                                                                  |
| startup/minimize-after-open policy, restore observer, focus tickets             | test:window-search                                | startup-minimize with a real tray, restore observer transition, four focus-ticket guards |
| cross-window text/binary publication order, foreign equal copy, binary rollback | test:entry-menu-publication                       | 25 passed; equal-external-copy sequence, delayed schedule, zero-seconds cancel           |
| busy/save-cancel/new-workspace timing during maintenance                        | test:maintenance-persistence                      | 8 passed; caller abort keeps the permit until worker publication                         |
| entry menu and focus                                                            | test:entry-menu-focus                             | 46 / 31                                                                                  |
| system lock list behaviour                                                      | test:entry-list-system-lock                       | 79 / 65                                                                                  |
| Auto-Type safety window, replay, OTP, values                                    | test:autotype-safety-window, test:autotype-replay | see fixtures                                                                             |
| clipboard publication and wipe                                                  | test:clipboard-write                              | see fixture                                                                              |
| options unified flows                                                           | test:options-unified                              | see fixture                                                                              |
| custom icon commands                                                            | test:custom-icons-command                         | see fixture                                                                              |

## A. Needs a real OS session, device or external client

Nothing here can be closed from source inspection or unit tests alone; each
needs a named environment. Twelve behaviours that were counted here now sit in
A0 with named fixture coverage, and what is left in this table is dominated by
**true external dependencies**: a real KeePass GUI, the Kee browser extension, a
live WebDAV endpoint, an Android device, and CI signing plus four-ABI packaging.

| Area                         | Items                                                                                                                                                                                                                               | Env                  |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------- |
| Change journal dialog layout | narrow width, large font, both themes                                                                                                                                                                                               | real WebView         |
| Screen reader and paging     | stable paging, virtual list, ARIA, big vault; Narrator/NVDA and mobile                                                                                                                                                              | Win desktop + mobile |
| 1Password                    | real 1PIF/1PUX files and native picker                                                                                                                                                                                              | real export + picker |
| Bitwarden                    | real export, dynamic links, source match rules                                                                                                                                                                                      | real export          |
| LastPass                     | real export file and native picker                                                                                                                                                                                                  | real export          |
| XML exchange                 | real KeePass GUI object/history/attachment/extension interop                                                                                                                                                                        | KeePass GUI          |
| Remote storage               | WebDAV provider, auto reload, conflict merge, blank password, mobile key store                                                                                                                                                      | live endpoint        |
| KPRPC / KeePassHttp          | real Kee extension and browser bridge interaction                                                                                                                                                                                   | Kee + browser        |
| Window/tray/entry            | startup lock, minimize, focus restore, Esc/save/close, tray combinations, hook failure, copy-then-background, export post-actions                                                                                                   | Win desktop          |
| Native Auto-Type             | ordinary/global/menu/OTP/TCATO input, target change, focus hand-off, delay precision, HKL/IME, character picker, HOTP IPC, reference confirmation focus                                                                             | Win desktop          |
| Native dialogs/files         | cmd:// and newer-KDBX confirm/cancel/source change, master-key expiry, weak KDF, retry budget, keyfile-only open, pickers, save-as, local backup, encrypted-export symlink/alias/8.3, corrupt dates, close/window/tray save prompts | Win desktop          |
| System lock and idle         | app/system idle, background threads, renderer failure, minimize/session/RDP/suspend/logoff, busy-vs-save timing                                                                                                                     | Win desktop          |
| Clipboard lifecycle          | cross-window text/binary order, foreign owner, timed/exit wipe interleaving, OS history/cloud/viewer formats                                                                                                                        | Win desktop          |
| Other desktop platforms      | file, window and clipboard behaviour; non-Windows Unicode, window hand-off and keyboard-layout input                                                                                                                                | macOS/Linux          |
| Compact layout               | narrow columns, real column drag, large font, contrast, font/attachment/preview layout                                                                                                                                              | real WebView         |
| Android                      | onPause/onStop lock, credential/Keystore audit, pickers and providers, NDK four-ABI TLS on device                                                                                                                                   | Android device       |
| Secret buffers               | renderer/framework/keyfile buffer and process residue                                                                                                                                                                               | live process         |
| CI and release               | remote CI result, extreme-optimised Windows config, NDK build, signing, four-ABI APK assets                                                                                                                                         | CI + signing         |

## B. Product decisions — all settled 2026-12-13

Every open product question was answered "do not change"; the reasoning lives in
the contract reference so none of these gets reopened as a gap.

| Item                                                            | Decision                                                          |
| --------------------------------------------------------------- | ----------------------------------------------------------------- |
| favicon download keeps one history version per entry            | **no** — one run can repoint every entry of a host                |
| reference-confirmation semantics and a "do not ask again" entry | **no** — official asks once per operation, one setting per dialog |
| official password column in the Auto-Type picker                | **no** — low-value, high-exposure surface                         |
| remote credential recovery after a lost key-store entry         | **impossible**; the condition is now explained in the UI instead  |
| Secure desktop master-key entry and process DACL                | **no** — capture exclusion already covers the exposure            |
| Windows Favorites export                                        | **no** — a plaintext index outside the vault                      |
| Policy / UIFlags / KeyCreationFlags / KeyPromptFlags            | **out of scope** — administrator-enforced state                   |
| TPM account binding                                             | **deferred**                                                      |

## C. Reachable from source and tests (4)

| Item                                                  | Starting point                                | Note                                                |
| ----------------------------------------------------- | --------------------------------------------- | --------------------------------------------------- |
| EMF/WMF records, picture frames, GDI+ compatibility   | metafile decoder in custom_icons              | needs a new decoder basis                           |
| 1Password per-URL matching and history representation | 1PIF/1PUX parsers                             | needs the real source rules                         |
| Unknown KDBX XML element retention                    | vendored FromXml/ToXml unknown-node path      | crosses every type level and the vendored hash gate |
| WS escaped path and file encoded DOS root             | one new executed System.Uri basis per dialect | blocked on a new oracle run, not on coding          |

The character-picker, UTF-16, transform, IPv6/IDNA, AceFont and non-Windows
input rows are resolved or reclassified; the mobile icon export, recursive
SprEngine, keyfile discovery and system-lock rows moved to the device class or
to an explicit decision.

Ordering guidance: item C entries each need a new official or platform basis
before code, so budget one basis lookup per item; A and B items must not be
retried without the environment or the decision.
