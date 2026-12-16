import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../src/lib/services/vault.ts", import.meta.url), "utf8");

test("remote upload service accepts and forwards an explicit profile", () => {
  assert.match(source, /listRemoteObjects:\s*\(profile\?: RemoteProfilePath\)/);
  assert.match(source, /uploadToRemote:\s*\(\s*profile: RemoteProfilePath,/);
  assert.match(
    source,
    /async listRemoteObjects\(\s*profile: RemoteProfilePath = get\(appSettings\)\.activeRemote,\s*\): Promise<RemoteObject\[\]>/,
  );
  assert.match(source, /async uploadToRemote\(profile, key, mode, overwrite, label\)/);

  const upload = source.slice(
    source.indexOf("async uploadToRemote("),
    source.indexOf("async save("),
  );
  assert.match(upload, /await appSettings\.flush\(true\);/);
  assert.match(upload, /"upload_vault_to_remote"/);
  assert.match(upload, /profile,\s*key,\s*mode,\s*overwrite,/);
  assert.doesNotMatch(upload, /profile:\s*get\(appSettings\)\.activeRemote/);

  const listing = source.slice(
    source.indexOf("async listRemoteObjects("),
    source.indexOf("async openRemote("),
  );
  assert.match(listing, /"s3_list_objects", \{ profile \}/);
});
