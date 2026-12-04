import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import * as store from "svelte/store";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const settings = await import("../src/lib/services/settings.ts");
const { appSettings } = settings;
const require = createRequire(import.meta.url);
const ts = require("typescript");
const { compileModule } = require("svelte/compiler");
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);

function emitter() {
  const listeners = new Map();
  return {
    addEventListener(name, callback) {
      if (!listeners.has(name)) listeners.set(name, new Set());
      listeners.get(name).add(callback);
    },
    removeEventListener(name, callback) {
      listeners.get(name)?.delete(callback);
    },
    dispatch(name, event) {
      for (const callback of [...(listeners.get(name) ?? [])]) callback(event);
    },
    listenerCount() {
      return [...listeners.values()].reduce((sum, rows) => sum + rows.size, 0);
    },
  };
}

function fixture(t, position = "right") {
  appSettings.updateGeneral("panelWidths", { group: 200, detail: 300, urlCol: 190 });
  appSettings.updateGeneral("detailPaneHeight", 220);
  appSettings.updateGeneral("detailPanePosition", position);
  appSettings.updateGeneral("showDetailOnSelect", true);
  const window = emitter();
  window.innerWidth = 1280;
  const cursorClasses = new Set();
  const document = {
    body: {
      classList: {
        add: (name) => cursorClasses.add(name),
        remove: (name) => cursorClasses.delete(name),
      },
    },
  };
  let measure;
  let disconnected = false;
  class ResizeObserver {
    constructor(callback) {
      measure = callback;
    }
    observe() {}
    disconnect() {
      disconnected = true;
    }
  }
  const source = readFileSync(
    new URL("../src/lib/composables/usePanelLayout.svelte.ts", import.meta.url),
    "utf8",
  );
  const js = ts.transpileModule(source, {
    compilerOptions: {
      target: ts.ScriptTarget.ESNext,
      module: ts.ModuleKind.ESNext,
    },
  }).outputText;
  const compiled = compileModule(js, { generate: "client" }).js.code;
  const commonjs = ts.transpileModule(compiled, {
    compilerOptions: {
      target: ts.ScriptTarget.ESNext,
      module: ts.ModuleKind.CommonJS,
    },
  }).outputText;
  const exports = {};
  const imports = {
    "svelte/internal/client": client,
    "svelte/store": store,
    "$lib/services/settings": settings,
  };
  runInNewContext(commonjs, {
    exports,
    window,
    document,
    ResizeObserver,
    require(name) {
      assert.ok(Object.hasOwn(imports, name), `Unexpected import: ${name}`);
      return imports[name];
    },
  });
  let owner = {};
  let layout;
  const rect = { width: 1280, height: 600 };
  const target = {
    ...emitter(),
    captures: new Set(),
    setPointerCapture(id) {
      this.captures.add(id);
    },
    hasPointerCapture(id) {
      return this.captures.has(id);
    },
    releasePointerCapture(id) {
      this.captures.delete(id);
    },
  };
  const dispose = client.effect_root(() => {
    layout = exports.usePanelLayout({
      entryColumns: () => [{ id: "title", visible: true, width: 200 }],
      urlColWidth: () => 190,
      selectedEntry: () => ({ uuid: "synthetic" }),
      layoutOwner: () => owner,
    });
  });
  layout.mainContentElement = { getBoundingClientRect: () => rect };
  client.flush();
  t.after(() => {
    dispose();
    appSettings.destroy();
  });
  const event = (overrides = {}) => ({
    currentTarget: target,
    pointerId: 7,
    button: 0,
    isPrimary: true,
    clientX: 600,
    clientY: 300,
    preventDefault() {},
    stopPropagation() {},
    ...overrides,
  });
  return {
    layout,
    target,
    window,
    cursorClasses,
    event,
    dispose,
    get disconnected() {
      return disconnected;
    },
    resize(width, height, viewportWidth = width) {
      window.innerWidth = viewportWidth;
      rect.width = width;
      rect.height = height;
      measure();
      client.flush();
    },
    retire() {
      owner = {};
    },
    start(overrides) {
      layout.startDetailResize(event(overrides));
    },
    send(name, overrides) {
      window.dispatch(name, event(overrides));
      client.flush();
    },
    position(value) {
      appSettings.updateGeneral("detailPanePosition", value);
      client.flush();
    },
    key(key, overrides = {}) {
      layout.handleDetailResizeKey({
        key,
        shiftKey: false,
        ctrlKey: false,
        metaKey: false,
        altKey: false,
        isComposing: false,
        preventDefault() {},
        stopPropagation() {},
        ...overrides,
      });
      client.flush();
    },
    saved: () => store.get(appSettings).general,
  };
}

