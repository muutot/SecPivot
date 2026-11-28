# Pitfalls

Recurring traps discovered while developing SecPivot. Read before touching the relevant subsystem.

## Frontend

- **Keep Svelte script fixtures in the runtime's JavaScript realm.** Svelte
  admits ordinary objects by prototype identity. A vm-created object literal
  passed to an imported runtime can be treated as nonproxyable, making direct
  reads pass while subscribed derived values stay stale. Compile complete
  production scripts with synthetic props/services, execute their literals in
  the runtime's realm and assert the subscribed state after toggles.
- **History color switches must use one retained native pair.** A fresh renderer
  entry can differ from the current side captured when history was read. Retain
  both color sides, distinguish unset from black, update text and swatch together
  and invalidate switches on replacement. Background and foreground are separate
  native properties and must each produce their own change flag/count.

- **Protected-field read caches need lifetime and per-field ownership.** Bind
  dialog reads to their origin prop and reject obsolete view/session epochs,
  entry/version objects, selections and rows. Subscribe synchronously to tab
  transitions and snapshot publication because batched effects can miss A→B→A.
  Clearing a pending Map starts a new lifetime; an old finally may delete only
  its own operation token. Hide must remove cached plaintext, while null/errors
  stay hidden and retryable. Use null-prototype records for literal field names;
  ordinary objects inherit `toString` and treat `__proto__` as a prototype setter.
  Svelte does not deeply proxy null-prototype records: replace the record after
  reveal/hide edits to publish changes. Test snapshots must preserve literal keys
  and assert the subscribed renderer state, not only a direct function read.

