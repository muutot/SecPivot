import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);

globalThis.window = globalThis;
const events = new Map(),
  browserStorage = new Map();
let storageKey,
  saved,
  loaded,
  loads = 0,
  sequence = 0;
window.addEventListener = (name, callback) => {
  if (!events.has(name)) events.set(name, new Set());
  events.get(name).add(callback);
};
window.removeEventListener = (name, callback) => events.get(name)?.delete(callback);
globalThis.localStorage = {
  getItem(key) {
    storageKey = key;
    return browserStorage.get(key) ?? null;
  },
  setItem(key, value) {
    browserStorage.set(key, value);
  },
};
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") {
      saved = structuredClone(args.config);
      return structuredClone(saved);
    }
    if (command === "get_config") {
      loads++;
      return structuredClone(loaded ?? saved);
    }
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    if (command === "set_window_opacity" || command === "set_always_on_top") return;
    throw Error("Unexpected synthetic command " + command);
  },
};
const {
  DEFAULT_DISPLAY_FONT,
  normalizeDisplayFont,
  displayFontFamily,
  displayFontTextDecoration,
  applyDisplayFonts,
} = await import("../src/lib/utils/display-font.ts");
const { DEFAULT_APP_SETTINGS, appSettings, normalizeSettings } =
  await import("../src/lib/services/settings.ts");
const { applySettingsToDocument } = await import("../src/lib/services/settings-bootstrap.ts");
const stores = [appSettings];
after(() => stores.forEach((store) => store.destroy()));
const standard = {
  enabled: true,
  family: "serif",
  customFamily: "",
  size: 18,
  sizeUnit: "px",
  bold: true,
  italic: true,
  underline: false,
  strikeout: false,
};
const password = {
  enabled: true,
  family: "sans",
  customFamily: "",
  size: 20,
  sizeUnit: "px",
  bold: false,
  italic: false,
  underline: false,
  strikeout: false,
};
const fakeRoot = () => {
  const properties = new Map();
  return {
    dataset: {},
    properties,
    style: {
      fontSize: "",
      fontWeight: "",
      fontStyle: "",
      setProperty: (key, value) => properties.set(key, value),
      removeProperty: (key) => properties.delete(key),
      getPropertyValue: (key) => properties.get(key) ?? "",
    },
  };
};
async function freshNative(config) {
  loaded = structuredClone(config);
  const { appSettings: isolated } = await import(
    `../src/lib/services/settings.ts?display-font=${++sequence}`
  );
  stores.push(isolated);
  const before = loads;
  await isolated.initialize();
  assert.equal(loads, before + 1);
  return isolated;
}

