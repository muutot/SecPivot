import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const menus = await import("../src/lib/utils/menu-items.ts");
const grouped = await import("../src/lib/utils/entry-grouped-menu.ts");
const commands = await import("../src/lib/utils/autotype-commands.ts");
const expiry = await import("../src/lib/utils/expiry-find.ts");
const recipes = [
  ...commands.ADVANCED_AUTOTYPE_COMMANDS,
  ...commands.ADVANCED_AUTOTYPE_OTP_COMMANDS,
];
const e = {
  uuid: "opaque",
  groupUuid: "Root",
  username: "synthetic",
  password: "synthetic",
  url: "https://example.invalid/",
  hasTotp: true,
};
function unique(items, id) {
  const found = items.filter((x) => x.id === id);
  assert.equal(found.length, 1, id);
  return found[0];
}
test("grouped entry menu fixed direct catalogs and compact top-level count in both locales", () => {
  for (const locale of ["en", "zh"])
    for (const selectedCount of [1, 4]) {
      const items = menus.buildEntryMenuItems({
        entry: e,
        selectedCount,
        isDesktop: true,
        showAdvAutoTypeCommands: true,
        locale,
      });
      assert.equal(items.length, selectedCount === 1 ? 12 : 15);
      const copy = unique(items, "entry-copy-values"),
        auto = unique(items, "entry-autotype-menu");
      assert.deepEqual(
        copy.children.map((x) => x.id),
        ["copy-username", "copy-password", "copy-url"],
      );
      assert.deepEqual(
        auto.children.map((x) => x.id),
        ["autotype", "autotype-password", "autotype-advanced", "tcato"],
      );
      assert.deepEqual(
        unique(auto.children, "autotype-advanced").children.map((x) => x.id),
        recipes.map((x) => x.id),
      );
      assert.equal(copy.disabled, false);
      assert.equal(auto.disabled, false);
      for (const recipe of recipes) assert(grouped.enabledEntryGroupedAction(items, recipe.id));
      for (const id of [
        "copy-username",
        "copy-password",
        "copy-url",
        "autotype",
        "autotype-password",
        "tcato",
      ])
        assert(grouped.enabledEntryGroupedAction(items, id));
    }
});
test("copy and Auto-Type capabilities remain independently authorized over complete binary matrix", () => {
  for (const desktop of [false, true])
    for (const copy of [false, true])
      for (const input of [false, true])
        for (const tcato of [false, true])
          for (const advanced of [false, true])
            for (const otp of [false, true])
              for (const hotp of [false, true]) {
                const items = menus.buildEntryMenuItems({
                  entry: { ...e, hasTotp: otp },
                  selectedCount: 1,
                  isDesktop: desktop,
                  canCopyValues: copy,
                  canAutoType: input,
                  canTcato: tcato,
                  canAutoTypeHotp: hotp,
                  showAdvAutoTypeCommands: advanced,
                  locale: "en",
                });
                for (const id of ["copy-username", "copy-password", "copy-url"])
                  assert.equal(grouped.enabledEntryGroupedAction(items, id), copy, id);
                for (const id of ["autotype", "autotype-password"])
                  assert.equal(grouped.enabledEntryGroupedAction(items, id), input, id);
                assert.equal(grouped.enabledEntryGroupedAction(items, "tcato"), desktop && tcato);
                for (const c of commands.ADVANCED_AUTOTYPE_COMMANDS)
                  assert.equal(
                    grouped.enabledEntryGroupedAction(items, c.id),
                    advanced && input,
                    c.id,
                  );
                assert.equal(
                  grouped.enabledEntryGroupedAction(items, "autotype-advanced-totp"),
                  advanced && input && otp,
                );
                assert.equal(
                  grouped.enabledEntryGroupedAction(items, "autotype-advanced-hotp"),
                  advanced && input && otp && hotp,
                );
                const parent = unique(items, "entry-autotype-menu");
                assert.equal(parent.disabled, !(input || (desktop && tcato)));
              }
});
test("native password menu never reads renderer password; username URL emptiness remains independent", () => {
  const entry = { uuid: "opaque", username: "", url: "", hasTotp: false };
  Object.defineProperty(entry, "password", {
    get() {
      throw Error("renderer password touched");
    },
  });
  const items = menus.buildEntryMenuItems({
    entry,
    selectedCount: 1,
    isDesktop: true,
    locale: "en",
  });
  assert(grouped.enabledEntryGroupedAction(items, "copy-password"));
  assert.equal(grouped.enabledEntryGroupedAction(items, "copy-username"), false);
  assert.equal(grouped.enabledEntryGroupedAction(items, "copy-url"), false);
  const empty = menus.buildEntryMenuItems({
    entry: { uuid: "opaque" },
    selectedCount: 1,
    isDesktop: false,
    locale: "en",
  });
  assert(unique(empty, "entry-copy-values").disabled);
});
test("every grouped path refuses duplicate disabled missing misplaced nested terminal ancestors", () => {
  for (const id of ["copy-password", "autotype", ...recipes.map((x) => x.id)])
    for (const defect of ["disabled", "duplicate", "missing", "misplaced", "terminalChildren"])
      for (let level = 0; level < grouped.entryGroupedMenuPath(id).length; level++) {
        const items = menus.buildEntryMenuItems({
            entry: e,
            selectedCount: 1,
            isDesktop: true,
            showAdvAutoTypeCommands: true,
            locale: "en",
          }),
          path = grouped.entryGroupedMenuPath(id);
        let current = items;
        for (let i = 0; i < level; i++) current = unique(current, path[i]).children;
        const item = unique(current, path[level]);
        if (defect === "disabled") item.disabled = true;
        if (defect === "duplicate") current.push({ ...item });
        if (defect === "missing") current.splice(current.indexOf(item), 1);
        if (defect === "misplaced") {
          current.splice(current.indexOf(item), 1);
          current.push({ id: "arbitrary", children: [item] });
        }
        if (defect === "terminalChildren") {
          if (level !== path.length - 1) continue;
          item.children = [{ id: "arbitrary" }];
        }
        assert.equal(
          grouped.enabledEntryGroupedAction(items, id),
          false,
          id + "/" + defect + "/" + level,
        );
      }
});
test("arbitrary parent malformed recipe and broad prefix IDs never execute", () => {
  for (const id of [
    "entry-copy-values",
    "entry-autotype-menu",
    "autotype-advanced",
    "autotype-advanced-password-extra",
    "AUTOTYPE",
    "copy-password-extra",
    "tcato-extra",
  ]) {
    assert.equal(grouped.entryGroupedMenuPath(id), null);
    assert.equal(grouped.enabledEntryGroupedAction([], id), false);
  }
});
test("nine fixed expiry cascade leaves and two independent report leaves expose visible selected check", () => {
  for (const locale of ["en", "zh"])
    for (const range of expiry.EXPIRY_FIND_ACTIONS.map((x) => x.id))
      for (const report of [null, "lastModified", "large"]) {
        const items = menus.buildToolbarMenuItems({
          locale,
          detailVisible: true,
          busy: false,
          canSearch: true,
          canFindExpiry: true,
          selectedExpiryRange: range,
          canFindLastModified: true,
          canFindLargeEntries: true,
          selectedEntryReport: report,
        });
        const children = unique(items, "search").children;
        const leaves = unique(children, "search-expiry").children;
        assert.deepEqual(
          leaves.map((x) => x.id),
          expiry.EXPIRY_FIND_ACTIONS.map((x) => "find-expiry-" + x.id),
        );
        for (const leaf of leaves) {
          const selected = leaf.id === "find-expiry-" + range;
          assert.equal(leaf.checked, selected);
          assert.equal(leaf.icon, "clock");
          assert.equal(leaf.disabled, false);
        }
        for (const [id, kind, icon] of [
          ["find-last-modified", "lastModified", "clock"],
          ["find-large-entries", "large", "database"],
        ]) {
          const leaf = unique(children, id);
          assert.equal(leaf.checked, report === kind);
          assert.equal(leaf.icon, report === kind ? "check" : icon);
          assert.equal(leaf.disabled, false);
        }
      }
});
test("expiry report capabilities stay independent and all ancestor gates propagate busy search refusal", () => {
  for (const busy of [false, true])
    for (const canSearch of [false, true])
      for (const canFindExpiry of [false, true])
        for (const modified of [false, true])
          for (const large of [false, true]) {
            const items = menus.buildToolbarMenuItems({
              locale: "en",
              detailVisible: true,
              busy,
              canSearch,
              canFindExpiry,
              canFindLastModified: modified,
              canFindLargeEntries: large,
            });
            const parent = unique(items, "search"),
              children = parent.children,
              range = unique(children, "search-expiry");
            assert.equal(parent.disabled, !canSearch || busy);
            assert.equal(range.disabled, !canSearch || busy || !canFindExpiry);
            for (const leaf of range.children) assert.equal(leaf.disabled, range.disabled);
            assert.equal(
              unique(children, "find-last-modified").disabled,
              !canSearch || busy || !modified,
            );
            assert.equal(
              unique(children, "find-large-entries").disabled,
              !canSearch || busy || !large,
            );
          }
});