- **`$derived(get(store))` is frozen in Svelte 5.** `get()` subscribes inside `untrack`, so a `$derived` whose only inputs come from `get(appSettings)` evaluates once and never re-runs — inputs fed from it show stale values after the store changes (reported as "远程配置改完又变回老数据"). Fix pattern (as in `RemoteSettingsPanel.svelte`): mirror the store into `$state` and re-subscribe in an `$effect`, then derive from the mirror. The same applies to `$effect(() => { ... get(appSettings) ... })` with no other reactive reads — it never re-runs.
- **Rune values returned from a composable need getters.** Returning `{ code, remaining }` directly captures their current values and triggers `state_referenced_locally`; consumers then keep the initial snapshot. Return `get code() { return code; }`-style properties (as in `useTotpCode.svelte.ts`) so reads stay reactive.
- **Do not persist passwords in config or localStorage.** The browser fallback stores only demo data (`demo://vault.kdbx`). Never store a real vault password outside the backend session.
- **`.settings-scroll` relies on flex-shrink.** It scrolls only because its parent `.settings-content` is a fixed-height flex column and the scroll div has `min-height: 0; overflow: auto`. Do not add `height: 100%` or wrap it in an unconstrained parent.
- **Theme updates must go through `applySettingsToDocument`.** Changing `appSettings.general.themeColors` does not re-theme the page until bootstrap applies it. Panels that edit theme colors should subscribe to the store and reapply.
- **Nested store state must be replaced, not mutated.** `appSettings.updateGeneral("fontSizes", {...})` with a new object. Mutating `s.general.fontSizes.base` in place is invisible to persistence.
- **Number inputs in settings are textfields with hidden spin buttons** (`.settings-input`). Reuse that class; do not hand-roll another appearance reset.
- **`--slider-pct` must be initialized on first render.** Derive it from value/min/max in the template so the filled track is correct before any input event.
- **The edit tool matches LF only.** Files written by PowerShell tools may carry CRLF (e.g. `VaultWelcome.svelte` did); large `edit` oldStrings then fail with "could not find". Normalize the file to LF with the .NET API (UTF-8, no BOM) first — git's `core.autocrlf` keeps the diff clean — then use small edits.
- **Remote (`s3://`) paths must stay out of recent files and the lock-screen reopen.** `rememberRecent` skips `s3://` paths and the remote open/create methods never set `vault.remembered`, because the local open flow cannot reopen a remote vault.
- **Mirrored layout state must be written to the settings store in dependency order.** `saveLayout` writes `entryColumns` before `panelWidths`, because the `$effect` mirroring `appSettings` into `entryColumns` (`+page.svelte`) resets that state to the store's current value synchronously on each `updateGeneral`. Writing `panelWidths` first would re-store the stale pre-drag widths and undo a just-finished column resize.
- **Async child actions must return and await the parent's real promise.** If a dialog calls a promise-returning callback through `void` and its local `saving` guard awaits only that discarded wrapper, the guard clears immediately: the user can submit again or close the dialog while a composite backend write is still running. Return the parent promise from the prop handler and keep cancel/re-submit disabled until it settles; page-owned completion UI must also pass the captured visible-session epoch before closing or changing selection.
- **Capture the visible-session epoch before native dialogs.** A file picker/read/parse result can return after a tab switch; checking only the current `sessionId` lets A→B→A revive the first A action, while recapturing after the picker can send A's import to B. Capture the page or keyed child view before opening the dialog, discard its result unless that exact epoch remains current, and wrap every nested async vault call (including later loop iterations) with the original `sessionId`. This gate must run before any backend read/write triggered by the picked path, including every attachment-export entry point (detail row and preview dialog).
- **Key stateful children by the owner of the published snapshot.** The active-session store may change before the replacement `VaultState` is published (or after it during open/create). Keying `GroupTree` directly by that notification can remount it with the previous database and still leak expansion, rename, or context-menu state when copied databases share UUIDs. Track the session that owned each published snapshot and key the child by that owner; clear page-level menus, drawers, notices, and sensitive form choices in the active-session transition.
- **Recursive components must forward optional action callbacks.** A callback present on the top-level `GroupNode` does not automatically reach nested instances. Keep every context-menu action prop (including `onmeta`) in the recursive invocation and cover the forwarding contract, otherwise an action can work only for root-level groups while the TODO appears complete.
- **Gate secrets again at the external side effect.** Binding `get_entry_password` to a captured `sessionId` protects the backend target, but comparing only that id after the await still lets A→B→A accept the first A response. Check the original visible-view epoch immediately before writing to the clipboard (and gate its toast/error too); a stale secret must be discarded without invoking the consumer. A stateful child must also invalidate its guard on destroy, otherwise its detached async callback can still reach the clipboard even though a replacement component owns the visible view.
- **Capture sensitive export options before native pickers.** The emergency-sheet checkbox is page state and a tab switch clears/reuses it. Snapshot `includePasswords` together with the original view before opening the save dialog, discard stale picker results, and never read the live checkbox after the await; apply the same picker gate to CSV export.
- **Shared external activity needs owned leases, not a boolean.** TCATO must suppress focus-loss locking synchronously before its window steals focus, but concurrent/stale open attempts cannot safely share `setOpen(true/false)`: an old failure can clear a newer confirmed overlay. Give every pending attempt an idempotent lease, keep backend-confirmed open state separate, and gate user-facing completion with both the originating view epoch and latest-operation generation. A successful lease may bridge event-delivery latency only while no newer open/close event has advanced the event generation; a close event must make every older success incapable of reviving the activity.
- **A captured `sessionId` routes work; it does not own the current UI.** Page mutations should keep writing to their originating session after a normal tab switch, but their success/error notices, selection cleanup and dialog completion must also pass the original `SessionViewToken`. Comparing only `vault.getActiveSessionId()` accepts the first A callback after A→B→A. Confirmation closures must capture the token when the dialog is created and reject it again before starting the backend mutation.
- **Dialog save callbacks must report whether their original view still owns completion.** A child that fires a parent Promise through `void`, closes immediately, or unconditionally calls `onclose` after await can close a replacement A dialog when its first A save finishes late. Await the real callback, keep cancel/Escape disabled while it settles, and let the parent return a boolean (or equivalent token result) before the child closes. A dialog that writes to the backend directly must instead own a session+resource view guard, invalidate it on destroy/resource replacement, and gate close/error/finally writes with the captured instance token.
- **Tauri's native drag-drop handler blocks HTML5 file drops on Windows.** `dragDropEnabled` defaults to `true`, which installs a native IDropTarget over WebView2; `ondragover`/`ondrop` never fire for OS file drags and the cursor shows the forbidden icon (reported as "拖动文件到指定位置仍然是禁止的"). Set `"dragDropEnabled": false` in the window config (`tauri.conf.json`) when drops are handled with HTML5 events only — Tauri's own `onDragDropEvent` then stops firing, so never mix both mechanisms.
- **A bare `data-tauri-drag-region` is self-only.** Tauri resolves the region by walking the mousedown composed path and stopping at the first clickable element; a valueless attribute then requires the click to land on that exact element, so a chrome row whose area is entirely wrapped in child elements (the toolbar's three full-width groups) leaves every blank stretch dead (reported as "工具栏空白处拖不动窗口"). Use `data-tauri-drag-region="deep"` for such rows — buttons and inputs still block the drag — but keep the bare form on containers fully covered by interactive content (`.main-content`, `#settings-content`), where `deep` would turn the entry list / settings body into a window-drag surface and break selection and text selection. Never put the attribute on the interactive element itself; that is what makes a button drag the window.
- **XML element casing is part of the wire contract.** Serde's default field names are lowercase, so a KDBX/KeePass document written without `#[serde(rename_all = "PascalCase")]` emits `<root>`/`<meta>` instead of `<Root>`/`<Meta>`. A self-round-trip test still passes (writer and reader share the same wrong spelling) while every foreign payload fails to parse — assert the literal element names in tests, and parse a hand-written document from another client in the same suite. (Reported by the entry-exchange round-trip test.)
- **Debounced settings writes must treat backend replies as versioned acknowledgements.** A `set_config` reply for snapshot A must not replace the store after snapshot B was queued, or the UI rolls back and later edits can permanently omit B. Keep only the latest pending snapshot, apply a reply only when no newer value exists, continue to the newer value after an older failure, and make `flush()` await an already in-flight write even when the pending slot is temporarily empty.
- **A `transform` (or `filter`/`perspective`/`contain`) on an inline wrapper traps fixed-position overlays.** `.totp-input-actions` used `transform: translateY(-50%)` for vertical centering; CSS then made that ~50px span the containing block for TotpQrButtons' `position:fixed; inset:0` capture overlay and picker modal, so the screenshot picker rendered as a tiny thumbnail inside the TOTP input and region-select cropped the wrong pixels (reported as "二维码识别不了"). Center small wrappers geometrically (`top: calc(50% - 12px)`) when their subtree renders fixed overlays; `component-contracts.test.mjs` guards the rule.

## Backend / vault

- **Attachment size is not history content identity.** An equal-length binary
  replacement or protection-only change must still produce Modified in history
  and the timeline. Compare borrowed resolved native Values by name, including
  byte/protection identity; store IDs alone produce false changes after reindexing.
  Keep bytes/hashes out of history DTOs and retain the existing dangling-ref policy.

- **History time metadata must preserve missing values and integer precision.**
  Effective expiry hides inactive dates, and missing enabled/count values differ
  from false/zero. Project both raw Times in the same native read; display seven
  nullable rows and send usage counts as decimal text instead of JS numbers.
  The native model still uses usize, so text does not enlarge its32-bit domain.
  Compare creation/raw expiry/enabled for content identity, keeping modification,
  access, usage and location as visible bookkeeping. Count raw rows once and
  clear comparison switches when the retained history selection changes.

- **Equal-time group comparison must retain creation and expiry identity.**
  The dependency clears all Times during group comparison, hiding changed
  creation, expiry date and enabled status. Capture first-party candidates after
  bin exclusion, then reject surviving differences after merge/deletion decisions
  and before persistence. Access/usage and independent moves stay excluded.
  Verify root/child groups, both directions, missing values, KDBX reopen and
  unchanged remote bytes/mirror/dirty session. Official KeePass compares these
  dates but assigns source properties at equality; refusal is SecPivot's policy.

- **Content winners must carry ordinary time metadata without undoing moves.**
  The dependency's update branches copy last modification but omit creation,
  access, usage count and group expiry. Complete actual Created/Updated outcomes
  from the source winner, retaining the independent LocationChanged result and
  previous-parent provenance. Missing optional fields replace older values too;
  usage count is assignment, not max. Check both directions, saved/reopened KDBX,
  repeated sync, opposing content/move winners and permanent deletion controls.

- **Passwords are not surrounding form whitespace.** Remote secret normalization
  once trimmed both edges, breaking valid WebDAV passwords before Basic auth.
  Preserve opaque secret strings in frontend queues, native configuration and
  transport construction. Exact empty means keep; whitespace-only means replace.
  Compare synthetic credential values without logging assertion operands.

- **Ignored XML still needs syntax validation and quotas.** A streaming DAV
  field reader skipped duplicate attributes, illegal references and broken PI
  names inside extensions. Validate the whole document before returning keys,
  and cap raw/decoded bytes, events, depth, attributes and objects before large
  allocations. The tree parser alone replaces surrogate references and accepts
  reserved PI names: keep independent strict checks and .NET oracle controls.
  Decode UTF-8/UTF-16/known legacy charsets without replacement, reject DTD without
  a resolver, and retain the existing field-specific diagnostic boundary.

- **History equality must include expiry on every merge path.** Preserving
  same-time history only when current timestamps match still loses expiry-only
  variants in the ordinary unequal-current merge. Retain both original histories
  outside the dependency merge and apply timestamp/content/expiry union afterward.
  Its history pass otherwise replaces missing dates with the Unix epoch, merging
  undated and actually epoch-dated versions or creating duplicates on resync. Verify
  both directions, KDBX reopen, restoration and repeated merges; official KeePass
  itself keys its history union by timestamp, so extra retained variants are an
  enhancement rather than a claim of cross-client duplicate preservation.
  Creation time is version content too, including absent vs concrete dates;
  access/usage/location bookkeeping remains excluded. Capture creation-only
  losing current versions and refuse surviving same-time current conflicts.

- **History restore must restore creation before recording the new action.**
  Restoring only expiry keeps the newer creation/usage metadata. Copy ordinary
  snapshot Times while retaining current location, then set one fresh
  modification/access timestamp and increment a known count. Preserve absent
  counts and saturate overflow; retain pre-restore Times for undo. Official GUI
  uses RestoreFromBackup followed by Touch(true,false), without relocating.

- **WebDAV status belongs to one response or propstat.** Applying properties
  immediately let a404 block overwrite valid size/date or classify a file as a
  directory. Stage each block until its end and apply only explicit2xx results;
  status can occur before or after prop. A response-level failure excludes the
  resource, while unavailable properties keep the href with optional hints.
  Preserve existing missing-status compatibility, reject explicit malformed or
  duplicate status without its reason phrase, and test both orderings through
  the real no-auth loopback transport.

- **Expanded names and parent context define WebDAV fields.** Matching only
  local names let extension href/response/collection properties replace the
  real file or hide it. Resolve DAV namespaces, use expected parent containers,
  and ignore entire unexpected subtrees. Prefix aliases and default namespaces
  are equivalent; an entirely unqualified legacy document is a separate mode.
  Malformed-property regressions must qualify the field and use its actual DAV
  container, rather than placing unrelated unqualified metadata under response.

- **Mocks must respect named-property requests.** WebDAV's collection filter
  depended on resourcetype even though PROPFIND asked for size/date only; an
  always-generous mock concealed this. Request the type explicitly and verify
  the actual DAV property names with a request-driven response. Missing type or
  size still cannot classify extensionless/zero-byte files as directories.

- **A word in the body does not identify an XML document.** WebDAV's substring
  guard accepted HTML mentioning `multistatus`, while EOF published incomplete
  or multiple-root lists. Validate one completed root before returning objects;
  keep the property reader's specific errors and legal surrounding whitespace,
  comments and PI. Document-envelope checks do not establish namespace/propstat
  or all XML syntax semantics.

- **One XML property can contain many events.** WebDAV Text/CDATA chunks used to
  replace earlier chunks, while GeneralRef was ignored: `a&amp;b.kdbx` became
  `b.kdbx`, and split size `12` became `2`. Read the entire simple property before
  trimming/interpreting it, accumulate references once, and preserve literal
  entity text. Unknown/nested/truncated values must reject the list with a
  content-free error. Keep XML decoding separate from URI percent decoding and
  verify actual request targets, not just nonempty parser output.

- **A WebDAV href is not a logical key.** Leaving `%20`/UTF-8/`%25` in list keys
  makes the request encoder encode their percent signs again, selecting another
  resource. Decode segments once, preserve literal `+` and percent-looking names,
  and reject malformed/structurally ambiguous paths before returning any keys.
  Check raw dot segments before URL normalization and enforce a complete endpoint
  path boundary. Verify actual GET/PUT/readback targets and an untouched sibling,
  rather than only asserting an intermediate string. S3 keys are already logical.

- **Parser errors can carry input values.** Secret-bearing config recovery logs
  only serde_json category, line and column; never interpolate its full Display
  or Debug error. Wrong-typed numeric credential fields used to appear in stderr.
  Preserve the corrupt backup and default-start behavior, and capture the actual
  process diagnostic in regressions rather than checking a formatter alone.

- **Atomic writers must own different temp files.** A fixed `<target>.tmp` plus remove/recreate on `AlreadyExists` lets concurrent writes delete or truncate one another's in-flight files. The writer now uses a random sibling, `create_new`, the same handle for write and sync, and cleanup only for the file it created. Never delete another writer's or a legacy sibling to resolve a collision. This preserves whole-file replacement, not application revision ordering; keep the vault persistence gate.

- **A document URI is only a recent file when its grant is persistable.** `takePersistableUriPermission` fails on providers that only grant a session-scoped URI; the picker swallowed that `SecurityException` and the frontend still stored the `content://` path in the recent list, so the next launch offered an entry that could only fail. The plugin now reports whether the grant was persisted, and a document without a persistable grant stays out of the recent files.
- **A timeout does not bound the memory a response can claim.** The S3/WebDAV downloads buffered the whole body with `Response::bytes()`, and the local vault read used `fs::read`, so a hostile or broken endpoint could make the process allocate until it was killed. Remote objects are now read through a capped copy (the declared `Content-Length` is checked first) and local files are size-checked before they are read.
- **Secret-adjacent files must be created with owner-only permissions.** `util::atomic_write` used to write its temp file with `std::fs::write` (umask default, 0644 on Unix) and then rename it over the target, silently widening a vault file the user had restricted to 0600; the decrypted attachment temp files in `vault/temp_attachments.rs` had the same problem in the shared system temp directory. Both now create their files with 0600 (0700 for the directory) on Unix, and the temp file is created with `create_new` so a pre-planted symlink cannot redirect the write.
- **Remote object keys are untrusted input.** The key of a listed S3/WebDAV object decides the name of the local mirror file, and the listing comes from the remote server. Splitting it on `/` alone is not enough on Windows, where `\` is a separator too: a key like `a/..\..\evil` would place the mirrored bytes outside the mirror directory, and a `C:` prefix makes `Path::join` discard the directory entirely. `remote_key_basename` now keeps one safe segment and `write_local_copy` re-checks that the destination stays inside the mirror directory.
- **KDBX passwords never enter `config.json` or error strings.** Keep key material inside the session state; error messages must be generic on auth failure.
- **Bridge error envelopes never include decrypted plaintext.** `bridge/dispatch.rs` and `bridge/server.rs` return fixed Chinese error strings (e.g. `关联校验失败`); never format an error with a decrypted field or the bridge key. `eprintln!("bridge: {e}")` in `commands/config.rs::sync_bridge` only logs server lifecycle errors (bind/thread), which carry no secrets.
- **Associate approval must use a stable two-phase session lease.** Validate the key/verifier and capture `VaultSessions::active_id()` while holding the active `VaultSession` mutex, release it before the approval wait, then reacquire in the normal `active mutex -> registry` order and require the same id before registering the client. Dropping the lock around an unsplit `handle_request` can bind an approved browser key to whichever tab became active during the 120 s wait; retaining it stalls all vault commands.
- **Never use `WDA_MONITOR` (0x1) for the screen-capture guard.** `SetWindowDisplayAffinity(WDA_MONITOR)` renders the window as a solid **black box on the physical display** — after unlocking a vault the whole window appears black. Use `WDA_EXCLUDEFROMCAPTURE` (0x11, Windows 10 2004+) instead: the window stays fully visible while screenshots/recordings/sharing omit it (see `shield.rs`).
- **Keyfile bytes live in the session, never the frontend or config.** `open_vault`/`create_vault` take a user-picked path; the backend reads and holds the raw bytes for save and clears them on `close_vault`. A passwordless vault is valid only with a keyfile (KeePass-compatible).
- **The root group is virtual.** Frontend `VaultState.root` maps to the DB's root group; keep `children`/`entries` split consistent or save will be wrong.
- **UUIDs must be stable across the session.** Render KDBX uuid bytes as hex and reuse them as the frontend `uuid`; regenerating on each mutation breaks selection/editing.
- **Save must re-open with the stored key, not re-derive from a lost password.** Hold `DatabaseKey` or the password (and keyfile bytes) in the session for the duration; zeroize on close.
- **Browser demo behavior is not desktop evidence.** Do not check desktop KDBX TODOs from `npm run dev` screenshots or localStorage behavior.
- **The entry-list TOTP badge computes client-side** (`computeTotp` in `src/lib/utils/totp.ts`) so the list stays IPC-free, while the detail-panel `TotpWidget` uses the backend `totp_code` command. Keep both implementations in sync (same period/digits/SHA defaults, otpauth URI support); the badge is display/copy-only and never an authority.
- **Remote merge resolution depends on `location_changed` being stamped on every move.** `merge_databases` resolves a deletion-vs-edit conflict by comparing the bin object's `location_changed` (the deletion time) against the active object's latest `last_modification`/`location_changed`. If a move (delete-to-bin, restore, drag-to-group) forgets the stamp, the deletion looks like it happened "now" and wrongly wins or loses. Every move site in `entries.rs` therefore sets `times.location_changed` immediately after `move_to`. Also, `keepass::Times::new()` stamps `location_changed` with the real `now`; any entry created/added and then reasoned about by timestamp must have its times pinned to the synthetic timeline (see the merge tests' `pin_times`) or the real clock leaks into the comparison.
- **Pin `keepass` to `=0.13.22` in `Cargo.toml`; never relax it to a range.** keepass ≤0.13.22 constraints `aes = "0.9"`, which unifies with the project's own `aes = "0.9"` (used by the KeePassHttp/KeePassRPC bridge crypto). keepass 0.13.23+ widened the bound to `aes = "<0.9.3"`, which lets Cargo unify `keepass` onto `aes 0.8.4` — pulled in by `keyring` → `secret-service` (Linux keyring backend) even when the current build target is Windows — and that old aes implements the cipher-0.4-era `BlockCipherEncrypt`/`BlockCipherDecrypt` traits. Combined with keepass's own `cipher = "0.5"` (and `cbc 0.2`), its `crypt/ciphers.rs`/`kdf.rs` then fail to compile with E0277/E0599 ("trait bound `Aes256: BlockCipherEncrypt` is not satisfied", "multiple different versions of crate `crypto_common`"). This already bit CI once (fix `dcad578` reverted only the lockfile, leaving the manifest vulnerable); the manifest pin is the durable fix, and `cargo update` must not be run against `keepass`'s version without re-verifying this constraint.

## Settings / style

- **Frontend and backend config normalization must produce the same value.** In particular, named generator profiles trim/fill/deduplicate names and boundary-clamp lengths to 8–128 on both sides. A backend fallback-to-default rule that differs from the frontend clamp makes `set_config` visibly rewrite a just-entered setting and breaks round-trip idempotence.
- **Never re-define shared primitives in a panel.** Before adding CSS, grep `settings-shared.css` and `SettingsDialog.svelte` for the same primitive.
- **Do not use a parent scoped selector to style a child component.** Pass props/classes or move the rule into the shared stylesheet.
- **Segmented controls (theme/KDF/charset)** follow one pattern: bordered chip, `--settings-control-radius`, active = selection tint. Do not introduce a second segmented style.
- **Keep the settings sidebar width fixed (168px) on wide layouts.** At `max-width: 720px` it becomes the approved off-canvas drawer; preserve that full-width content fallback.

## Android / release

- **A SAF write is destructive: read before truncating, verify after writing.** Android's Storage Access Framework has no rename, so the document can only be rewritten in place and the write truncates the target first. A provider error halfway through then leaves an empty or half-written database — and on mobile that document is often the user's only copy. `vault/file_io.rs` therefore reads the current content first, writes, reads the stored bytes back and compares them, and rolls the previous content back on any failure (desktop writes are atomic through `util::atomic_write`, so this only concerns `content://` targets).
- **Never let a build job hold the release write token.** `tauri-action` builds _and_ publishes, so the write token (`GITHUB_TOKEN` in the step env, plus the persisted credential in `.git/config`) was reachable by every npm dependency, Gradle plugin and crate `build.rs`. The pipeline now builds read-only (`contents: read` + `persist-credentials: false`) and publishes from a separate job that only downloads artifacts and runs `gh release create --draft`.
- **The release signing key must never coexist with build-time code.** Decoding the Android keystore into the workspace (and exporting the keystore passwords into the `tauri android build` environment) puts the signing identity inside the trust domain of every npm dependency, Gradle plugin and crate `build.rs`. Build unsigned (the template's throwaway debug keystore, signingConfig deleted) and re-sign with `apksigner` only, with the keystore decoded into a private temp directory outside any checkout.
- **Stage the unsigned APKs before signing, and never copy from the Gradle output tree afterwards.** The staging step writes the exact asset paths the signer produces, so a later copy overwrites the signed APKs with their unsigned originals while SHA256SUMS and every intermediate `apksigner verify` still look green. v1.6.5 shipped completely unsigned APKs this way (no v1 META-INF files, no v2/v3 signing block) and Android rejected them at install with "解析软件包时出现问题 (packageinfo is null)".
- **Touch context menus must not trust `MouseEvent.clientX/clientY` alone.** Android WebView can deliver a native `contextmenu` at `(0, 0)` and may not preserve coordinates passed to a synthesized `MouseEvent`, which puts the menu in the viewport corner. Record the `pointerdown` point, pass it separately to the page-level menu state, and fall back to the row/header rect when an event has no usable coordinates.
- **One gesture may arm only one long press.** Pointer events bubble, and Svelte's delegated handlers run for _every_ element on the composed path, so a `pointerdown` on an entry row also reaches the list's blank-area handler. A component that keeps a single `pressTimer` slot loses the first registration: the second `startPress` overwrites the tracked timer and the orphaned timer survives `pointerup`, so a plain tap opens the context menu half a second later (reported as "安卓端点击一次弹出右键菜单"), and a long press on a row opens the blank-area menu instead of the row menu. Use the shared tracker (`src/lib/utils/long-press.ts`): it arms at most one press per gesture, lets the first (innermost) registration win, and swallows the trailing click of a fired long press exactly once.
- **`cfg(desktop)` is set by `tauri-build`, not Cargo's target resolution.** The build script emits `cargo:rustc-cfg=desktop` for desktop OSes, so `cfg(desktop)` works in source but is invisible to `[target.'cfg(...)'.dependencies]` in `Cargo.toml`. To keep a desktop-only crate out of the Android build, pin the explicit desktop OS set — `[target.'cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))'.dependencies]` (this is exactly Tauri's desktop set) — never `cfg(not(target_os = "android"))`, which still compiles for iOS.
- **Gating a module must cover every caller, not just the definition.** When `pub mod bridge` / `pub mod rpc` / `vault::hosts` become `#[cfg(desktop)]`, every non-test cross-platform reference (tray/hotkey/`on_window_event`, `generate_handler!` entries, `app.manage`, `sync_bridge`/`sync_rpc`, `persist_rpc_write` re-export) breaks on mobile with E0433/E0425. Grep the whole `src/` for the module path after gating; tests referencing the gated modules only compile on the desktop host (`cargo test` sets `desktop`), so they stay put.
- **`tauri::generate_handler!` accepts per-command attributes.** Entries can be annotated `#[cfg(desktop)]` directly in the invocation list (the proc macro parses outer attributes on each path); no wrapper macro needed to filter desktop-only commands.
- **A new desktop-only command must be registered gated, or the Android release build fails with E0433.** Putting `#[cfg(desktop)]` on the function (or its module) hides the symbol from mobile targets while the un-gated entry in lib.rs's `generate_handler!` still references it — the local Windows build compiles fine (`desktop` is set) and only the CI Android job explodes. When adding a command inside a desktop-gated module (`bridge`/`credential`/`qrcode`/`tcato`, …), always pair the registration line with `#[cfg(desktop)]`; scan by checking every registration whose previous line is not the attribute.