test("legacy font defaults and normalized objects remain independent", () => {
  assert.deepEqual(DEFAULT_APP_SETTINGS.general.standardFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(DEFAULT_APP_SETTINGS.general.passwordFont, DEFAULT_DISPLAY_FONT);
  assert.notStrictEqual(
    DEFAULT_APP_SETTINGS.general.standardFont,
    DEFAULT_APP_SETTINGS.general.passwordFont,
  );
  const a = normalizeSettings({}),
    b = normalizeSettings({});
  assert.notStrictEqual(a.general.standardFont, a.general.passwordFont);
  assert.notStrictEqual(a.general.standardFont, b.general.standardFont);
  a.general.standardFont.enabled = true;
  a.general.standardFont.size = 9;
  assert.deepEqual(a.general.passwordFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(b.general.standardFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(DEFAULT_DISPLAY_FONT, {
    enabled: false,
    family: "default",
    customFamily: "",
    size: 0,
    sizeUnit: "px",
    bold: false,
    italic: false,
    underline: false,
    strikeout: false,
  });
});

test("strict font values retain normalized caller fallback and reject arbitrary families", () => {
  for (const family of ["default", "mono", "sans", "serif"])
    for (const size of [0, ...Array.from({ length: 13 }, (_, i) => i + 8)])
      assert.deepEqual(normalizeDisplayFont({ ...standard, family, size }), {
        ...standard,
        family,
        size,
      });
  for (const source of [undefined, null, "font", false, 12, [], {}])
    assert.deepEqual(normalizeDisplayFont(source, standard), standard);
  for (const size of [-1, 1, 7, 21, 32, 99, 8.5, NaN, Infinity, "18", null, true])
    assert.equal(normalizeDisplayFont({ size }, standard).size, 18);
  for (const key of ["enabled", "bold", "italic"])
    for (const value of [null, 0, 1, "true", "false", [], {}])
      assert.equal(normalizeDisplayFont({ [key]: value }, standard)[key], standard[key]);
  for (const family of [
    "Arial",
    "url(https://invalid.example/font)",
    "serif; color:red",
    "",
    null,
    [],
    {},
  ])
    assert.equal(normalizeDisplayFont({ family }, standard).family, "serif");
  assert.deepEqual(
    normalizeDisplayFont(null, {
      enabled: "true",
      family: "arbitrary",
      size: 33,
      bold: "true",
      italic: 1,
    }),
    DEFAULT_DISPLAY_FONT,
  );
  const fallback = structuredClone(DEFAULT_APP_SETTINGS);
  fallback.general.standardFont = standard;
  fallback.general.passwordFont = password;
  const normalized = normalizeSettings(
    { general: { standardFont: { size: "17" }, passwordFont: [] } },
    fallback,
  );
  assert.deepEqual(normalized.general.standardFont, standard);
  assert.deepEqual(normalized.general.passwordFont, password);
  assert.notStrictEqual(normalized.general.standardFont, fallback.general.standardFont);
  assert.equal(displayFontFamily("default"), undefined);
  assert.equal(displayFontFamily("mono"), "var(--font-mono)");
  assert.equal(displayFontFamily("sans"), "system-ui, sans-serif");
  assert.equal(displayFontFamily("serif"), 'Georgia, "Times New Roman", serif');
});

test("document font transitions remove stale overrides and preserve base-size precedence", () => {
  const root = fakeRoot();
  root.properties.set("--font-mono", "synthetic-original-code-stack");
  assert.equal(applyDisplayFonts(root, standard, password, 14), 18);
  assert.equal(root.style.fontWeight, "700");
  assert.equal(root.style.fontStyle, "italic");
  assert.equal(root.dataset.passwordFont, "true");
  assert.equal(root.properties.get("--font-password-size"), "20px");
  assert.equal(root.properties.get("--font-password-weight"), "400");
  assert.equal(root.properties.get("--font-password-style"), "normal");
  assert.equal(applyDisplayFonts(root, { ...standard, size: 0 }, { ...password, size: 0 }, 16), 16);
  assert.equal(root.properties.get("--font-password-size"), "16px");
  assert.equal(applyDisplayFonts(root, { ...standard, size: 8 }, { ...password, size: 0 }, 20), 8);
  assert.equal(root.properties.get("--font-password-size"), "8px");
  assert.equal(
    applyDisplayFonts(root, { ...standard, enabled: false }, { ...password, enabled: false }, 17),
    17,
  );
  assert.equal(root.style.fontWeight, "");
  assert.equal(root.style.fontStyle, "");
  assert.equal(root.dataset.passwordFont, "false");
  for (const key of [
    "--font-standard",
    "--font-password",
    "--font-password-size",
    "--font-password-weight",
    "--font-password-style",
  ])
    assert(!root.properties.has(key), key);
  assert.equal(root.properties.get("--font-mono"), "synthetic-original-code-stack");
  for (const base of [0, 10, 21, 15.5, NaN, "16"])
    assert.equal(applyDisplayFonts(root, DEFAULT_DISPLAY_FONT, DEFAULT_DISPLAY_FONT, base), 14);
});

test("actual saved settings reload and independent resets preserve neighboring typography", async () => {
  const attachment = {
    family: "mono",
    customFamily: "",
    size: 32,
    sizeUnit: "px",
    bold: true,
    italic: true,
    underline: false,
    strikeout: false,
  };
  appSettings.updateGeneral("dataEditorFont", attachment);
  appSettings.updateGeneral("standardFont", { ...standard });
  appSettings.updateGeneral("passwordFont", { ...password });
  await appSettings.flush(true);
  let fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, standard);
  assert.deepEqual(get(fresh).general.passwordFont, password);
  assert.deepEqual(get(fresh).general.dataEditorFont, attachment);
  appSettings.updateGeneral("standardFont", { ...standard, enabled: false });
  await appSettings.flush(true);
  fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, { ...standard, enabled: false });
  assert.deepEqual(get(fresh).general.passwordFont, password);
  appSettings.updateGeneral("standardFont", { ...DEFAULT_DISPLAY_FONT });
  await appSettings.flush(true);
  fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(get(fresh).general.passwordFont, password);
  appSettings.updateGeneral("standardFont", { ...standard });
  appSettings.updateGeneral("passwordFont", { ...DEFAULT_DISPLAY_FONT });
  await appSettings.flush(true);
  fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, standard);
  assert.deepEqual(get(fresh).general.passwordFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(get(fresh).general.dataEditorFont, attachment);
  assert.notStrictEqual(get(fresh).general.standardFont, get(fresh).general.passwordFont);
});

test("actual settings document bootstrap applies and clears both font preferences", () => {
  const root = fakeRoot();
  globalThis.document = { documentElement: root, body: { style: {} } };
  const stop = appSettings.subscribe(() => applySettingsToDocument());
  appSettings.updateGeneral("fontSizes", {
    base: 16,
    secondary: 10,
    cardTitle: 13,
    cardPreview: 11,
  });
  appSettings.updateGeneral("standardFont", { ...standard });
  appSettings.updateGeneral("passwordFont", { ...password, size: 0 });
  assert.equal(root.style.fontSize, "18px");
  assert.equal(root.properties.get("--font-size-base"), "18px");
  assert.equal(root.properties.get("--font-password-size"), "18px");
  assert.equal(root.properties.get("--font-size-secondary"), "10px");
  appSettings.updateGeneral("standardFont", { ...standard, enabled: false });
  assert.equal(root.style.fontSize, "16px");
  assert.equal(root.properties.get("--font-password-size"), "16px");
  appSettings.updateGeneral("passwordFont", { ...DEFAULT_DISPLAY_FONT });
  assert.equal(root.dataset.passwordFont, "false");
  assert(!root.properties.has("--font-password-size"));
  assert(!root.properties.has("--font-standard"));
  assert.equal(root.style.fontWeight, "");
  assert.equal(root.properties.get("--font-size-cardTitle"), "13px");
  stop();
});

test("actual settings persistence and document bootstrap retain three independent local names", async () => {
  const root = fakeRoot();
  globalThis.document = { documentElement: root, body: { style: {} } };
  const stop = appSettings.subscribe(() => applySettingsToDocument());
  const localStandard = { ...standard, family: "custom", customFamily: "Segoe UI" };
  const localPassword = { ...password, family: "custom", customFamily: "Consolas" };
  const attachment = {
    family: "custom",
    customFamily: "思源宋体",
    size: 32,
    sizeUnit: "px",
    bold: false,
    italic: true,
    underline: false,
    strikeout: false,
  };
  appSettings.updateGeneral("standardFont", localStandard);
  appSettings.updateGeneral("passwordFont", localPassword);
  appSettings.updateGeneral("dataEditorFont", attachment);
  await appSettings.flush(true);
  const fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, localStandard);
  assert.deepEqual(get(fresh).general.passwordFont, localPassword);
  assert.deepEqual(get(fresh).general.dataEditorFont, attachment);
  assert.equal(root.properties.get("--font-standard"), '"Segoe UI", system-ui, sans-serif');
  assert.equal(root.properties.get("--font-password"), '"Consolas", system-ui, sans-serif');
  appSettings.updateGeneral("standardFont", { ...DEFAULT_DISPLAY_FONT });
  assert(!root.properties.has("--font-standard"));
  assert.equal(root.properties.get("--font-password"), '"Consolas", system-ui, sans-serif');
  assert.deepEqual(get(appSettings).general.dataEditorFont, attachment);
  stop();
});

