import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

const component = readFileSync(
  new URL("../src/lib/components/RemoteUploadDialog.svelte", import.meta.url),
  "utf8",
);
const script = component.match(/<script lang="ts">([\s\S]*?)<\/script>/)?.[1];
assert.ok(script, "complete component script is required");
const ast = ts.createSourceFile("RemoteUploadDialog.ts", script, ts.ScriptTarget.Latest, true);
const node = ast.statements.find(
  (candidate) => ts.isFunctionDeclaration(candidate) && candidate.name?.text === "remoteKeyFor",
);
assert.ok(node?.body, "complete current remoteKeyFor");
const code = ts.transpileModule(node.getText(ast), {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;
const context = {};
runInNewContext(code, context);

test("remote key composition normalizes directory and file name", () => {
  assert.equal(
    context.remoteKeyFor("  /vaults//backups/ ", "  source.kdbx "),
    "vaults/backups/source.kdbx",
  );
  assert.equal(context.remoteKeyFor("", "vault.kdbx"), "vault.kdbx");
  assert.equal(context.remoteKeyFor("/vaults/", "nested/vault.kdbx"), "vaults/nested/vault.kdbx");
});

test("remote key composition rejects unsafe segments", () => {
  for (const segment of [".", "..", "a\\b", "a\nb", "a\u0000b", "a\u007fb"]) {
    assert.equal(
      context.remoteKeyFor(segment, "vault.kdbx"),
      "",
      `rejects ${JSON.stringify(segment)}`,
    );
    assert.equal(
      context.remoteKeyFor("vaults", segment),
      "",
      `rejects file ${JSON.stringify(segment)}`,
    );
  }
});