- **`#[cfg(mobile)]` code is invisible to the local desktop check, so it type-checks only in the CI Android job.** `cargo check`/`clippy` on Windows never compile the mobile branch; a wrong API shape ships green locally and fails only after a ~40-minute Android build. Two concrete traps hit v1.6.3: (1) `tauri_plugin_fs::OpenOptions::new()` returns an owned value whose builder methods (`read`/`write`/`truncate`) return `&mut Self`, while `Fs::open` takes `OpenOptions` **by value** �� bind the options to a `mut` local, mutate, then pass, never inline the chain; (2) `commands/vault.rs::close_all_vaults` is shared but calls desktop-only `autotype::cancel_replay()` �� calls, not just imports, must carry `#[cfg(desktop)]`. Keep new mobile-only API use in `vault/file_io.rs` and mirror its exact expression in a throwaway `examples/*.rs` desktop probe (same crate deps, same lock) when the NDK is unavailable.
- **Android document pickers: `ACTION_GET_CONTENT` grants are read-only and not persistable.** `tauri-plugin-dialog`'s `open()` still uses it, so keyfile picking is read-once and cannot be remembered across restarts. Vault open/create/save-as instead go through the local `tauri-plugin-saf` (`src-tauri/plugins/saf`): `ACTION_OPEN_DOCUMENT` / `ACTION_CREATE_DOCUMENT` request read+write, call `takePersistableUriPermission` (when the provider allows it), and return `OpenableColumns.DISPLAY_NAME`. Vault/keyfile reads still go through `vault/file_io.rs` (`tauri_plugin_fs::Fs::open` → ContentResolver); never reintroduce `std::fs::read`/`metadata` on a `content://` session path. `content://` paths may enter `recentFiles` on Android only because the SAF grant survives restarts; `recentFileNames` stores the provider display name since the URI has none. If the grant is revoked, reopening fails and the user must pick the file again. The SAF plugin must be a real plugin crate (path dependency with `links` + `android_path`, `permissions/default.toml`, capability `saf:default`): `src-tauri/gen` is generated and gitignored, so Kotlin placed there is lost on the next `tauri android init`.
- **reqwest 0.13's `rustls` feature selects an uninitialized Android platform verifier and panics after the first TLS handshake.** With no explicit roots, reqwest 0.13.5 installs `rustls-platform-verifier`; Android needs JNI plus a Kotlin component to initialize it, which Tauri does not provide. The panic (`Expect rustls-platform-verifier to be initialized`) happens on the client's event-loop thread, so the caller only sees `event_loop_panicked()` / `event loop thread panicked` (the remote list masks it as `远程列表任务异常`). Every `reqwest` client must go through `net::client_builder` / `net::blocking_client_builder`; on Android those set `tls_certs_only(webpki_root_certs)` so reqwest uses the webpki verifier and never constructs the platform verifier. Do not use `tls_certs_merge` on Android: with `tls_certs_only` false, reqwest tries `Verifier::new_with_extra_roots`, which is not implemented for Android and returns a builder error. Consequence: user-installed enterprise CAs are not trusted on Android.
- **`android-actions/setup-android` v4 defaults to `packages: tools platform-tools`, but the legacy `tools` package is gone from the hosted runner's SDK channel.** `sdkmanager` then exits 1 ("Failed to find package 'tools'") before any Gradle work, and every later Android step is skipped. Pass `with: packages: platform-tools`: the image already ships cmdline-tools/NDK/platform/build-tools, and accepting licenses is what Gradle needs to auto-install the compile SDK.
- **Tauri's Android subprocess exports `TARGET_AR`/`TARGET_CC`/`TARGET_CXX`, but not `TARGET_RANLIB`.** This only bit vendored OpenSSL (`openssl-src`): with `cc 1.4.2` + `openssl-src 300.6.1`, `llvm-ranlib` is used only when discoverable or explicitly configured, else the crate falls back to the removed `aarch64-linux-android-ranlib` name and `make install_dev` fails. **Moot as of the rust-s3 removal (task D)** — the Android build compiles no openssl/native-tls/openssl-src at all (reqwest is pure rustls), so no `TARGET_RANLIB` export is needed. Keep this note for history; re-enabling an openssl-based crate for Android would resurrect it.
- **A default Tauri universal Android build targets four ABIs and builds both APK + AAB.** SecPivot ships 64-bit split-per-ABI APKs only: install only `aarch64` + `x86_64` Rust targets and invoke `tauri android build --apk --ci --split-per-abi --target aarch64 --target x86_64`; verify and upload every `app/build/outputs/apk/*/release/*.apk`, never a hard-coded universal path and never `find '*.apk' | head -n 1`.
- **Per-ABI APK outputs sit under the cargo-mobile2 _arch flavor_, not an ABI-named directory.** With `--split-per-abi`, Tauri/cargo-mobile2 runs `assembleArm64Release`/`assembleX86_64Release` and writes `app/build/outputs/apk/<arch>/release/app-<arch>-release.apk` where `<arch>` is `arm64` or `x86_64` (`universal` when not split). Reading the ABI as `basename "$(dirname "$apk")"` therefore returns `release`, so every ABI stages to the same `SecPivot-<version>-android-release.apk`, the copies collide, and only the last one survives. v1.6.0 shipped an x86_64-only APK this way and an arm64 phone rejected it as “未适配最新的64位系统”. Take the flavor two levels up, map `arm64`→`arm64-v8a`, assert the packaged `lib/<abi>/` entry matches the flavor, and fail closed unless both `arm64-v8a` and `x86_64` assets exist.
- **Release jobs must fail closed on missing signing inputs or artifacts.** Missing Android secrets, keystore, signed APK, Windows exe, portable ZIP, draft release, or upload failure is a failed release. Logging "skipping" or "nothing to upload" turns a broken release into a green job and invalidates TODO evidence.
- **An optional job's artifact must not be required by a dependent publish job.** The `android` job can be skipped (forks without signing secrets, or `ANDROID_RELEASE_ENABLED=false`); when it is skipped it uploads no `android-release-apk`, so a `publish-android` that still runs downloads a nonexistent artifact, fails with `Unable to download artifact(s): Artifact not found`, and marks the whole run red even though the Windows draft release published fine. Gate the publish job on `needs.android.result == 'success'` (a skip then stays skipped), never on `success || skipped`.
- **`secrets` is not available in a job-level `if`, so secret presence cannot gate a job.** GitHub exposes only `github`/`needs`/`vars`/`inputs` there. Ship Android by default with a repository-scoped condition (`github.repository == '<owner>/<repo>' && vars.ANDROID_RELEASE_ENABLED != 'false'`): forks pruned of signing secrets then skip the job instead of going red, the canonical repo builds APKs by default, and a missing secret there still fails closed inside the signing step.
- **Parallel release builders must synchronize through job dependencies, not a bounded release poll.** The Windows extreme-LTO build may legitimately outlast the Android build. Preserve the verified APK as an Actions artifact, then let a job that `needs` both builders upload it after the Windows job has created and validated the draft release; a fixed 15-minute poll creates false failures on slow runners.
- **Do not build the extreme release profile twice, and do not chain the builders behind the test gate.** `verify` once ran `npm run verify` and then a full `cargo build --profile release` with the release overrides — the same fat-LTO/opt3/cgu1 compile the `build` job performs immediately afterwards. On a cold tag cache that duplicate alone cost 16-23 minutes (v1.6.1/v1.6.2 runs took 45-59 minutes end to end). Keep `verify` limited to `npm run verify`, let it run in parallel with `build`/`android` behind the cheap `validate` job, and enforce correctness at publication: `publish-android` requires `needs.verify.result == 'success'`, and a red run must never have its draft published.
- **Tag-triggered runs cannot reuse caches from other tags.** GitHub scopes Actions caches per ref: a cache written by `v1.6.0` is invisible to `v1.6.1`, and only default-branch (`main`) caches are restorable from a tag — and only when the key (job id, runner OS/arch, rust version, env hash, lock hash) matches. Do not plan release wall-clock around cache warmth: skip tag-scoped saves (`save-if: github.ref == 'refs/heads/main'`) and do not cache the multi-GB release `target` tree (`cache-targets: false`), because the post-job upload costs 1-2 minutes and competes with sccache for the 10 GB cache budget.
- **Windows build metadata comes from `bundle.publisher`, not Cargo `authors`, and the custom NSIS template must carry `CompanyName` itself.** `tauri-build` writes the exe's `CompanyName` from `tauri.conf.json` `bundle.publisher` (falling back to the second identifier segment) and `LegalCopyright` from `bundle.copyright`; `Cargo.toml` `authors` is never read for version resources. The NSIS template (`src-tauri/windows/installer.nsi`) reuses `{{manufacturer}}` (= publisher) for both the uninstall `Publisher` value and `${MANUKEY}`, but Tauri's default template only emits ProductName/FileDescription/LegalCopyright/FileVersion/ProductVersion — add `VIAddVersionKey "CompanyName" "${MANUFACTURER}"` to surface the builder in the installer's properties. Changing the publisher also moves `${MANUKEY}` (`Software\<publisher>\<product>`), which resets the saved install dir/language choice on upgrade; uninstall detection uses the publisher-independent `${UNINSTKEY}`, so upgrades still work.
- **Never interpolate release refs, versions, or branch names into a shell command.** Git permits branch names containing shell metacharacters such as `;`, `&`, and `$()`. Release/version/changelog scripts must use `execFileSync(command, args)` (plus `--end-of-options` before user-supplied revisions) so every ref remains one literal argument.
- **A failed Git query is not an empty changelog.** Invalid revisions and repository errors must terminate changelog generation with a non-zero exit; swallowing `git log`/`git tag` failures can let a release continue with stale release notes.
- **Release-note freshness must be proved by its canonical heading.** Searching all of `RELEASE.md` for `v<version>` accepts stale notes whenever the target version appears in prose or a link. Require the first heading to be exactly `# SecPivot Desktop v<version>` before committing or tagging.
- **Never rebase a release tag that is outside the current branch history.** `git rebase --onto <parent> <tag-commit>` treats an unrelated upstream as an empty exclusion and can replay the entire current branch before a force push. Regeneration must require the exact canonical release subject and prove the tag commit is an ancestor of `HEAD` first.
- **`env` is not available in `concurrency`; referencing it invalidates the whole workflow.** `release.yml` keyed `concurrency.group` on `${{ env.RELEASE_TAG }}`, but context availability allows only `github`/`inputs`/`vars` in `concurrency` (and `github`/`needs`/`strategy`/`matrix`/`inputs`/`vars` in `jobs.<id>.concurrency`). GitHub rejects the file with `Unrecognized named-value: 'env' …` and fails the run having started **zero jobs** — no jobs panel, no logs, nothing built (the v1.6.2 release run shipped no artifacts this way). Inline the expression (`github.ref_type == 'tag' && github.ref_name || format('v{0}', inputs.version)`) or key on `github.ref`; `env.*` stays fine inside `jobs.<id>.env` and steps.