test("fractional point fonts survive actual persistence and document bootstrap with independent resets", async () => {
  appSettings.updateGeneral("fontSizes", {
    base: 16,
    secondary: 10,
    cardTitle: 13,
    cardPreview: 11,
  });
  const root = fakeRoot();
  globalThis.document = { documentElement: root, body: { style: {} } };
  const stop = appSettings.subscribe(() => applySettingsToDocument());
  const pointStandard = { ...standard, size: 8.25, sizeUnit: "pt" };
  const pointPassword = { ...password, size: 8.123456789, sizeUnit: "pt" };
  const pointAttachment = {
    family: "serif",
    customFamily: "",
    size: 24,
    sizeUnit: "pt",
    bold: false,
    italic: true,
    underline: false,
    strikeout: false,
  };
  appSettings.updateGeneral("standardFont", pointStandard);
  appSettings.updateGeneral("passwordFont", pointPassword);
  appSettings.updateGeneral("dataEditorFont", pointAttachment);
  await appSettings.flush(true);
  let fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, pointStandard);
  assert.deepEqual(get(fresh).general.passwordFont, pointPassword);
  assert.deepEqual(get(fresh).general.dataEditorFont, pointAttachment);
  assert.equal(root.style.fontSize, "11px");
  assert.equal(root.properties.get("--font-size-base"), "11px");
  assert.equal(root.properties.get("--font-password-size"), "8.123456789pt");
  appSettings.updateGeneral("passwordFont", { ...pointPassword, size: 0 });
  assert.equal(root.properties.get("--font-password-size"), "11px");
  appSettings.updateGeneral("standardFont", { ...pointStandard, enabled: false });
  assert.equal(root.style.fontSize, "16px");
  assert.equal(root.properties.get("--font-password-size"), "16px");
  appSettings.updateGeneral("standardFont", { ...DEFAULT_DISPLAY_FONT });
  await appSettings.flush(true);
  fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(get(fresh).general.passwordFont, { ...pointPassword, size: 0 });
  assert.deepEqual(get(fresh).general.dataEditorFont, pointAttachment);
  appSettings.updateGeneral("passwordFont", { ...pointPassword, size: 15 });
  assert.equal(root.properties.get("--font-password-size"), "15pt");
  appSettings.updateGeneral("passwordFont", { ...DEFAULT_DISPLAY_FONT });
  assert(!root.properties.has("--font-password-size"));
  assert.equal(root.dataset.passwordFont, "false");
  stop();
});

