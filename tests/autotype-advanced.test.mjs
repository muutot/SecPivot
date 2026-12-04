import assert from "node:assert/strict";
import { register, createRequire } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let persisted = {};
const calls = [];
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    calls.push({ command, args });
    if (command === "set_config") return (persisted = structuredClone(args.config));
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
const { normalizeAutoTypeCtxFlags, AUTOTYPE_PICKER_COLUMNS } =
  await import("../src/lib/utils/autotype-picker-columns.ts");
const {
  ADVANCED_AUTOTYPE_COMMANDS,
  ADVANCED_AUTOTYPE_OTP_COMMANDS,
  advancedAutoTypeSequence,
  advancedAutoTypeOtpKind,
} = await import("../src/lib/utils/autotype-commands.ts");
const { buildEntryMenuItems } = await import("../src/lib/utils/menu-items.ts");
after(() => appSettings.destroy());
const ts = createRequire(import.meta.url)("typescript");
function functions(file, names, context) {
  const script = readFileSync(file, "utf8").match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("component.ts", script, ts.ScriptTarget.Latest, true);
  const declarations = names
    .map((name) => {
      const node = ast.statements.find(
        (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
      );
      assert(node, name);
      return node.getText(ast);
    })
    .join("\n");
  runInNewContext(
    ts.transpileModule(declarations, { compilerOptions: { target: ts.ScriptTarget.ES2022 } })
      .outputText,
    context,
  );
}

test("advanced recipes match all eight fixed official sequences and OTP has separate native kinds", () => {
  const expected = [
    "{USERNAME}",
    "{USERNAME}{ENTER}",
    "{PASSWORD}",
    "{PASSWORD}{ENTER}",
    "{USERNAME}{TAB}{PASSWORD}",
    "{USERNAME}{TAB}{PASSWORD}{ENTER}",
    "{USERNAME}{TAB}{TAB}{PASSWORD}",
    "{USERNAME}{TAB}{TAB}{PASSWORD}{ENTER}",
  ];
  assert.deepEqual(
    ADVANCED_AUTOTYPE_COMMANDS.map((command) => command.sequence),
    expected,
  );
  for (const command of ADVANCED_AUTOTYPE_COMMANDS)
    assert.equal(advancedAutoTypeSequence(command.id), command.sequence);
  assert.equal(advancedAutoTypeSequence("foreign"), undefined);
  assert.deepEqual(
    ADVANCED_AUTOTYPE_OTP_COMMANDS.map((command) => advancedAutoTypeOtpKind(command.id)),
    ["hotp", "totp"],
  );
  for (const command of ADVANCED_AUTOTYPE_OTP_COMMANDS)
    assert.equal(advancedAutoTypeSequence(command.id), undefined);
});

test("picker column masks cover all 128 bit combinations and strict invalid input", () => {
  assert.deepEqual(
    AUTOTYPE_PICKER_COLUMNS.map((column) => column.bit),
    [2, 8, 16, 32, 64],
  );
  for (let mask = 0; mask < 128; mask++) {
    const expected =
      1 + [2, 8, 16, 32, 64].filter((bit) => (mask & bit) !== 0).reduce((sum, bit) => sum + bit, 0);
    assert.equal(normalizeAutoTypeCtxFlags(mask), expected);
    assert.equal(
      normalizeSettings({ general: { autoTypeCtxFlags: mask } }).general.autoTypeCtxFlags,
      expected,
    );
  }
  for (const value of [undefined, null, true, false, "43", [], {}, -1, 128, 1.5, NaN, Infinity])
    assert.equal(normalizeAutoTypeCtxFlags(value), 43);
});

test("advanced availability and columns survive actual settings writes and reloads", async () => {
  assert.equal(DEFAULT_APP_SETTINGS.general.showAdvAutoTypeCommands, false);
  assert.equal(DEFAULT_APP_SETTINGS.general.autoTypeCtxFlags, 43);
  for (const value of [null, 0, "true", [], {}])
    assert.equal(
      normalizeSettings({ general: { showAdvAutoTypeCommands: value } }).general
        .showAdvAutoTypeCommands,
      false,
    );
  for (const [showAdvAutoTypeCommands, autoTypeCtxFlags] of [
    [true, 127],
    [false, 0],
    [true, 43],
  ]) {
    appSettings.updateGeneral("showAdvAutoTypeCommands", showAdvAutoTypeCommands);
    appSettings.updateGeneral("autoTypeCtxFlags", autoTypeCtxFlags);
    await appSettings.flush(true);
    await appSettings.initialize();
    assert.equal(get(appSettings).general.showAdvAutoTypeCommands, showAdvAutoTypeCommands);
    assert.equal(
      get(appSettings).general.autoTypeCtxFlags,
      normalizeAutoTypeCtxFlags(autoTypeCtxFlags),
    );
  }
});

test("actual advanced entry menu honors visibility, desktop, replay and HOTP write availability", () => {
  for (const enabled of [false, true])
    for (const canAutoType of [false, true])
      for (const hasTotp of [false, true])
        for (const canAutoTypeHotp of [false, true]) {
          const menu = buildEntryMenuItems({
            entry: { uuid: "entry", username: "user", url: "", hasTotp },
            selectedCount: 1,
            isDesktop: true,
            canAutoType,
            canAutoTypeHotp,
            showAdvAutoTypeCommands: enabled,
            locale: "en",
          });
          const autoType = menu.find((item) => item.id === "entry-autotype-menu");
          assert(autoType);
          const advanced = autoType.children.find((item) => item.id === "autotype-advanced");
          assert.equal(Boolean(advanced), enabled);
          if (!advanced) continue;
          assert.equal(advanced.children.length, 10);
          for (const child of advanced.children) {
            const kind = advancedAutoTypeOtpKind(child.id);
            assert.equal(
              child.disabled,
              !canAutoType || Boolean(kind && (!hasTotp || (kind === "hotp" && !canAutoTypeHotp))),
            );
            assert(!JSON.stringify(child).includes("{HMACOTP}"));
          }
        }
});

test("actual picker settings change only the selected bit and preserve mandatory title", () => {
  for (const bit of [2, 8, 16, 32, 64])
    for (const checked of [false, true]) {
      const writes = [];
      const context = {
        flags: 43,
        normalizeAutoTypeCtxFlags,
        appSettings: { updateGeneral: (key, value) => writes.push({ [key]: value }) },
      };
      functions("src/lib/components/settings/AutoTypePickerColumns.svelte", ["change"], context);
      context.change(bit, checked);
      assert.equal(writes.length, 1);
      assert.equal(Boolean(writes[0].autoTypeCtxFlags & bit), checked);
      assert.equal(writes[0].autoTypeCtxFlags & 1, 1);
      assert.equal(writes[0].autoTypeCtxFlags & 4, 0);
    }
});

test("actual OTP page feedback retains the captured view and epoch for every completion status", async () => {
  for (const status of ["completed", "cancelled", "failed", "rejected"])
    for (const stale of ["none", "view", "epoch"]) {
      const notices = [];
      let settle;
      let epoch = "original";
      const context = {
        sessionView: {
          capture: () => ({ sessionId: "origin" }),
          isCurrent: () => stale !== "view",
        },
        vault: {
          getSessionEpoch: () => epoch,
          callInSession: (id, operation) => {
            assert.equal(id, "origin");
            return operation();
          },
          autoTypeOtp: (uuid, kind) => {
            assert.equal(uuid, "entry");
            assert.equal(kind, "hotp");
            return new Promise((resolve, reject) => {
              settle = () => (status === "rejected" ? reject(Error("synthetic")) : resolve(status));
            });
          },
        },
        settings: { general: { language: "en" } },
        t: (_lang, key) => key,
        flash: (...args) => notices.push(args),
      };
      functions("src/routes/+page.svelte", ["runAutoTypeOtp"], context);
      const pending = context.runAutoTypeOtp({ uuid: "entry" }, "hotp");
      if (stale === "epoch") epoch = "replacement";
      settle();
      await pending;
      assert.equal(notices.length, stale === "none" ? 1 : 0);
      if (notices.length)
        assert.equal(
          notices[0][0],
          status === "completed"
            ? "page.minimizedHint"
            : status === "cancelled"
              ? "autoType.otpCancelled"
              : "autoType.otpFailed",
        );
    }
});