## Remote (S3)

- **Backup templates are paths until validated.** A safe remote basename does
  not make an expanded backup template safe. Reject separators, drive/device
  forms and current-mirror aliases before creating directories or writing files.
  Retention must validate the timestamp and numeric collision suffix, skip
  directories/symlinks/current mirrors, and never treat arbitrary text as a
  timestamp wildcard. Constant-name templates cannot authorize deletion.

- **`Path::join`'s parent check alone does not reject `\`-containing names on Linux.** In `write_local_copy`, `dir.join("..\evil.kdbx")` has a parent on Windows but is a plain legal file name on Linux, so the `dest.parent() != Some(dir)` guard passed on Linux and the "rejects a name that would escape" test only held on Windows. The mirror name must be rejected explicitly when it contains `/`, `\` or `:` (all callers pass `remote_key_basename` output, which never does); when adding a path check, ask how the same input parses on a POSIX host before calling a Windows-only test green.
- **The S3 transport is hand-rolled SigV4 over blocking reqwest/rustls — no `rust-s3`, no native-tls/openssl.** `rust-s3 0.34` was removed because it hardwires the tokio + native-tls backend (→ openssl), forcing a vendored OpenSSL build for Android. `remote/s3.rs` implements exactly the four operations the app needs (`ListObjectsV2`, `GetObject`, `PutObject`, plus bucket create/delete for the live test) with AWS Signature V4 over the shared `reqwest::blocking` client; path-style URLs so MinIO works. Do not re-introduce `rust-s3`.
- **The S3 mock tests do not verify the SigV4 signature** — the mock only checks the request line (`list-type=2` / PUT / GET) and echoes canned XML/bytes. The signature math is exercised only by the live-server test (`s3_transport_round_trips_against_live_s3_server`), which skips itself when no S3 server listens on `127.0.0.1:9000`. Any change to `send()`/signing must re-run that live test on a real server (MinIO) for provider evidence; a green mock suite alone does not prove a valid signature.
- **SigV4 canonical pieces must match exactly what is sent.** The canonical request uses the same percent-encoding as the URL: spaces become `%20` (never `+`), path segments keep `/`, query values do not. `host`, `x-amz-content-sha256`, `x-amz-date` are the signed headers; the payload hash is `sha256_hex(body)`. A mismatch between the canonical form and the wire form yields `SignatureDoesNotMatch` (HTTP 403) with a working network.
- **Remote credential protection differs by platform.** Windows stores DPAPI ciphertext inline; desktop macOS/Linux stores OS-keyring references scoped to the data root and transport/profile. Mobile still uses legacy plaintext passthrough until a native secure store is wired. Legacy plaintext loads for migration. Never log credentials or echo them through transport or parser errors; Windows tests do not prove native mobile/keyring behavior.
- **Live S3 evidence exists only when a real server is running (MinIO), rustfs cannot serve on Windows.** The transport is exercised both by the local mock HTTP S3 server (`remote::tests::s3_transport_round_trips_against_local_mock`) and by a live end-to-end test against a real server: `remote::tests::s3_transport_round_trips_against_live_s3_server` (bucket create → put → list → get → delete object → delete bucket; verified against MinIO `RELEASE.2025-09-07T16-13-09Z` at `B:\Program\s3\minio`, endpoint `http://127.0.0.1:9000`, `rustfsadmin`/`rustfsadmin`, path-style; the run was observed on MinIO disk as a `secpivot-live-<pid>` bucket dir that appeared and was removed). The original local server, **rustfs 1.0.0-beta.12 (`B:\Program\s3\rustfs`), never reaches storage readiness on Windows**: its storage layer writes a format file and immediately fails to reload it with `Io error: os error 32` (Windows sharing violation — reproduced live with 1 and 4 volumes, fresh dirs, `RUSTFS_UNSAFE_BYPASS_DISK_CHECK=true`, and on both B:\ and C:\; no external locker exists — a Node write-then-read probe in the same dir shows 0 violations), so it re-writes a fresh format with a new pool UUID every retry and dies with `store init failed to load formats after 10 retries`, leaving `/minio/health/cluster` at `storage_quorum` unready. Use MinIO (or any S3-compatible server) for live verification; keep the `--nocapture` + on-disk bucket-dir check as proof the live test really ran instead of skipping. (After the rust-s3 removal, the same live test now runs against the hand-rolled SigV4 transport; re-verify it on MinIO before trusting provider signatures.)
- **`S3Storage` has no request timeout beyond the pinned `list_timeout`/`io_timeout`.** Each reqwest call is bounded by `.timeout()` (30 s list / 120 s I/O); the shared blocking client pins a 15 s connect timeout. Never remove those bounds — a server that accepts then stays silent must fail with "超时" instead of hanging the remote UI.
- **Never call `Runtime::block_on` on an async runtime worker.** Tauri `async fn` commands run on tokio worker threads; `S3Storage`'s sync methods are blocking reqwest calls that must run off the async runtime — calling them directly from a command future would block a worker thread (and the shared client's `wait::enter` panics when built inside one). Commands hop to the blocking pool first (`spawn_blocking`); this is enforced by `list_objects_async`. Regression tests: `s3_list_objects_async_works_from_runtime_worker_thread` / `webdav_list_objects_async_works_from_runtime_worker_thread`.
  - **Worse when the panic unwinds through a held `MutexGuard<VaultSession>`: the mutex is poisoned** and every later command fails with "数据库锁已损坏" until restart. `download_favicons` did exactly this on remote vaults (`session.save()` under the lock at the end of an async command → remote `put` → `block_on` panic), reported as "图标下载失败：数据库锁已损坏". Any save inside an async command must use the `prepare_save` → `spawn_blocking(persist_save)` → `complete_save` split that `save_vault` uses; never call `session.save()`/`refresh_remote()` from an async command body.