test("attachment decorations persist every combination and reset independently through the actual settings store", async () => {
  const before = structuredClone(get(appSettings).general);
  const font = {
    ...before.dataEditorFont,
    family: "serif",
    size: 8.3,
    sizeUnit: "pt",
    bold: true,
    italic: true,
  };
  for (const underline of [false, true]) {
    for (const strikeout of [false, true]) {
      const next = { ...font, underline, strikeout };
      appSettings.updateGeneral("dataEditorFont", next);
      await appSettings.flush(true);
      const fresh = await freshNative(saved);
      assert.deepEqual(get(fresh).general.dataEditorFont, next);
      for (const key of ["standardFont", "passwordFont", "fontSizes", "dataEditorWordWrap"])
        assert.deepEqual(get(fresh).general[key], before[key]);
    }
  }
  appSettings.updateGeneral("dataEditorFont", { ...DEFAULT_APP_SETTINGS.general.dataEditorFont });
  await appSettings.flush(true);
  const fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.dataEditorFont, DEFAULT_APP_SETTINGS.general.dataEditorFont);
  for (const key of ["standardFont", "passwordFont", "fontSizes", "dataEditorWordWrap"])
    assert.deepEqual(get(fresh).general[key], before[key]);
});

test("display decorations retain strict legacy defaults and normalized independent fallbacks", () => {
  for (const underline of [false, true]) {
    for (const strikeout of [false, true]) {
      const fallback = { ...standard, underline, strikeout };
      const decoration = underline
        ? strikeout
          ? "underline line-through"
          : "underline"
        : strikeout
          ? "line-through"
          : "none";
      assert.equal(displayFontTextDecoration(fallback), decoration);
      assert.deepEqual(normalizeDisplayFont({}, fallback), fallback);
      for (const key of ["underline", "strikeout"]) {
        for (const value of [undefined, null, 0, 1, "true", "false", "underline", [], {}]) {
          assert.deepEqual(normalizeDisplayFont({ [key]: value }, fallback), fallback);
        }
        assert.equal(
          normalizeDisplayFont({ [key]: !fallback[key] }, fallback)[key],
          !fallback[key],
        );
      }
      assert.notStrictEqual(normalizeDisplayFont(fallback), fallback);
    }
  }
  assert.deepEqual(
    normalizeDisplayFont(null, { ...DEFAULT_DISPLAY_FONT, underline: "true", strikeout: 1 }),
    DEFAULT_DISPLAY_FONT,
  );
});

