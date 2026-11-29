import assert from "node:assert/strict";
import { register } from "node:module";
import { get } from "svelte/store";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { KdfOpenPromptController } = await import("../src/lib/services/kdf-open-prompt.ts");
const settle = () => new Promise((resolve) => setImmediate(resolve));
const offer = {
  token: "synthetic-ready-token",
  fileName: "synthetic.kdbx",
  parameters: { algorithm: "Aes", rounds: "1" },
  recommended: { algorithm: "Aes", rounds: "600000" },
  readOnly: false,
};
function fixture() {
  let enabled = true;
  const reads = [],
    writes = [];
  const controller = new KdfOpenPromptController({
    enabled: () => enabled,
    inspect: (id) => new Promise((resolve, reject) => reads.push({ id, resolve, reject })),
    upgrade: (id) => new Promise((resolve, reject) => writes.push({ id, resolve, reject })),
    error: () => "synthetic-upgrade-refusal",
  });
  return {
    controller,
    reads,
    writes,
    setEnabled: (value) => (enabled = value),
    ready: () => get(controller.ready),
    prompt: () => get(controller.state),
  };
}
const owner = () => ({ sessionId: "synthetic-a", epoch: Symbol("synthetic-a") });

test("disabled, strong and failed inspections publish readiness only for the current lifetime", async () => {
  for (const mode of ["disabled", "strong", "failed"]) {
    const f = fixture(),
      a = owner();
    if (mode === "disabled") f.setEnabled(false);
    f.controller.activate(a);
    if (mode !== "disabled") {
      assert.equal(f.ready(), null);
      if (mode === "strong") f.reads[0].resolve({ ...offer, recommended: null });
      else f.reads[0].reject(new Error("synthetic-inspection-refusal"));
      await settle();
    }
    assert.equal(f.ready(), a);
    assert.equal(f.prompt(), null);
    assert.equal(f.writes.length, 0);
    f.controller.dispose();
    assert.equal(f.ready(), null);
  }
});

test("prompt dismissal and successful upgrade release readiness; failed upgrade retains review", async () => {
  for (const mode of ["dismiss", "success", "failure", "disabled-after-review"]) {
    const f = fixture(),
      a = owner();
    f.controller.activate(a);
    f.reads[0].resolve(offer);
    await settle();
    assert.equal(f.ready(), null);
    if (mode === "dismiss") f.controller.dismiss();
    else {
      if (mode === "disabled-after-review") f.setEnabled(false);
      const upgrade = f.controller.upgrade();
      if (mode !== "disabled-after-review") {
        assert.equal(f.ready(), null);
        f.controller.dismiss();
        assert.equal(f.ready(), null);
        if (mode === "failure") f.writes[0].reject(new Error("synthetic-upgrade-refusal"));
        else f.writes[0].resolve();
      }
      await upgrade;
    }
    assert.equal(f.ready(), mode === "failure" ? null : a);
    if (mode === "failure") {
      assert.equal(f.prompt().error, "synthetic-upgrade-refusal");
      f.controller.dismiss();
      assert.equal(f.ready(), a);
    }
    f.controller.dispose();
  }
});

test("A-B-A view replacement and disposal cannot publish stale readiness", async () => {
  for (const obsoleteUpgrade of [false, true]) {
    const f = fixture(),
      a = owner(),
      b = { sessionId: "synthetic-b", epoch: Symbol("synthetic-b") };
    f.controller.activate(a);
    let pending;
    if (obsoleteUpgrade) {
      f.reads[0].resolve(offer);
      await settle();
      pending = f.controller.upgrade();
    }
    f.controller.activate(b);
    f.controller.activate(a);
    if (obsoleteUpgrade) {
      f.writes[0].resolve();
      await pending;
    } else f.reads[0].resolve({ ...offer, recommended: null });
    f.reads[1].resolve({ ...offer, recommended: null });
    await settle();
    assert.equal(f.ready(), obsoleteUpgrade ? a : null);
    if (!obsoleteUpgrade) {
      f.reads[2].resolve({ ...offer, recommended: null });
      await settle();
      assert.equal(f.ready(), a);
    }
    const replacement = { sessionId: a.sessionId, epoch: Symbol("synthetic-reopened") };
    f.controller.activate(replacement);
    assert.equal(f.ready(), null);
    const newestRead = f.reads.at(-1);
    f.controller.dispose();
    newestRead.resolve({ ...offer, recommended: null });
    await settle();
    assert.equal(f.ready(), null);
  }
});