- **There is exactly one shared reqwest blocking client per process** (`shared_blocking_client` in `remote/mod.rs`, used by both S3 and WebDAV). It owns a tokio runtime that must never be torn down from an async context; keeping the original alive forever means per-storage clones never drop it.

## Regression checklist

Run `npm run regression`: it executes `npm run verify` first, then prints
every `(manual)` item below for the operator to walk through. Keep this list
as the single source of truth — the script parses this section, so edit the
list here, not in the script.

### Automated (covered by `npm run verify`)

- [ ] (auto) Entry-list keyboard navigation skips separators and clamps page steps — `tests/entry-nav.test.mjs`
- [ ] (auto) Group-separator rows, labels, and flat fallbacks — `tests/display-rows.test.mjs`
- [ ] (auto) Virtual-window range math, clamps, and overscan — `tests/virtual-list.test.mjs`
- [ ] (auto) EntryTable prop contract (`entryRowHeight`, no `compact`, shared `DisplayRow`) — `tests/entry-table-contract.test.mjs`
- [ ] (auto) HIBP dialog states, never clean-after-cancel — `tests/hibp.test.mjs`
- [ ] (auto) HIBP/favicons cancel flag, reset, waiter wake, mid-flight abort — `src-tauri/src/commands/tests.rs`
- [ ] (auto) TCATO rejects recycle-bin entries — `src-tauri/src/vault/tests.rs`
- [ ] (auto) Advanced-search predicate isolation and composition — `tests/entry-search.test.mjs`
- [ ] (auto) Shortcut matching and dispatch — `tests/keyboard.test.mjs`
- [ ] (auto) Session/view-epoch gating for stale async completions — `tests/session-state.test.mjs`
- [ ] (auto) Context-menu builders and component contracts — `tests/menu-items.test.mjs`, `tests/component-contracts.test.mjs`
- [ ] (auto) Touch long-press owns one press per gesture (a tap never opens the menu) — `tests/long-press.test.mjs`
- [ ] (auto) Settings round-trip and normalization parity (TS + Rust) — `tests/settings-persistence.test.mjs`, `src-tauri/src/config/tests.rs`
- [ ] (auto) Rust vault engine: CRUD, sessions, merge, attachments, bridge/RPC — `cargo test` (see `src-tauri/src/vault/tests.rs`)