test("display decoration projection applies independent lines follows disabled password override and retires all tokens", () => {
  const root = fakeRoot();
  root.properties.set("--font-mono", "synthetic-original-code-stack");
  for (const underline of [false, true]) {
    for (const strikeout of [false, true]) {
      const ui = { ...standard, underline, strikeout };
      const decoration = displayFontTextDecoration(ui);
      for (const passwordUnderline of [false, true]) {
        for (const passwordStrikeout of [false, true]) {
          const secret = {
            ...password,
            underline: passwordUnderline,
            strikeout: passwordStrikeout,
          };
          assert.equal(applyDisplayFonts(root, ui, secret, 14), 18);
          assert.equal(root.dataset.standardFontDecorated, String(underline || strikeout));
          assert.equal(root.properties.get("--font-standard-decoration"), decoration);
          assert.equal(
            root.properties.get("--font-standard-link-decoration"),
            strikeout ? "underline line-through" : "underline",
          );
          assert.equal(
            root.properties.get("--font-password-decoration"),
            displayFontTextDecoration(secret),
          );
          applyDisplayFonts(root, ui, { ...secret, enabled: false }, 14);
          assert.equal(root.dataset.passwordFont, "false");
          assert(!root.properties.has("--font-password-decoration"));
          assert.equal(root.properties.get("--font-standard-decoration"), decoration);
          applyDisplayFonts(root, { ...ui, enabled: false }, secret, 14);
          assert.equal(root.dataset.standardFontDecorated, "false");
          assert(!root.properties.has("--font-standard-decoration"));
          assert(!root.properties.has("--font-standard-link-decoration"));
          assert.equal(
            root.properties.get("--font-password-decoration"),
            displayFontTextDecoration(secret),
          );
        }
      }
    }
  }
  applyDisplayFonts(root, DEFAULT_DISPLAY_FONT, DEFAULT_DISPLAY_FONT, 14);
  for (const key of [
    "--font-standard-decoration",
    "--font-standard-link-decoration",
    "--font-password-decoration",
  ])
    assert(!root.properties.has(key), key);
  assert.equal(root.dataset.standardFontDecorated, "false");
  assert.equal(root.dataset.passwordFont, "false");
  assert.equal(root.properties.get("--font-mono"), "synthetic-original-code-stack");
});