test("right drag follows only the owning pointer and persists once at release", (t) => {
  const f = fixture(t);
  f.start();
  assert.equal(f.cursorClasses.has("resizing-column"), true);
  f.send("pointermove", { pointerId: 8, clientX: 500 });
  f.send("pointerup", { pointerId: 8 });
  assert.equal(f.layout.detailWidth, 300);
  assert.equal(f.target.captures.has(7), true);
  f.send("pointermove", { clientX: 560 });
  assert.equal(f.layout.detailWidth, 340);
  assert.equal(f.saved().panelWidths.detail, 300);
  appSettings.updateGeneral("language", "en");
  client.flush();
  assert.equal(f.layout.detailWidth, 340);
  f.send("pointerup");
  assert.equal(f.saved().panelWidths.detail, 340);
  assert.equal(f.saved().detailPaneHeight, 220);
  assert.equal(f.target.captures.size, 0);
  assert.equal(f.window.listenerCount(), 0);
  assert.equal(f.cursorClasses.size, 0);
  f.send("pointerup");
  assert.equal(f.saved().panelWidths.detail, 340);
});

test("bottom drag follows Y and leaves saved right width unchanged", (t) => {
  const f = fixture(t, "bottom");
  f.start();
  assert.equal(f.cursorClasses.has("resizing-row"), true);
  f.send("pointermove", { clientX: 100 });
  assert.equal(f.layout.detailHeight, 220);
  f.send("pointermove", { clientX: 100, clientY: 260 });
  assert.equal(f.layout.detailHeight, 260);
  assert.equal(f.saved().detailPaneHeight, 220);
  f.send("pointerup");
  assert.equal(f.saved().detailPaneHeight, 260);
  assert.equal(f.saved().panelWidths.detail, 300);
  f.position("right");
  assert.equal(f.layout.detailWidth, 300);
  assert.equal(f.layout.detailHeight, 260);
});

test("cancel, capture loss, source retirement and disposal discard unsaved dimensions", (t) => {
  for (const retirement of ["cancel", "capture", "source", "dispose"]) {
    const f = fixture(t);
    f.start();
    f.send("pointermove", { clientX: 560 });
    if (retirement === "cancel") f.send("pointercancel");
    else if (retirement === "capture") f.target.dispatch("lostpointercapture", f.event());
    else if (retirement === "source") {
      f.retire();
      f.send("pointerup");
    } else f.dispose();
    assert.equal(f.layout.detailWidth, 300, retirement);
    assert.equal(f.saved().panelWidths.detail, 300, retirement);
    assert.equal(f.window.listenerCount(), 0, retirement);
    assert.equal(f.target.captures.size, 0, retirement);
    assert.equal(f.cursorClasses.size, 0, retirement);
  }
});

test("external layout edits and hidden details retire old drag callbacks", (t) => {
  const f = fixture(t);
  f.start();
  f.send("pointermove", { clientX: 560 });
  f.position("bottom");
  f.send("pointerup");
  assert.equal(f.saved().panelWidths.detail, 300);
  assert.equal(f.layout.detailPosition, "bottom");
  f.start();
  f.send("pointermove", { clientY: 260 });
  appSettings.updateGeneral("detailPaneHeight", 310);
  client.flush();
  f.send("pointerup");
  assert.equal(f.layout.detailHeight, 310);
  f.start();
  f.send("pointermove", { clientY: 260 });
  f.layout.detailVisible = false;
  client.flush();
  f.send("pointerup");
  assert.equal(f.saved().detailPaneHeight, 310);
  assert.equal(f.window.listenerCount(), 0);
});

test("actual container bounds fit short and narrow desktops without rewriting preferences", (t) => {
  const f = fixture(t, "bottom");
  f.resize(900, 200);
  assert.equal(f.layout.detailHeight, 100);
  assert.equal(f.layout.detailSeparatorMin, 100);
  assert.equal(f.layout.detailSeparatorMax, 100);
  assert.equal(f.saved().detailPaneHeight, 220);
  f.resize(1280, 600);
  assert.equal(f.layout.detailHeight, 220);
  f.position("right");
  appSettings.updateGeneral("panelWidths", { group: 320, detail: 640, urlCol: 190 });
  client.flush();
  f.resize(721, 600);
  assert.equal(f.layout.detailWidth, 201);
  assert.equal(f.layout.groupWidth + f.layout.detailWidth + 200, 721);
  assert.equal(f.saved().panelWidths.detail, 640);
  f.resize(720, 600);
  f.start();
  f.send("pointermove", { clientX: 500 });
  assert.equal(f.window.listenerCount(), 0);
  f.resize(1280, 600);
  assert.equal(f.layout.detailWidth, 640);
});

test("separator keys use the current axis, step, boundaries and permission", (t) => {
  const f = fixture(t, "bottom");
  f.key("ArrowLeft");
  assert.equal(f.layout.detailHeight, 220);
  f.key("ArrowUp");
  assert.equal(f.layout.detailHeight, 230);
  f.key("ArrowDown", { shiftKey: true });
  assert.equal(f.layout.detailHeight, 180);
  f.key("End");
  assert.equal(f.layout.detailHeight, 480);
  f.key("Home");
  assert.equal(f.layout.detailHeight, 120);
  f.key("ArrowUp", { ctrlKey: true });
  assert.equal(f.layout.detailHeight, 120);
  f.position("right");
  f.key("ArrowUp");
  assert.equal(f.layout.detailWidth, 300);
  f.key("ArrowLeft");
  assert.equal(f.layout.detailWidth, 310);
  assert.equal(f.saved().detailPaneHeight, 120);
  f.layout.detailVisible = false;
  client.flush();
  f.key("ArrowLeft");
  assert.equal(f.saved().panelWidths.detail, 310);
});