### Manual (no automated coverage; verify by hand)

- [ ] (manual) Rendered dark / light / custom theme check on the touched surface
- [ ] (manual) Narrow-window check at 720px (and 420px for toolbar changes)
- [ ] (manual) Lock flows: explicit lock, idle timeout, focus-loss, lock-after-action, clipboard cleared
- [ ] (manual) Real-window TCATO: reopen keeps target focus, inject lands in the target app
- [ ] (manual) HIBP cancel on a large vault: partial findings labeled, no false-clean message
- [ ] (manual) Live S3 round-trip on MinIO when the transport or signing changed (mock-only green is not provider evidence)
- [ ] (manual) Screen-capture guard on a real screen when the shield path changed (never `WDA_MONITOR`)
- [ ] (manual) Draft-release artifact check after tagging: NSIS installer, portable ZIP, per-ABI APKs all present

## KeePassRPC write path (keepass crate)

- **Group/entry lookups must be downward-only recursion.** `GroupRef` borrows the `Database`, so walking `parent()` chains back toward the root produces E0597/E0515 lifetime errors. Find groups/entries by descending the tree (see `find_rpc_group_id` / `find_rpc_entry_urls` in `vault.rs`); the root group itself is reachable via `db.root()` / `root_mut()`.
- **`Database::entry_mut(id)` / `group_mut(id)` are flat lookups** — they resolve any group id at any depth, so no recursive walk is needed for the write itself, only for the read-side checks (recycle-bin containment etc.).
- **History snapshots come from `EntryTrack`, not manual clones.** `entry.edit_tracking(|tracked| { let mut e = tracked.as_mut(); /* edits */ })` snapshots the pre-edit entry into `entry.history` on drop (the plugin's `CreateBackup` equivalent). The historical clone strips its own history, so nested edits do not grow history exponentially. Do not hand-roll a clone-and-insert approach.
- **Do not delete stale custom fields on `UpdateLogin`.** The plugin's update path overwrites fields but never removes custom fields the extension no longer sends; otherwise app-managed fields would be destroyed (SecPivot mirrors that, as documented in `data-contracts.md`).
