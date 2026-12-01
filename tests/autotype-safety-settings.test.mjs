import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register, createRequire } from "node:module";
import { after, test } from "node:test";
import { runInNewContext } from "node:vm";
import { get } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let persisted = {};
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") return (persisted = structuredClone(args.config));
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
const defaults = {
  allowInterleaved: false,
  cancelOnWindowChange: false,
  cancelOnTitleChange: false,
  abortOnWindows: [],
};
const boolKeys = ["allowInterleaved", "cancelOnWindowChange", "cancelOnTitleChange"];

test("Auto-Type safety defaults and strict normalization reject malformed whole filters", () => {
  assert.deepEqual(DEFAULT_APP_SETTINGS.integration.autoTypeSafety, defaults);
  for (const invalid of [undefined, null, 1, "true", {}, []]) {
    const input = Object.fromEntries(boolKeys.map((key) => [key, invalid]));
    assert.deepEqual(
      normalizeSettings({ integration: { autoTypeSafety: input } }).integration.autoTypeSafety,
      defaults,
    );
  }
  const fallback = structuredClone(DEFAULT_APP_SETTINGS);
  fallback.integration.autoTypeSafety = {
    allowInterleaved: true,
    cancelOnWindowChange: true,
    cancelOnTitleChange: true,
    abortOnWindows: ["Existing synthetic rule"],
  };
  for (const invalid of [null, "Synthetic", {}, ["Synthetic", 1], [false, "Synthetic"]]) {
    const normalized = normalizeSettings(
      { integration: { autoTypeSafety: { abortOnWindows: invalid } } },
      fallback,
    ).integration.autoTypeSafety;
    assert.deepEqual(normalized, fallback.integration.autoTypeSafety);
    assert.notEqual(normalized.abortOnWindows, fallback.integration.autoTypeSafety.abortOnWindows);
  }
  assert.deepEqual(
    normalizeSettings({
      integration: {
        autoTypeSafety: { abortOnWindows: [" Synthetic * ", "", "  ", "//^test$//"] },
      },
    }).integration.autoTypeSafety.abortOnWindows,
    ["Synthetic *", "//^test$//"],
  );
});

test("all eight safety combinations survive actual settings write and reload independently", async () => {
  const matching = { ...DEFAULT_APP_SETTINGS.integration.autoTypeMatching, matchTags: true };
  appSettings.updateIntegration("autoTypeMatching", matching);
  appSettings.updateIntegration("urlOverride", "synthetic://{URL}");
  for (let mask = 0; mask < 8; mask++) {
    const options = {
      ...Object.fromEntries(boolKeys.map((key, index) => [key, Boolean(mask & (1 << index))])),
      abortOnWindows: mask % 2 ? ["Synthetic *", "//^Synthetic [0-9]+$//"] : [],
    };
    appSettings.updateIntegration("autoTypeSafety", options);
    await appSettings.flush(true);
    await appSettings.initialize();
    assert.deepEqual(persisted.integration.autoTypeSafety, options);
    assert.deepEqual(get(appSettings).integration.autoTypeSafety, options);
    assert.deepEqual(get(appSettings).integration.autoTypeMatching, matching);
    assert.equal(get(appSettings).integration.urlOverride, "synthetic://{URL}");
  }
});

// Execute the current panel function/effect bodies unchanged. Settings, IPC and
// mounting are explicit synthetic seams; the isolated rendered preview covers
// actual Svelte subscription and DOM behavior separately.
function panelHarness({ native = true, mobile = false, invoke, flush } = {}) {
  const ts = createRequire(import.meta.url)("typescript");
  const script = readFileSync(
    "src/lib/components/settings/AutoTypeSettingsPanel.svelte",
    "utf8",
  ).match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("autotype-panel.ts", script, ts.ScriptTarget.Latest, true);
  const names = ["changeSafety", "cancelDraft", "applyFilters"];
  const functions = names.map((name) => {
    const node = ast.statements.find(
      (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
    );
    assert(node, name);
    return node.getText(ast);
  });
  const calls = ast.statements.filter(
    (node) => ts.isExpressionStatement(node) && ts.isCallExpression(node.expression),
  );
  const lifecycle = ["$effect", "onDestroy"].map((name) => {
    const node = calls.find(
      (node) =>
        node.expression.expression.getText(ast) === name &&
        (name !== "$effect" ||
          (node.getText(ast).includes("savedFilters") &&
            node.getText(ast).includes("safety.abortOnWindows"))),
    );
    assert(node, name);
    return node.getText(ast);
  });
  const changes = [];
  const requests = [];
  let flushes = 0;
  let effect;
  let destroy;
  const context = {
    safety: structuredClone(defaults),
    savedFilters: "",
    draft: "",
    busy: false,
    error: "",
    generation: 0,
    lang: "en",
    isTauriRuntime: () => native,
    isMobile: () => mobile,
    t: (_, key, args) => (args ? `${key}:${args.row}` : key),
    $effect: (callback) => {
      effect = callback;
    },
    onDestroy: (callback) => {
      destroy = callback;
    },
    invoke: async (...args) => {
      requests.push(args);
      return invoke ? invoke(...args) : args[1].patterns.map((p) => p.trim()).filter(Boolean);
    },
    appSettings: {
      updateIntegration: (key, value) => {
        assert.equal(key, "autoTypeSafety");
        changes.push(structuredClone(value));
        context.safety = structuredClone(value);
      },
      flush: async (strict) => {
        assert.equal(strict, true);
        flushes++;
        if (flush) await flush();
      },
    },
  };
  runInNewContext(
    ts.transpileModule([...functions, ...lifecycle].join("\n"), {
      compilerOptions: { target: ts.ScriptTarget.ES2022 },
    }).outputText,
    context,
  );
  return {
    context,
    changes,
    requests,
    effect: () => effect(),
    destroy: () => destroy(),
    flushCount: () => flushes,
  };
}
function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}

