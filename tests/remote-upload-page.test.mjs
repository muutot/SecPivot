import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { t } = await import("../src/lib/i18n/index.ts");
const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const script = page.match(/<script lang="ts">([\s\S]*?)<\/script>/)?.[1];
assert.ok(script, "current page script is required");
const ast = ts.createSourceFile("+page.ts", script, ts.ScriptTarget.Latest, true);
const names = ["remoteUploadCurrent", "openRemoteUpload", "confirmRemoteUpload"];
const bodies = names.map((name) => {
  const node = ast.statements.find(
    (candidate) => ts.isFunctionDeclaration(candidate) && candidate.name?.text === name,
  );
  assert.ok(node?.body, `complete current ${name}`);
  return node.getText(ast);
});
const compiled = ts.transpileModule(bodies.join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;

const MARKER = "REMOTE_EXISTS\n";

function fixture() {
  const notices = [];
  const uploads = [];
  const sessionView = {
    current: true,
    capture() {
      return { sessionId: "owner", epoch: 1 };
    },
    isCurrent() {
      return this.current;
    },
  };
  const sessionEpoch = Symbol("session");
  const context = {
    t,
    sessionView,
    currentVault: { path: "source.kdbx", fileName: "source.kdbx" },
    currentVaultSessionId: "owner",
    isTauriRuntime: () => true,
    isTcatoOverlay: false,
    isCommandSurfaceOpen: () => false,
    isVaultClosePending: () => false,
    $fileReloadApplying: false,
    busy: false,
    settings: {
      general: { language: "en" },
      remoteProfiles: [
        { name: "config_1", settings: { kind: "s3" } },
        { name: "config_1", settings: { kind: "webdav" } },
      ],
      activeRemote: "s3/config_1",
    },
    appSettings: {
      setActiveRemote: (path) => {
        context.settings.activeRemote = path;
      },
      flush: async () => {},
    },
    findRemoteProfile: (profiles, path) =>
      profiles.find((profile) => `${profile.settings.kind}/${profile.name}` === path),
    flash: (message, kind) => notices.push({ message, kind }),
    remoteUploadDraft: null,
    vault: {
      getSessionEpoch: () => sessionEpoch,
      callInSession: async (id, action) => {
        assert.equal(id, "owner");
        return action();
      },
      uploadToRemote: async (profile, key, mode, overwrite, label) => {
        uploads.push({ profile, key, mode, overwrite, label });
        if (key === "taken.kdbx" && !overwrite) throw new Error(MARKER + "taken.kdbx");
        return { path: context.currentVault.path };
      },
    },
  };
  runInNewContext(compiled, context);
  context.openRemoteUpload();
  return { context, notices, uploads, sessionView };
}

test("remote upload admits only the captured session and keeps a trimmed key", async () => {
  const f = fixture();
  assert.equal(f.context.remoteUploadDraft.view.sessionId, "owner");
  assert.equal(f.context.remoteUploadDraft.suggestedKey, "source.kdbx");
  await f.context.confirmRemoteUpload("webdav/config_1", "  vault.kdbx  ", "local", false);
  assert.deepEqual(JSON.parse(JSON.stringify(f.uploads[0])), {
    profile: "webdav/config_1",
    key: "vault.kdbx",
    mode: "local",
    overwrite: false,
    label: { name: "vault.kdbx", persistable: false },
  });
  assert.equal(f.context.remoteUploadDraft, null);
  assert.equal(f.notices.length, 1);
  assert.match(f.notices[0].message, /vault\.kdbx/);
  assert.equal(f.context.settings.activeRemote, "webdav/config_1");
});

test("remote upload rejects a profile that is no longer configured", async () => {
  const f = fixture();
  await f.context.confirmRemoteUpload("s3/missing", "vault.kdbx", "memory", false);
  assert.equal(f.uploads.length, 0);
  assert.equal(f.context.remoteUploadDraft.busy, false);
});

test("an existing remote object requires a second explicit overwrite submission", async () => {
  const f = fixture();
  await f.context.confirmRemoteUpload("s3/config_1", "taken.kdbx", "memory", false);
  assert.equal(f.uploads.length, 1);
  assert.equal(f.context.remoteUploadDraft.conflictKey, "taken.kdbx");
  assert.equal(f.context.remoteUploadDraft.error, null);
  assert.equal(f.context.remoteUploadDraft.busy, false);
  assert.equal(f.notices.length, 0);
  await f.context.confirmRemoteUpload("s3/config_1", "taken.kdbx", "memory", true);
  assert.equal(f.uploads.length, 2);
  assert.equal(f.uploads[1].overwrite, true);
  assert.equal(f.context.remoteUploadDraft, null);
  assert.equal(f.notices.length, 1);
});

test("a replaced or closed view cannot publish an upload result", async () => {
  const f = fixture();
  f.context.vault.uploadToRemote = async () => {
    f.sessionView.current = false;
    return { path: "s3://taken.kdbx" };
  };
  await f.context.confirmRemoteUpload("s3/config_1", "later.kdbx", "memory", false);
  assert.equal(f.notices.length, 0);
  assert.equal(f.context.remoteUploadDraft.busy, false);
});

test("a stale session epoch cannot confirm a remote upload", async () => {
  const f = fixture();
  f.context.remoteUploadDraft = null;
  f.context.openRemoteUpload();
  assert.equal(f.context.remoteUploadDraft.sessionEpoch, f.context.vault.getSessionEpoch("owner"));
  f.context.remoteUploadDraft.sessionEpoch = Symbol("replaced");
  await f.context.confirmRemoteUpload("s3/config_1", "stale.kdbx", "memory", false);
  assert.equal(f.uploads.length, 0);
  assert.equal(f.notices.length, 0);
  assert.equal(f.context.remoteUploadDraft.busy, false);
});
