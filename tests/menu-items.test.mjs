import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { register } from "node:module";

register("./helpers/lib-alias-loader.mjs", import.meta.url);

const { buildBlankMenuItems, buildEntryMenuItems, buildToolbarMenuItems } =
  await import("../src/lib/utils/menu-items.ts");

const baseEntry = { username: "u", password: "p", url: "https://x", favorite: false };
const zh = { locale: "zh-CN" };
const entryActionItems = (items) =>
  items.flatMap((item) =>
    item.id === "entry-copy-values" || item.id === "entry-autotype-menu"
      ? [item, ...item.children]
      : [item],
  );

describe("buildEntryMenuItems", () => {
  it("offers one single/batch duplication command and gates native readonly or busy sessions", () => {
    for (const locale of ["en", "zh-CN"])
      for (const selectedCount of [1, 3]) {
        for (const isDesktop of [false, true])
          for (const canDuplicate of [false, true]) {
            const items = buildEntryMenuItems({
              entry: baseEntry,
              selectedCount,
              isDesktop,
              canDuplicate,
              locale,
            });
            const copies = items.filter((item) => item.id === "duplicate");
            assert.equal(copies.length, 1);
            assert.equal(copies[0].disabled, !isDesktop || !canDuplicate);
            if (selectedCount > 1) assert.match(copies[0].label, /3/);
          }
      }
  });
  it("offers explicit permanent entry and selection actions in both locales", () => {
    for (const locale of ["en", "zh-CN"]) {
      for (const selectedCount of [1, 3]) {
        const items = buildEntryMenuItems({
          entry: baseEntry,
          selectedCount,
          isDesktop: true,
          locale,
        });
        assert.equal(items.find((i) => i.id === "delete-permanently").destructive, true);
        const selection = items.find((i) => i.id === "delete-selected-permanently");
        assert.equal(Boolean(selection), selectedCount > 1);
        if (selection) {
          assert.equal(selection.destructive, true);
          assert.match(selection.label, /\(3\)/);
        }
      }
    }
  });
  it("switches to multi-select items when several rows are selected", () => {
    const single = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 1,
      isDesktop: true,
      ...zh,
    });
    const multi = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 3,
      isDesktop: true,
      ...zh,
    });
    const ids = (items) => items.map((item) => item.id);

    assert.ok(!ids(single).includes("edit-selected"));
    assert.ok(ids(multi).includes("edit-selected"));
    assert.ok(ids(multi).includes("delete-selected"));
    // Labels carry the selection count.
    const editSelected = multi.find((item) => item.id === "edit-selected");
    assert.match(editSelected.label, /\(3\)/);
  });

  it("disables desktop-only actions outside Tauri", () => {
    const items = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 1,
      isDesktop: false,
      ...zh,
    });
    const disabledIds = entryActionItems(items)
      .filter((item) => item.disabled)
      .map((item) => item.id);
    assert.ok(disabledIds.includes("tcato"));
    assert.ok(disabledIds.includes("download-favicon"));
    assert.ok(!disabledIds.includes("copy-password"), "browser demo has demo passwords");
  });

  it("disables copy actions for empty fields", () => {
    const items = buildEntryMenuItems({
      entry: { username: "", password: "", url: "", favorite: false },
      selectedCount: 1,
      isDesktop: true,
      ...zh,
    });
    const disabledIds = entryActionItems(items)
      .filter((item) => item.disabled)
      .map((item) => item.id);
    assert.ok(disabledIds.includes("copy-username"));
    assert.ok(disabledIds.includes("copy-url"));
  });

  it("offers KeePass-style Data Exchange, desktop-only", () => {
    const desktop = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 1,
      isDesktop: true,
      ...zh,
    });
    const exchange = desktop.find((item) => item.id === "data-exchange");
    assert.equal(exchange.label, "数据交换");
    assert.deepEqual(
      exchange.children.map((child) => child.id),
      ["exchange-copy-encrypted", "exchange-copy", "exchange-paste"],
    );
    // Copy is available for a multi-selection (KeePass copies the selection).
    const multi = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 3,
      isDesktop: true,
      locale: "en",
    });
    const multiExchange = multi.find((item) => item.id === "data-exchange");
    assert.equal(multiExchange.label, "Data Exchange");
    assert.equal(
      multiExchange.children.find((child) => child.id === "exchange-copy").label,
      "Copy Entry (Unencrypted)",
    );
    // The exchange is a binary clipboard format: no browser fallback.
    const browser = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 1,
      isDesktop: false,
      ...zh,
    });
    assert.equal(browser.find((item) => item.id === "data-exchange").disabled, true);
  });

  it("labels favorite by current state", () => {
    const fav = buildEntryMenuItems({
      entry: { ...baseEntry, favorite: true },
      selectedCount: 1,
      isDesktop: true,
      ...zh,
    }).find((item) => item.id === "favorite");
    assert.equal(fav.label, "取消收藏");
  });

  it("renders English labels for the en locale", () => {
    const items = buildEntryMenuItems({
      entry: baseEntry,
      selectedCount: 3,
      isDesktop: true,
      locale: "en",
    });
    const byId = Object.fromEntries(entryActionItems(items).map((item) => [item.id, item]));
    assert.equal(byId["edit-selected"].label, "Edit selected entries (3)");
    assert.equal(byId.edit.label, "Edit entry");
    assert.equal(byId.tcato.label, "Fill with TCATO overlay");
  });
});