test("all display style pairs survive actual settings persistence bootstrap and independent resets", async () => {
  const root = fakeRoot();
  globalThis.document = { documentElement: root, body: { style: {} } };
  const stop = appSettings.subscribe(() => applySettingsToDocument());
  const before = structuredClone(get(appSettings).general);
  for (const underline of [false, true]) {
    for (const strikeout of [false, true]) {
      for (const passwordUnderline of [false, true]) {
        for (const passwordStrikeout of [false, true]) {
          const ui = { ...standard, size: 8.25, sizeUnit: "pt", underline, strikeout };
          const secret = {
            ...password,
            size: 0,
            underline: passwordUnderline,
            strikeout: passwordStrikeout,
          };
          appSettings.updateGeneral("standardFont", ui);
          appSettings.updateGeneral("passwordFont", secret);
          await appSettings.flush(true);
          const fresh = await freshNative(saved);
          assert.deepEqual(get(fresh).general.standardFont, ui);
          assert.deepEqual(get(fresh).general.passwordFont, secret);
          assert.equal(
            root.properties.get("--font-standard-decoration"),
            displayFontTextDecoration(ui),
          );
          assert.equal(
            root.properties.get("--font-password-decoration"),
            displayFontTextDecoration(secret),
          );
          assert.equal(root.properties.get("--font-password-size"), "11px");
          for (const key of ["dataEditorFont", "dataEditorWordWrap", "fontSizes"])
            assert.deepEqual(get(fresh).general[key], before[key]);
        }
      }
    }
  }
  const paired = structuredClone(get(appSettings).general);
  appSettings.updateGeneral("standardFont", { ...paired.standardFont, enabled: false });
  assert.equal(root.dataset.standardFontDecorated, "false");
  assert.equal(get(appSettings).general.standardFont.underline, true);
  assert.equal(get(appSettings).general.standardFont.strikeout, true);
  appSettings.updateGeneral("standardFont", { ...DEFAULT_DISPLAY_FONT });
  await appSettings.flush(true);
  let fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, DEFAULT_DISPLAY_FONT);
  assert.deepEqual(get(fresh).general.passwordFont, paired.passwordFont);
  appSettings.updateGeneral("standardFont", paired.standardFont);
  appSettings.updateGeneral("passwordFont", { ...DEFAULT_DISPLAY_FONT });
  await appSettings.flush(true);
  fresh = await freshNative(saved);
  assert.deepEqual(get(fresh).general.standardFont, paired.standardFont);
  assert.deepEqual(get(fresh).general.passwordFont, DEFAULT_DISPLAY_FONT);
  assert(!root.properties.has("--font-password-decoration"));
  for (const key of ["dataEditorFont", "dataEditorWordWrap", "fontSizes"])
    assert.deepEqual(get(fresh).general[key], before[key]);
  stop();
});

test("actual cross-window storage updates retain font fallbacks without object aliasing", async () => {
  delete globalThis.__TAURI_INTERNALS__;
  await appSettings.initialize();
  const root = fakeRoot();
  globalThis.document = { documentElement: root, body: { style: {} } };
  const stop = appSettings.subscribe(() => applySettingsToDocument());
  const next = structuredClone(DEFAULT_APP_SETTINGS);
  next.general.standardFont = { ...standard, size: 17, underline: true, strikeout: true };
  next.general.passwordFont = { ...password, size: 19, underline: false, strikeout: true };
  for (const callback of events.get("storage") ?? [])
    callback({ key: storageKey, newValue: JSON.stringify(next) });
  assert.deepEqual(get(appSettings).general.standardFont, next.general.standardFont);
  assert.deepEqual(get(appSettings).general.passwordFont, next.general.passwordFont);
  assert.equal(root.style.fontSize, "17px");
  assert.equal(root.properties.get("--font-password-size"), "19px");
  assert.equal(root.properties.get("--font-standard-decoration"), "underline line-through");
  assert.equal(root.properties.get("--font-password-decoration"), "line-through");
  for (const callback of events.get("storage") ?? [])
    callback({
      key: storageKey,
      newValue: JSON.stringify({
        general: {
          standardFont: { size: "20", enabled: "false", underline: "false", strikeout: null },
          passwordFont: null,
        },
      }),
    });
  assert.deepEqual(get(appSettings).general.standardFont, next.general.standardFont);
  assert.deepEqual(get(appSettings).general.passwordFont, next.general.passwordFont);
  assert.equal(root.properties.get("--font-standard-decoration"), "underline line-through");
  assert.equal(root.properties.get("--font-password-decoration"), "line-through");
  assert.notStrictEqual(
    get(appSettings).general.standardFont,
    get(appSettings).general.passwordFont,
  );
  stop();
});