test("actual safety handlers retain independent flags, validate before saving and cancel draft", async () => {
  const validation = deferred();
  const h = panelHarness({ invoke: () => validation.promise });
  h.context.changeSafety("cancelOnWindowChange", true);
  h.context.changeSafety("allowInterleaved", true);
  assert.equal(h.context.safety.cancelOnWindowChange, true);
  assert.equal(h.context.safety.allowInterleaved, true);
  h.context.draft = "discard me";
  h.context.cancelDraft();
  assert.equal(h.context.draft, "");
  h.context.draft = " Synthetic * \r\n\n//^Synthetic$//";
  const pending = h.context.applyFilters();
  assert.equal(h.context.busy, true);
  assert.equal(h.changes.length, 2);
  assert.equal(h.flushCount(), 0);
  assert.equal(h.requests[0][0], "validate_autotype_abort_windows");
  assert.deepEqual(Array.from(h.requests[0][1].patterns), [" Synthetic * ", "", "//^Synthetic$//"]);
  h.context.changeSafety("cancelOnTitleChange", true);
  validation.resolve(["Synthetic *", "//^Synthetic$//"]);
  await pending;
  assert.deepEqual(h.changes.at(-1), {
    allowInterleaved: true,
    cancelOnWindowChange: true,
    cancelOnTitleChange: true,
    abortOnWindows: ["Synthetic *", "//^Synthetic$//"],
  });
  assert.equal(h.context.savedFilters, "Synthetic *\n//^Synthetic$//");
  assert.equal(h.context.draft, h.context.savedFilters);
  assert.equal(h.context.busy, false);
  assert.equal(h.flushCount(), 1);
});

test("actual apply reports native row and limit errors without updating or flushing", async () => {
  for (const [failure, error] of [
    ["AUTOTYPE_FILTER_INVALID:3", "autoType.abortInvalidRow:3"],
    ["AUTOTYPE_FILTER_LIMIT", "autoType.abortLimit"],
    ["synthetic transport error", "error.settingsPersistFailed"],
  ]) {
    const h = panelHarness({
      invoke: async () => {
        throw new Error(failure);
      },
    });
    h.context.draft = "Synthetic\n//(//";
    await h.context.applyFilters();
    assert.equal(h.context.error, error);
    assert.equal(h.context.busy, false);
    assert.equal(h.context.savedFilters, "");
    assert.equal(h.context.draft, "Synthetic\n//(//");
    assert.deepEqual(h.changes, []);
    assert.equal(h.flushCount(), 0);
  }
});

test("failed strict persistence leaves feedback and an actual retry can finish", async () => {
  let failed = true;
  const h = panelHarness({
    flush: async () => {
      if (failed) throw new Error("synthetic write refusal");
    },
  });
  h.context.draft = "Synthetic *";
  await h.context.applyFilters();
  assert.equal(h.context.error, "error.settingsPersistFailed");
  assert.equal(h.context.busy, false);
  assert.equal(h.context.draft, h.context.savedFilters);
  failed = false;
  await h.context.applyFilters();
  assert.equal(h.context.error, "");
  assert.equal(h.flushCount(), 2);
  assert.equal(h.requests.length, 2);
});

test("external filter replacement and disposal discard stale validation replies", async () => {
  for (const dispose of [false, true]) {
    const validation = deferred();
    const h = panelHarness({ invoke: () => validation.promise });
    h.context.draft = "Stale synthetic rule";
    const pending = h.context.applyFilters();
    if (dispose) h.destroy();
    else {
      h.context.safety = { ...defaults, abortOnWindows: ["External synthetic rule"] };
      h.effect();
      assert.equal(h.context.busy, false);
      assert.equal(h.context.draft, "External synthetic rule");
    }
    validation.resolve(["Stale synthetic rule"]);
    await pending;
    assert.deepEqual(h.changes, []);
    assert.equal(h.flushCount(), 0);
    assert.equal(h.context.error, "");
  }
});

test("late persistence rejection cannot overwrite external replacement or disposed feedback", async () => {
  for (const dispose of [false, true]) {
    const write = deferred();
    const reached = deferred();
    const h = panelHarness({
      flush: () => {
        reached.resolve();
        return write.promise;
      },
    });
    h.context.draft = "Accepted synthetic rule";
    const pending = h.context.applyFilters();
    await reached.promise;
    assert.equal(h.flushCount(), 1);
    if (dispose) h.destroy();
    else {
      h.context.safety = { ...defaults, abortOnWindows: ["External synthetic rule"] };
      h.effect();
    }
    write.reject(new Error("synthetic delayed write refusal"));
    await pending;
    assert.equal(h.context.error, "");
    if (!dispose) {
      assert.equal(h.context.draft, "External synthetic rule");
      assert.equal(h.context.busy, false);
    }
  }
});

test("busy, browser and mobile apply calls cannot overlap or persist", async () => {
  for (const options of [{ native: false }, { mobile: true }, {}]) {
    const validation = deferred();
    const h = panelHarness({ ...options, invoke: () => validation.promise });
    h.context.draft = "Synthetic rule";
    const pending = h.context.applyFilters();
    await h.context.applyFilters();
    assert.equal(h.requests.length, options.native === false || options.mobile ? 0 : 1);
    validation.resolve(["Synthetic rule"]);
    await pending;
    assert.equal(h.flushCount(), options.native === false || options.mobile ? 0 : 1);
  }
});