describe("buildBlankMenuItems", () => {
  it("disables select-all on an empty list and save when clean/read-only", () => {
    const items = buildBlankMenuItems({ hasVisibleEntries: false, canSave: true, ...zh });
    const byId = Object.fromEntries(items.map((item) => [item.id, item]));
    assert.equal(byId["select-all"].disabled, true);
    assert.equal(byId.save.disabled, false);

    const noSave = buildBlankMenuItems({ hasVisibleEntries: true, canSave: false, ...zh });
    const byId2 = Object.fromEntries(noSave.map((item) => [item.id, item]));
    assert.equal(byId2["select-all"].disabled, false);
    assert.equal(byId2.save.disabled, true);
  });

  it("keeps import/export out of the blank menu (they live in the toolbar)", () => {
    const ids = buildBlankMenuItems({ hasVisibleEntries: true, canSave: false, ...zh }).map(
      (item) => item.id,
    );
    assert.ok(!ids.some((id) => id.startsWith("import-")));
    assert.ok(!ids.some((id) => id.startsWith("export-")));
    assert.ok(!ids.includes("lock"));
    assert.ok(ids.includes("save-to-remote"));
  });
});

describe("buildToolbarMenuItems", () => {
  it("reflects saved details visibility in the View checkbox independently of transient collapse", () => {
    const shown = buildToolbarMenuItems({
      detailVisible: false,
      showDetailOnSelect: true,
      busy: false,
      ...zh,
    });
    const toggle = shown
      .find((item) => item.id === "view")
      .children.find((item) => item.id === "toggle-detail");
    assert.equal(toggle.label, "显示详情面板");
    assert.equal(toggle.checked, true);
    assert.equal(toggle.icon, "check");
    assert.equal(
      shown.some((item) => item.id === "toggle-detail"),
      false,
    );

    const hidden = buildToolbarMenuItems({
      detailVisible: true,
      showDetailOnSelect: false,
      busy: false,
      ...zh,
    });
    const hiddenToggle = hidden
      .find((item) => item.id === "view")
      .children.find((item) => item.id === "toggle-detail");
    assert.equal(hiddenToggle.label, "显示详情面板");
    assert.equal(hiddenToggle.checked, false);
    assert.equal(hiddenToggle.icon, "eye");
  });

  it("disables the security report while busy", () => {
    const items = buildToolbarMenuItems({ detailVisible: true, busy: true, ...zh });
    assert.equal(items.find((item) => item.id === "security-report").disabled, true);
  });

  it("offers import and export as cascades with every source exactly once", () => {
    for (const canExportKdbx of [undefined, false, true]) {
      const items = buildToolbarMenuItems({
        detailVisible: true,
        busy: false,
        canExportKdbx,
        ...zh,
      });
      const byId = Object.fromEntries(items.map((item) => [item.id, item]));
      assert.equal(items.filter((item) => item.id === "import").length, 1);
      assert.equal(items.filter((item) => item.id === "export").length, 1);

      const importIds = byId["import"].children.map((child) => child.id);
      assert.equal(importIds.length, 5);
      assert.ok(importIds.includes("import-1password") && importIds.includes("import-1pux"));
      assert.deepEqual([...new Set(importIds)], importIds);

      const exportIds = byId["export"].children.map((child) => child.id);
      assert.deepEqual(exportIds, ["export-csv", "export-xml", "export-kdbx", "export-emergency"]);
      assert.deepEqual([...new Set(exportIds)], exportIds);
      for (const child of byId["export"].children) {
        assert.equal(Boolean(child.disabled), child.id === "export-kdbx" && !canExportKdbx);
      }
    }
  });

  it("renders English labels for the en locale", () => {
    const items = buildToolbarMenuItems({ detailVisible: true, busy: false, locale: "en" });
    const byId = Object.fromEntries(items.map((item) => [item.id, item]));
    assert.equal(
      byId.view.children.find((item) => item.id === "toggle-detail").label,
      "Show detail pane",
    );
    assert.equal(byId.lock.label, "Lock database");
    assert.equal(
      byId["import"].children.find((child) => child.id === "import-1password").label,
      "Import 1Password (1PIF)",
    );
  });

  it("offers KeePass large-entries lookup next to expired entries", () => {
    const items = buildToolbarMenuItems({ detailVisible: true, busy: false, ...zh });
    const ids = items.map((item) => item.id);
    assert.ok(ids.includes("large-entries"));
    // KeePass places Find commands with the maintenance tools; keep it
    // adjacent to the expired-entries item in the overflow menu.
    assert.ok(ids.indexOf("large-entries") === ids.indexOf("expired-entries") + 1);
    // Not pinned to the toolbar by default (no toolbarItems key).
    const filtered = buildToolbarMenuItems({
      detailVisible: true,
      busy: false,
      ...zh,
      toolbarItems: {
        saveAs: false,
        toggleDetail: false,
        securityReport: false,
        similarPasswords: false,
        hibpCheck: false,
        importMenu: false,
        exportMenu: false,
        expiredEntries: false,
        clearHistory: false,
        dbSettings: false,
        appSettings: false,
      },
    });
    assert.ok(filtered.some((item) => item.id === "large-entries"));
  });
});