for (const { viewportWidth, desktop } of [
  { viewportWidth: 720, desktop: false },
  { viewportWidth: 721, desktop: true },
  { viewportWidth: 722, desktop: true },
]) {
  for (const { contentWidth, rightMax } of [
    { contentWidth: 718, rightMax: 318 },
    { contentWidth: 719, rightMax: 319 },
    { contentWidth: 720, rightMax: 320 },
  ]) {
    test(`bottom controller at viewport ${viewportWidth} and content ${contentWidth}`, (t) => {
      const f = fixture(t, "bottom");
      f.resize(contentWidth, 441, viewportWidth);
      assert.equal(f.layout.detailSeparatorMin, 120);
      assert.equal(f.layout.detailSeparatorMax, 321);
      f.key("ArrowUp");
      assert.equal(f.layout.detailHeight, desktop ? 230 : 220);
      assert.equal(f.saved().detailPaneHeight, desktop ? 230 : 220);
      f.key("ArrowLeft");
      assert.equal(f.layout.detailHeight, desktop ? 230 : 220);
      f.start();
      assert.equal(f.target.captures.has(7), desktop);
      assert.equal(f.cursorClasses.has("resizing-row"), desktop);
      f.send("pointermove", { pointerId: 8, clientY: 260 });
      f.send("pointercancel", { pointerId: 8 });
      f.send("pointerup", { pointerId: 8 });
      assert.equal(f.layout.detailHeight, desktop ? 230 : 220);
      assert.equal(f.target.captures.has(7), desktop);
      f.send("pointermove", { clientY: 260 });
      assert.equal(f.layout.detailHeight, desktop ? 270 : 220);
      assert.equal(f.saved().detailPaneHeight, desktop ? 230 : 220);
      f.send("pointerup");
      assert.equal(f.saved().detailPaneHeight, desktop ? 270 : 220);
      assert.equal(f.saved().panelWidths.detail, 300);
      assert.equal(f.target.captures.size, 0);
      assert.equal(f.window.listenerCount(), 0);
      assert.equal(f.cursorClasses.size, 0);
      f.key("End");
      assert.equal(f.layout.detailHeight, desktop ? 321 : 220);
      assert.equal(f.saved().detailPaneHeight, desktop ? 321 : 220);
      f.key("Home");
      assert.equal(f.layout.detailHeight, desktop ? 120 : 220);
      assert.equal(f.saved().detailPaneHeight, desktop ? 120 : 220);
    });

    test(
      `right and group controllers at viewport ${viewportWidth} and content ${contentWidth}`,
      (t) => {
        const f = fixture(t);
        f.resize(contentWidth, 600, viewportWidth);
        assert.equal(f.layout.detailSeparatorMin, 260);
        assert.equal(f.layout.detailSeparatorMax, rightMax);
        f.key("ArrowLeft");
        assert.equal(f.layout.detailWidth, desktop ? 310 : 300);
        assert.equal(f.saved().panelWidths.detail, desktop ? 310 : 300);
        f.start();
        assert.equal(f.target.captures.has(7), desktop);
        assert.equal(f.cursorClasses.has("resizing-column"), desktop);
        f.send("pointermove", { clientX: 560 });
        assert.equal(f.layout.detailWidth, desktop ? rightMax : 300);
        assert.equal(f.saved().panelWidths.detail, desktop ? 310 : 300);
        f.send("pointerup");
        assert.equal(f.saved().panelWidths.detail, desktop ? rightMax : 300);
        assert.equal(f.saved().detailPaneHeight, 220);
        if (desktop)
          assert.equal(f.layout.groupWidth + f.layout.detailWidth + 200, contentWidth);
        f.key("Home");
        assert.equal(f.layout.detailWidth, desktop ? 260 : 300);
        f.key("End");
        assert.equal(f.layout.detailWidth, desktop ? rightMax : 300);
        f.layout.startGroupResize(f.event());
        assert.equal(f.target.captures.has(7), desktop);
        f.send("pointermove", { clientX: 620 });
        assert.equal(f.layout.groupWidth, desktop ? 220 : 200);
        assert.equal(f.saved().panelWidths.group, 200);
        f.send("pointerup");
        assert.equal(f.saved().panelWidths.group, desktop ? 220 : 200);
        assert.equal(f.saved().panelWidths.detail, desktop ? rightMax : 300);
        assert.equal(f.saved().detailPaneHeight, 220);
        assert.equal(f.target.captures.size, 0);
        assert.equal(f.window.listenerCount(), 0);
        assert.equal(f.cursorClasses.size, 0);
      },
    );
  }
}
