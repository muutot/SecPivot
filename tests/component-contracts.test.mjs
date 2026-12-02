import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { register } from "node:module";
import test from "node:test";

register("./helpers/lib-alias-loader.mjs", import.meta.url);

function topLevelFunction(source, name) {
  const startPattern = new RegExp(`^  (?:async )?function ${name}\\(`, "m");
  const start = source.search(startPattern);
  if (start === -1) return null;
  const tail = source.slice(start);
  const next = tail.slice(1).search(/^  (?:async )?function \w+\(/m);
  return next === -1 ? tail : tail.slice(0, next + 1);
}

test("nested group nodes forward every metadata action", async () => {
  const source = await readFile(
    new URL("../src/lib/components/GroupNode.svelte", import.meta.url),
    "utf8",
  );
  const recursiveBlock = source.match(
    /\{#each [^\n]+ as child \(child\.uuid\)\}([\s\S]*?)\{\/each\}/,
  );

  assert.ok(recursiveBlock, "recursive GroupNode block must exist");
  assert.match(recursiveBlock[1], /\{onmeta\}/);
});

test("browser write event stays aligned across backend and page listener", async () => {
  const [vaultSource, pageSource] = await Promise.all([
    readFile(new URL("../src-tauri/src/vault/mod.rs", import.meta.url), "utf8"),
    readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8"),
  ]);
  const event = vaultSource.match(/BROWSER_VAULT_CHANGED_EVENT:\s*&str\s*=\s*"([^"]+)"/);

  assert.ok(event, "backend browser-write event constant must exist");
  assert.match(pageSource, new RegExp(`listen\\("${event[1]}"`));
});

test("global auto-type emits picker events after releasing the vault lock", async () => {
  const source = await readFile(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const lockedPreparation = source.match(/let action = \{([\s\S]*?)\n    \};/);
  const unlockedDispatch = source.match(/match action \{([\s\S]*?)\r?\n    \}\r?\n\}/);

  assert.ok(lockedPreparation, "global hotkey locked preparation must exist");
  assert.match(lockedPreparation[1], /session\.lock\(\)/);
  assert.doesNotMatch(lockedPreparation[1], /app\.emit|get_webview_window/);
  assert.ok(unlockedDispatch, "global hotkey unlocked dispatch must exist");
  assert.match(unlockedDispatch[1], /app\.emit\("autotype-pick-request"/);
  assert.match(unlockedDispatch[1], /get_webview_window\("main"\)/);
});

test("entry detail invalidates detached secret-copy consumers", async () => {
  const source = await readFile(
    new URL("../src/lib/components/EntryDetail.svelte", import.meta.url),
    "utf8",
  );
  const destroyBlock = source.match(/onDestroy\(\(\) => \{([\s\S]*?)\n  \}\);/);
  const guardedConsumers = source.match(/consumeCurrentView\(\s*detailView,\s*view,/g);

  assert.ok(destroyBlock, "EntryDetail must clean up when detached");
  assert.match(destroyBlock[1], /detailView\.activate\(null\)/);
  assert.match(destroyBlock[1], /clearTimeout\(notesSaveTimer\)/);
  assert.equal(guardedConsumers?.length, 3);
  assert.match(source, /ensurePassword\(view\)/);
  assert.match(source, /ensureCustomField\(name, view\)/);
  const copyBlock = topLevelFunction(source, "handleCopy");
  assert.match(copyBlock, /consumeCurrentView\(\s*detailView,\s*view,/);
  assert.match(
    copyBlock,
    /vault\.callInSession\(sessionId, \(\) => vault\.getEntryUsername\(uuid\)\)/,
  );
  assert.match(copyBlock, /\(resolved\) => copyValue\(resolved, true\)/);
});

test("entry attachment save rejects stale native-picker results", async () => {
  const source = await readFile(
    new URL("../src/lib/components/EntryDetail.svelte", import.meta.url),
    "utf8",
  );
  const saveBlock = source.match(
    /async function saveAttachment\(name: string\): Promise<void> \{([\s\S]*?)\n  \}/,
  );

  assert.ok(saveBlock, "EntryDetail saveAttachment must exist");
  assert.match(saveBlock[1], /awaitCurrentView\(detailView, view, \(\) =>\s*pickSaveFile/);
  assert.match(saveBlock[1], /if \(!picked\.current \|\| !picked\.value\) return/);
  assert.match(saveBlock[1], /const dest = picked\.value/);
  assert.match(saveBlock[1], /vault\.saveAttachment\(uuid, name, dest\)/);
});

test("TCATO open attempts release only their own focus-lock lease", async () => {
  const source = await readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
  const openBlock = source.match(
    /async function openTcatoOverlay\(entry: VaultEntry\): Promise<void> \{([\s\S]*?)\n  \}/,
  );

  assert.ok(openBlock, "openTcatoOverlay must exist");
  assert.match(openBlock[1], /const focusLockLease = beginTcatoOverlayOpen\(\)/);
  assert.match(openBlock[1], /const view = sessionView\.capture\(\)/);
  assert.match(openBlock[1], /const operation = tcatoOperations\.begin\(\)/);
  assert.match(openBlock[1], /focusLockLease\.confirm\(\)/);
  assert.match(
    openBlock[1],
    /sessionView\.isCurrent\(view\) && tcatoOperations\.isCurrent\(operation\)/,
  );
  assert.match(openBlock[1], /finally \{\s*focusLockLease\.release\(\)/);
  assert.doesNotMatch(openBlock[1], /setTcatoOverlayOpen\(/);
});

test("page mutations gate completion UI by the originating view epoch", async () => {
  const [source, groupFlows] = await Promise.all([
    readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8"),
    readFile(new URL("../src/lib/services/group-flows.ts", import.meta.url), "utf8"),
  ]);
  // Actions whose completion gating stays inline in the page.
  const asyncActions = [
    "toggleFavorite",
    "handleClearHistory",
    "restoreEntry",
    "copyEntryValue",
    "runAutoType",
  ];
  const confirmedActions = ["askDeleteEntry", "askDeleteEntries"];
  // Actions delegated to group-flows.ts: the page must capture a view and
  // delegate; the service file carries the actual isCurrent gating.
  const delegated = [
    { page: "renameGroup", flow: "renameGroupFlow" },
    { page: "restoreGroup", flow: "restoreGroupFlow" },
    { page: "moveEntriesTo", flow: "moveEntriesFlow" },
    { page: "toggleGroupExpanded", flow: "setGroupExpandedFlow" },
    { page: "toggleGroupsExpanded", flow: "setGroupsExpandedFlow" },
    { page: "confirmCreateGroup", flow: "createGroupFlow" },
    { page: "confirmChangeGroupIcon", flow: "changeGroupIconFlow" },
    { page: "askDeleteGroup", flow: "confirmDeleteGroupFlow" },
    { page: "askEmptyRecycleBin", flow: "confirmEmptyRecycleBinFlow" },
  ];

  for (const name of asyncActions) {
    const block = topLevelFunction(source, name);
    assert.ok(block, `${name} must exist`);
    assert.match(block, /const view = sessionView\.capture\(\)/, `${name} must capture a view`);
    assert.match(block, /sessionView\.isCurrent\(view\)/, `${name} must gate completion`);
    assert.doesNotMatch(block, /vault\.getActiveSessionId\(\)/);
  }

  for (const name of confirmedActions) {
    const block = topLevelFunction(source, name);
    assert.ok(block, `${name} must exist`);
    assert.match(block, /const view = sessionView\.capture\(\)/, `${name} must capture a view`);
    assert.match(
      block,
      /onconfirm: async \(\) => \{\s*if \(!sessionView\.isCurrent\(view\)\) return/,
    );
    assert.doesNotMatch(block, /vault\.getActiveSessionId\(\)/);
  }

  for (const { page, flow } of delegated) {
    const block = topLevelFunction(source, page);
    assert.ok(block, `${page} must exist`);
    if (page === "confirmChangeGroupIcon") {
      assert.match(block, /groupIconTargetCurrent\(draft\)/);
      assert.match(block, /view: draft\.view/);
      assert.match(block, /sessionId: draft\.view\.sessionId/);
      assert.match(block, /stillTarget: \(\) => groupIconOwnerCurrent\(draft\)/);
      assert.match(block, /whenCurrent: \(\) => groupIconTargetCurrent\(draft\)/);
    } else {
      assert.match(block, /sessionView\.capture\(\)/, `${page} must capture a view`);
    }
    assert.match(block, new RegExp(flow), `${page} must delegate to ${flow}`);
    const flowBodyStart = groupFlows.indexOf(`export function ${flow}`);
    const flowBodyAlt = groupFlows.indexOf(`export async function ${flow}`);
    const start = Math.max(flowBodyStart, flowBodyAlt);
    assert.ok(start !== -1, `${flow} must exist in group-flows.ts`);
    const nextExport = groupFlows.indexOf("export ", start + 10);
    const body = groupFlows.slice(start, nextExport === -1 ? undefined : nextExport);
    assert.match(body, /isCurrent\(view\)/, `${flow} must gate completion by view staleness`);
    assert.doesNotMatch(body, /getActiveSessionId/);
  }
});

test("group metadata waits for the parent save before closing", async () => {
  const dialog = await readFile(
    new URL("../src/lib/components/GroupMetaDialog.svelte", import.meta.url),
    "utf8",
  );
  const [page, groupFlows] = await Promise.all([
    readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8"),
    readFile(new URL("../src/lib/services/group-flows.ts", import.meta.url), "utf8"),
  ]);
  const saveBlock = topLevelFunction(page, "saveGroupMeta");
  const flowStart = groupFlows.indexOf("export async function saveGroupMetaFlow");

  assert.match(dialog, /onsaved: \([^]*?\) => Promise<boolean>/);
  assert.match(dialog, /const current = await onsaved\(/);
  assert.match(dialog, /if \(current\) onclose\(\)/);
  assert.match(dialog, /closeOnEscape=\{!saving\}/);
  assert.match(dialog, /onclick=\{onclose\} disabled=\{saving\}/);
  // The page wrapper keeps the target-uuid guard; the flow gates on it after
  // the write so a re-targeted or stale dialog reports "not saved".
  assert.ok(saveBlock, "saveGroupMeta must exist");
  assert.match(saveBlock, /Promise<boolean>/);
  assert.match(saveBlock, /stillTarget: \(\) => groupMetaUuid === targetUuid/);
  const flowBody = groupFlows.slice(flowStart, groupFlows.indexOf("export ", flowStart + 10));
  assert.match(flowBody, /stillTarget\(\)/);
  assert.match(page, /onsaved=\{saveGroupMeta\}/);
});

test("group auto-type rejects detached or replaced dialog completions", async () => {
  const dialog = await readFile(
    new URL("../src/lib/components/GroupAutoTypeDialog.svelte", import.meta.url),
    "utf8",
  );
  const saveBlock = dialog.match(/async function save\(\): Promise<void> \{([\s\S]*?)\n  \}/);

  assert.match(dialog, /const dialogView = new KeyedViewGuard\(\)/);
  assert.match(dialog, /sessionResourceKey\(sessionId, group\.uuid\)/);
  assert.match(dialog, /onDestroy\(\(\) => dialogView\.activate\(null\)\)/);
  assert.match(dialog, /closeOnEscape=\{!saving\}/);
  assert.ok(saveBlock, "GroupAutoTypeDialog save must exist");
  assert.match(saveBlock[1], /const view = dialogView\.capture\(\)/);
  assert.match(saveBlock[1], /if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.match(saveBlock[1], /if \(dialogView\.isCurrent\(view\)\) error =/);
  assert.match(saveBlock[1], /if \(dialogView\.isCurrent\(view\)\) saving = false/);
  assert.doesNotMatch(saveBlock[1], /vault\.getActiveSessionId\(\)/);
});

test("database metadata rejects detached dialog completions", async () => {
  const dialog = await readFile(
    new URL("../src/lib/components/DbMetaDialog.svelte", import.meta.url),
    "utf8",
  );
  const saveBlock = dialog.match(/async function save\(\): Promise<void> \{([\s\S]*?)\n  \}/);

  assert.match(dialog, /sessionResourceKey\(sessionId, "database-meta"\)/);
  assert.match(dialog, /onDestroy\(\(\) => dialogView\.activate\(null\)\)/);
  assert.match(dialog, /showClose=\{!saving\}/);
  assert.match(dialog, /closeOnEscape=\{!saving\}/);
  assert.ok(saveBlock, "DbMetaDialog save must exist");
  assert.match(saveBlock[1], /const view = dialogView\.capture\(\)/);
  assert.match(saveBlock[1], /if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.match(saveBlock[1], /if \(dialogView\.isCurrent\(view\)\) error =/);
  assert.match(saveBlock[1], /if \(dialogView\.isCurrent\(view\)\) saving = false/);
  assert.doesNotMatch(saveBlock[1], /vault\.getActiveSessionId\(\)/);
});

test("database settings reject detached load and save completions", async () => {
  const dialog = await readFile(
    new URL("../src/lib/components/DatabaseSettingsDialog.svelte", import.meta.url),
    "utf8",
  );
  const saveBlock = dialog.match(/async function save\(\): Promise<void> \{([\s\S]*?)\n  \}/);

  assert.match(dialog, /sessionResourceKey\(sessionId, "database-settings"\)/);
  assert.match(dialog, /onDestroy\(\(\) => dialogView\.activate\(null\)\)/);
  assert.match(dialog, /const view = dialogView\.capture\(\)/);
  assert.match(dialog, /\.then\(\(value\) => \{\s*if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.match(dialog, /if \(dialogView\.isCurrent\(view\)\) loading = false/);
  assert.match(dialog, /closeOnEscape=\{!saving\}/);
  assert.match(dialog, /let cipher = \$state<WritableDatabaseCipher \| null>\(null\)/);
  assert.match(dialog, /value\.cipher === "Twofish" \? null : value\.cipher/);
  assert.match(dialog, /value=\{cipher \?\? "keep"\}/);
  assert.match(dialog, /cipher = value === "keep" \? null : value/);
  assert.match(dialog, /\["Aes256", "ChaCha20"\] as const/);
  assert.match(
    dialog,
    /if \(cipher !== null && cipher !== settings\.cipher\) patch\.cipher = cipher/,
  );
  assert.doesNotMatch(dialog, /\["Aes256", "Twofish", "ChaCha20"\] as const/);
  assert.ok(saveBlock, "DatabaseSettingsDialog save must exist");
  assert.match(saveBlock[1], /const view = dialogView\.capture\(\)/);
  assert.match(saveBlock[1], /if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.match(saveBlock[1], /if \(dialogView\.isCurrent\(view\)\) error =/);
  assert.match(saveBlock[1], /if \(dialogView\.isCurrent\(view\)\) saving = false/);
  assert.doesNotMatch(dialog, /vault\.getActiveSessionId\(\) !== sessionId/);
  assert.doesNotMatch(dialog, /vault\.getActiveSessionId\(\) === sessionId/);
});

test("attachment preview binds every async path to its resource view", async () => {
  const dialog = await readFile(
    new URL("../src/lib/components/AttachmentPreviewDialog.svelte", import.meta.url),
    "utf8",
  );
  const saveBlock = dialog.match(/async function saveToDisk\(\): Promise<void> \{([\s\S]*?)\n  \}/);
  const openBlock = dialog.match(
    /async function openExternal\(\): Promise<void> \{([\s\S]*?)\n  \}/,
  );
  const importBlock = dialog.match(
    /async function importChanges\(\): Promise<void> \{([\s\S]*?)\n  \}/,
  );

  assert.match(dialog, /sessionResourceKey\(sessionId, `\$\{uuid\}\\0\$\{name\}`\)/);
  assert.match(dialog, /dialogView\.activate\(null\)/);
  assert.match(dialog, /if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.match(dialog, /if \(dialogView\.isCurrent\(view\)\) loading = false/);
  assert.match(dialog, /closeOnEscape=\{!importing\}/);
  assert.ok(saveBlock, "AttachmentPreviewDialog saveToDisk must exist");
  assert.match(saveBlock[1], /awaitCurrentView\(dialogView, view, \(\) =>\s*pickSaveFile/);
  assert.match(saveBlock[1], /if \(!picked\.current \|\| !picked\.value\) return/);
  assert.match(saveBlock[1], /if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.ok(openBlock, "AttachmentPreviewDialog openExternal must exist");
  assert.match(openBlock[1], /if \(!dialogView\.isCurrent\(view\)\)/);
  assert.match(openBlock[1], /vault\.cleanupAttachmentTemp\(ref\.token\)/);
  assert.ok(importBlock, "AttachmentPreviewDialog importChanges must exist");
  assert.match(importBlock[1], /if \(!dialogView\.isCurrent\(view\)\) return/);
  assert.doesNotMatch(dialog, /vault\.getActiveSessionId\(\) !== sessionId/);
});

test("attachment temp cleanup forgets tokens only after backend success", async () => {
  const source = await readFile(new URL("../src/lib/services/vault.ts", import.meta.url), "utf8");
  const cleanupMethod = source.match(
    /async cleanupAttachmentTemp\(token: string\): Promise<void> \{([\s\S]*?)\n  \},/,
  );
  const cleanupSession = source.match(
    /async function discardTempAttachmentsForSession\([\s\S]*?\n\}/,
  );
  const closeTab = source.match(
    /async closeTab\(sessionId: string\): Promise<void> \{([\s\S]*?)\n  \},/,
  );

  assert.ok(cleanupMethod, "cleanupAttachmentTemp must exist");
  assert.match(
    cleanupMethod[1],
    /await backendInvoke\("cleanup_attachment_temp", \{ token \}\);\s*tempAttachmentTokens\.delete\(token\)/,
  );
  assert.doesNotMatch(cleanupMethod[1], /^\s*tempAttachmentTokens\.delete\(token\)/);
  assert.ok(cleanupSession, "session cleanup helper must exist");
  assert.match(cleanupSession[0], /catch \{\s*\/\/ Keep the token/);
  assert.ok(closeTab, "closeTab must exist");
  assert.match(closeTab[1], /await discardTempAttachmentsForSession\(sessionId\)/);
});

test("remaining async dialogs reset or unmount with their owning view", async () => {
  const page = await readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
  const detail = await readFile(
    new URL("../src/lib/components/EntryDetail.svelte", import.meta.url),
    "utf8",
  );
  const sessionSwitch = page.match(
    /const unsubActive = vault\.activeId\.subscribe\(\(value\) => \{([\s\S]*?)\n    \}\);/,
  );
  const detailReset = [...detail.matchAll(/\$effect\(\(\) => \{([\s\S]*?)\n  \}\);/g)]
    .map((m) => m[1])
    .find((body) => body.includes("passwordLoading"));

  assert.ok(sessionSwitch, "page active-session reset must exist");
  for (const state of ["similarOpen", "expiredOpen", "hibpOpen"]) {
    assert.match(sessionSwitch[1], new RegExp(`${state} = false`));
  }

  assert.ok(detailReset, "EntryDetail resource reset effect must exist");
  for (const state of [
    "passwordLoading",
    "customFieldLoading",
    "historyLoading",
    "storageLoading",
    "viewingVersion",
    "previewAttachmentName",
    "attachmentDragActive",
  ]) {
    assert.match(detailReset, new RegExp(`${state} = (?:false|\\{\\}|null)`));
  }
});

test("detail-pane drag-and-drop attachment add stays IPC-aligned", async () => {
  const [detail, service, lib, session] = await Promise.all([
    readFile(new URL("../src/lib/components/EntryDetail.svelte", import.meta.url), "utf8"),
    readFile(new URL("../src/lib/services/vault.ts", import.meta.url), "utf8"),
    readFile(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8"),
    readFile(new URL("../src-tauri/src/vault/entries.rs", import.meta.url), "utf8"),
  ]);

  // EntryDetail dropzone calls the service method in the captured session.
  const dropzone = detail.match(
    /class="attachment-dropzone"[\s\S]*?ondrop=\{handleAttachmentDrop\}/,
  );
  assert.ok(dropzone, "attachment dropzone must be wired");
  assert.match(
    detail,
    /vault\.callInSession\(sessionId, \(\) => vault\.addAttachments\(uuid, attachments\)\)/,
  );

  // The service method invokes the backend command by its exact name.
  const method = service.match(
    /async addAttachments\(uuid: string, attachments: AttachmentInput\[\]\): Promise<VaultState> \{([\s\S]*?)\n  \},/,
  );
  assert.ok(method, "vault.addAttachments must exist");
  assert.match(method[1], /invokeSessionState\("add_attachments", \{ uuid, attachments \}\)/);

  // The command is registered and its session method records history.
  assert.match(lib, /commands::add_attachments/);
  assert.match(
    session,
    /pub fn add_attachments\([\s\S]*?&mut self,[\s\S]*?uuid: &str,[\s\S]*?attachments: &\[AttachmentInput\],[\s\S]*?\)/,
  );
  assert.match(session, /track_changes\(\)/);
});

test("toolbar blank space drags the window without hijacking its controls", async () => {
  // Tauri >= 2.6: a bare `data-tauri-drag-region` only accepts direct clicks on
  // the element itself, so the toolbar's three full-width group wrappers left
  // every gap non-draggable. `deep` extends the region to non-interactive
  // descendants; the hit-test walk still stops at clickable elements, so the
  // buttons and the search input must NOT carry the attribute themselves.
  const toolbar = await readFile(
    new URL("../src/lib/components/AppToolbar.svelte", import.meta.url),
    "utf8",
  );
  const root = toolbar.match(/<div class="toolbar"[^>]*>/);

  assert.ok(root, "toolbar root element must exist");
  assert.match(root[0], /data-tauri-drag-region="deep"/);
  assert.doesNotMatch(root[0], /data-tauri-drag-region(?![-=\w])/);

  const marked = [...toolbar.matchAll(/<[a-z]+[^>]*data-tauri-drag-region[^>]*>/g)];
  assert.equal(marked.length, 1, "only the toolbar root may be a drag region");
  assert.ok(
    !/<input[^>]*data-tauri-drag-region/.test(toolbar),
    "search input must stay draggable-free",
  );
  assert.ok(
    !/<button[^>]*data-tauri-drag-region/.test(toolbar),
    "toolbar buttons must stay drag-free",
  );
});

test("full-surface containers keep the self-only drag region", async () => {
  // These elements are completely covered by interactive content (entry list,
  // settings body). Marking them `deep` would turn the whole window into a
  // drag surface and break selection, text selection, and panel interaction.
  const [page, settings] = await Promise.all([
    readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8"),
    readFile(new URL("../src/lib/components/SettingsDialog.svelte", import.meta.url), "utf8"),
  ]);

  for (const [name, source] of [
    ["main content", page],
    ["settings content", settings],
  ]) {
    assert.ok(source.includes("data-tauri-drag-region>"), `${name} keeps a bare drag region`);
  }
  assert.doesNotMatch(page, /class="main-content"[\s\S]{0,200}data-tauri-drag-region="deep"/);
  assert.doesNotMatch(settings, /id="settings-content"[\s\S]{0,200}data-tauri-drag-region="deep"/);
});

test("remote-conflict sentinel stays byte-identical across backend and frontend", async () => {
  const [remote, page] = await Promise.all([
    readFile(new URL("../src-tauri/src/remote/mod.rs", import.meta.url), "utf8"),
    readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8"),
  ]);

  // The marker constant lives in the remote module (conditional-write
  // conflicts share it); both sources spell the newline as the two characters
  // `\` + `n`, so comparisons operate on the escaped form; the branch prefix
  // compares with that escape stripped.
  const marker = remote.match(/REMOTE_CONFLICT_MARKER:\s*&str\s*=\s*"([^"]+)"/);
  assert.ok(marker, "backend REMOTE_CONFLICT_MARKER constant must exist");
  const sentinel = marker[1];

  // The page must branch on the exact sentinel and strip exactly it; a
  // reworded message here would silently disable remote conflict detection.
  const branch = page.match(/message\.startsWith\("([^"]+)"\)/);
  assert.ok(branch, "frontend must branch on a literal sentinel prefix");
  assert.equal(`${branch[1]}\\n`, sentinel, "branch prefix must equal the backend marker");

  const strip = page.match(/\.replace\("([^"]+)", ""\)/);
  assert.ok(strip, "frontend must strip the literal sentinel");
  assert.equal(strip[1], sentinel, "strip target must be byte-identical to the backend marker");
});

test("totp editor actions never create a fixed-position containing block", async () => {
  const source = await readFile(
    new URL("../src/lib/components/EntryEditorDialog.svelte", import.meta.url),
    "utf8",
  );
  const block = source.match(/\.totp-input-actions \{([\s\S]*?)\n  \}/);

  assert.ok(block, ".totp-input-actions rule must exist");
  // transform/filter/perspective/contain make this span the containing block
  // for TotpQrButtons' fullscreen capture overlay and picker modal, shrinking
  // them to the ~50px wrapper (reported as QR region select being unusable).
  assert.doesNotMatch(block[1], /transform|filter|perspective|contain|will-change/);
  assert.match(block[1], /top: calc\(50% - 12px\)/);
});

test("large entries dialog mirrors KeePass Find Large Entries semantics", async () => {
  const source = await readFile(
    new URL("../src/lib/components/LargeEntriesDialog.svelte", import.meta.url),
    "utf8",
  );

  // Sort by raw bytes descending (the official command lists largest first);
  // display formatting (formatKeePassSize) stays out of the comparison.
  assert.match(source, /\.sort\(\(a, b\) => \(b\.size \?\? 0\) - \(a\.size \?\? 0\)\)/);
  // Minimum-size filter is KB-based and optional (0/empty shows everything).
  assert.match(source, /min \* 1024/);
  // Renders sizes with the shared KeePass-compatible formatter, never raw bytes.
  assert.match(source, /formatKeePassSize/);
});

test("new-entry default expiry is normalized and prefilled in the editor", async () => {
  const { normalizeSettings, DEFAULT_SECURITY_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const { toDateTimeInput } = await import("../src/lib/utils/date.ts");
  const editor = await readFile(
    new URL("../src/lib/components/EntryEditorDialog.svelte", import.meta.url),
    "utf8",
  );

  assert.equal(DEFAULT_SECURITY_SETTINGS.defaultExpireDays, 0, "0 = never, KeePass default");
  // Normalization clamps to 0..3650 and falls back to 0 for malformed values.
  const settings = normalizeSettings({
    security: { defaultExpireDays: 30 },
  });
  assert.equal(settings.security.defaultExpireDays, 30);
  assert.equal(
    normalizeSettings({ security: { defaultExpireDays: -1 } }).security.defaultExpireDays,
    0,
  );
  assert.equal(
    normalizeSettings({ security: { defaultExpireDays: 99999 } }).security.defaultExpireDays,
    3650,
  );

  // The editor reads the setting in create mode and converts days to a
  // datetime-local value; templates can still override it after apply.
  assert.match(editor, /security\.defaultExpireDays/);
  assert.match(editor, /days \* 86_400_000/);
  assert.match(editor, /defaultExpireLocal/);
  // Timestamp formatting stays on the shared helper.
  assert.match(editor, /toDateTimeInput\(new Date\(/);
  assert.ok(typeof toDateTimeInput === "function");
});

test("lock-on-minimize-to-tray reuses the guarded tray lock event", async () => {
  const { normalizeSettings, DEFAULT_SECURITY_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const lib = await readFile(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const layout = await readFile(new URL("../src/routes/+layout.svelte", import.meta.url), "utf8");
  const panel = await readFile(
    new URL("../src/lib/components/settings/SecuritySettingsPanel.svelte", import.meta.url),
    "utf8",
  );

  assert.equal(DEFAULT_SECURITY_SETTINGS.lockOnMinimizeToTray, false, "KeePass default is off");
  assert.equal(
    normalizeSettings({ security: { lockOnMinimizeToTray: true } }).security.lockOnMinimizeToTray,
    true,
  );
  // The native hide path emits the same event the tray Lock item uses, and
  // the layout already closes every vault on it.
  assert.match(lib, /cfg\.security\.lock_on_minimize_to_tray/);
  assert.match(lib, /app\.emit\(TRAY_LOCK_EVENT, \(\)\)/);
  assert.match(layout, /listen\("tray-lock", \(\) => void lockVaultAutomatically\(\)\)/);
  assert.match(panel, /disabled=\{!security\.minimizeToTray\}/);
});

test("auto-save-after-edit is wired from the guarded page save path", async () => {
  const { normalizeSettings, DEFAULT_SECURITY_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const page = await readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");

  assert.equal(DEFAULT_SECURITY_SETTINGS.autoSaveAfterEdit, false, "KeePass default is off");
  assert.equal(
    normalizeSettings({ security: { autoSaveAfterEdit: true } }).security.autoSaveAfterEdit,
    true,
  );
  // The page reuses its guarded manual-save path for auto-save so a tab switch
  // cannot persist another vault's edits.
  assert.match(page, /persistAfterEdit:/);
  assert.match(page, /callInSession\(view\.sessionId, \(\) => vault\.save\(\)\)/);
  assert.match(page, /busyOperations\.begin\(\)/);
});

test("always-on-top setting is normalized and applied to the native window", async () => {
  const { normalizeSettings, DEFAULT_GENERAL_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const bootstrap = await readFile(
    new URL("../src/lib/services/settings-bootstrap.ts", import.meta.url),
    "utf8",
  );
  const appearance = await readFile(
    new URL("../src/lib/components/settings/AppearanceSettingsPanel.svelte", import.meta.url),
    "utf8",
  );
  const lib = await readFile(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");

  assert.equal(DEFAULT_GENERAL_SETTINGS.alwaysOnTop, false, "KeePass default is off");
  assert.equal(normalizeSettings({ general: { alwaysOnTop: true } }).general.alwaysOnTop, true);
  assert.equal(normalizeSettings({ general: { alwaysOnTop: "yes" } }).general.alwaysOnTop, false);

  // The setting must reach a real window operation, not just persist.
  assert.match(bootstrap, /invoke\("set_always_on_top"/);
  assert.match(lib, /commands::set_always_on_top/);
  assert.match(appearance, /change\("alwaysOnTop", checked\)/);
});

test("KeePass display preferences reach the table, tree and window title", async () => {
  const { normalizeSettings, DEFAULT_GENERAL_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const page = await readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
  const table = await readFile(
    new URL("../src/lib/components/EntryTable.svelte", import.meta.url),
    "utf8",
  );
  const tree = await readFile(
    new URL("../src/lib/components/GroupTree.svelte", import.meta.url),
    "utf8",
  );

  for (const key of ["alternatingRowColors", "groupTreeLines", "showFullPathInTitle"]) {
    assert.equal(DEFAULT_GENERAL_SETTINGS[key], false, `${key} default off`);
    assert.equal(normalizeSettings({ general: { [key]: true } }).general[key], true);
    assert.equal(normalizeSettings({ general: { [key]: "yes" } }).general[key], false);
  }

  // Zebra uses group-local entry parity and a semantic theme token; tree
  // lines flow through the component chain; the title uses the Tauri API.
  assert.match(table, /const zebraOddIndices = \$derived\(zebraRowIndices\(rows\)\)/);
  assert.match(table, /class:zebra-odd=\{zebraOddIndices\.has\(rowIndex\)\}/);
  assert.match(table, /color-mix\(in srgb, var\(--card-bg\)/);
  assert.match(page, /zebra=\{settings\.general\.alternatingRowColors\}/);
  assert.match(page, /treeLines=\{settings\.general\.groupTreeLines\}/);
  assert.match(page, /getCurrentWindow\(\)\s*[\s\S]*?\.setTitle\(title\)/);
  assert.match(tree, /class:tree-lines=\{treeLines\}/);
});

test("entry-only zebra parity restarts at group headers and stays stable across virtual slices", async () => {
  const { zebraRowIndices } = await import("../src/lib/utils/entry-list-layout.ts");
  const entry = (id) => ({ kind: "entry", entry: { uuid: id } });
  const rows = [
    entry("root-a"),
    entry("root-b"),
    { kind: "group", id: "one" },
    entry("one-a"),
    entry("one-b"),
    { kind: "group", id: "two" },
    entry("two-a"),
    entry("two-b"),
    entry("two-c"),
    { kind: "group", id: "empty" },
  ];
  const odd = zebraRowIndices(rows);
  assert.deepEqual([...odd], [1, 4, 7]);
  assert.deepEqual(
    rows
      .slice(3, 9)
      .flatMap((row, offset) =>
        row.kind === "entry" && odd.has(3 + offset) ? [row.entry.uuid] : [],
      ),
    ["one-b", "two-b"],
  );
  assert.deepEqual(
    [...zebraRowIndices(Array.from({ length: 6 }, (_, i) => entry(`flat-${i}`)))],
    [1, 3, 5],
  );
  assert.deepEqual(
    [...zebraRowIndices([{ kind: "group", id: "a" }, { kind: "group", id: "b" }, entry("first")])],
    [],
  );
});

test("URL copy toggle and minimize-after-lock reach real behavior", async () => {
  const { normalizeSettings, DEFAULT_GENERAL_SETTINGS, DEFAULT_SECURITY_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const detail = await readFile(
    new URL("../src/lib/components/EntryDetail.svelte", import.meta.url),
    "utf8",
  );
  const security = await readFile(
    new URL("../src/lib/services/security.ts", import.meta.url),
    "utf8",
  );

  assert.equal(DEFAULT_GENERAL_SETTINGS.copyUrlsInsteadOfOpening, false);
  assert.equal(
    normalizeSettings({ general: { copyUrlsInsteadOfOpening: true } }).general
      .copyUrlsInsteadOfOpening,
    true,
  );
  assert.equal(DEFAULT_SECURITY_SETTINGS.minimizeAfterLocking, true, "KeePass default is on");
  assert.equal(
    normalizeSettings({ security: { minimizeAfterLocking: false } }).security.minimizeAfterLocking,
    false,
  );

  // The click path routes through the sensitive copy (lock-after-copy and
  // timed clear apply), and locking minimizes via the Tauri window API.
  assert.match(detail, /copyUrlsInsteadOfOpening/);
  assert.match(
    detail,
    /const url = entry\.url;[\s\S]*?if \(!url \|\| !view \|\| !sessionId\) return;[\s\S]*?if \(s\.general\.copyUrlsInsteadOfOpening\) \{\s*void copyValue\(url, true\);\s*return;/,
  );
  assert.match(security, /security\.minimizeAfterLocking/);
  assert.match(security, /getCurrentWindow\(\)\.minimize\(\)/);
});

test("show-window global hotkey registers through the unified hotkey set", async () => {
  const { normalizeSettings, DEFAULT_KEYBOARD_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const lib = await readFile(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  const config = await readFile(
    new URL("../src-tauri/src/commands/config.rs", import.meta.url),
    "utf8",
  );
  const panel = await readFile(
    new URL("../src/lib/components/settings/KeyboardSettingsPanel.svelte", import.meta.url),
    "utf8",
  );

  assert.equal(DEFAULT_KEYBOARD_SETTINGS.showWindowGlobal, "", "unbound by default");
  assert.equal(
    normalizeSettings({ keyboard: { showWindowGlobal: "Ctrl+Alt+K" } }).keyboard.showWindowGlobal,
    "Ctrl+Alt+K",
  );

  // Startup and set_config must both pass the show-window entry through the
  // same registration set; the panel records into the new key.
  assert.match(lib, /pub\(crate\) enum HotkeyKind/);
  assert.match(lib, /HotkeyKind::ShowWindow/);
  assert.match(lib, /fn handle_show_window_hotkey/);
  assert.match(config, /&saved\.keyboard\.show_window_global/);
  assert.match(panel, /change\("showWindowGlobal", shortcut\)/);
});

test("expired-on-open reminder is gated and counts soon-expiring entries", async () => {
  const { normalizeSettings, DEFAULT_SECURITY_SETTINGS } =
    await import("../src/lib/services/settings.ts");
  const page = await readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");

  assert.equal(DEFAULT_SECURITY_SETTINGS.showExpiredOnOpen, true, "KeePass default is on");
  assert.equal(DEFAULT_SECURITY_SETTINGS.expirySoonDays, 7, "KeePass default is 7");
  assert.equal(normalizeSettings({ security: { expirySoonDays: 30 } }).security.expirySoonDays, 30);
  assert.equal(
    normalizeSettings({ security: { expirySoonDays: 999 } }).security.expirySoonDays,
    365,
  );

  // The reminder honors the toggle, computes the soon window from real
  // expiry timestamps, and reports both counts in one line.
  assert.match(page, /security\.showExpiredOnOpen/);
  assert.match(page, /security\.expirySoonDays/);
  assert.match(page, /soonDays \* 86_400_000/);
  assert.match(page, /page\.expiredFlashBoth/);
});

test("TOTP QR capture hides the app window and exempts the focus lock", async () => {
  const capture = await readFile(
    new URL("../src/lib/components/TotpQrButtons.svelte", import.meta.url),
    "utf8",
  );
  const security = await readFile(
    new URL("../src/lib/services/security.ts", import.meta.url),
    "utf8",
  );

  // Order matters: hide → wait for the compositor → capture → restore.
  assert.match(capture, /beginScreenCapture\(\)/);
  assert.match(capture, /await window\.hide\(\)/);
  assert.match(capture, /setTimeout\(resolve, 350\)/);
  assert.match(capture, /capture_screen_png/);
  assert.match(capture, /await window\.show\(\)/);
  // The hide would blur the window; the focus-loss lock must honor the lease.
  assert.match(security, /screenCaptureActivity\.isActive\(\)/);
  assert.match(security, /export function beginScreenCapture/);
});
