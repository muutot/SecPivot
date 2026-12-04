import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { parse } from "svelte/compiler";
import ts from "typescript";

const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const tree = parse(page, { modern: true });
const settings = readFileSync(
  new URL("../src/lib/components/settings/DetailLayoutSettings.svelte", import.meta.url),
  "utf8",
);

function findNodes(root, predicate) {
  const found = [];
  function visit(node) {
    if (!node || typeof node !== "object") return;
    if (predicate(node)) found.push(node);
    for (const [key, value] of Object.entries(node)) {
      if (key === "parent") continue;
      if (Array.isArray(value)) value.forEach(visit);
      else if (value && typeof value === "object") visit(value);
    }
  }
  visit(root);
  return found;
}

function attribute(node, name, type = "Attribute") {
  const matches = node.attributes.filter((item) => item.name === name && item.type === type);
  assert.equal(matches.length, 1, `Unique ${node.name}/${type}/${name}`);
  return matches[0];
}

function classText(node) {
  const value = node.attributes?.find(
    (item) => item.name === "class" && item.type === "Attribute",
  )?.value;
  return Array.isArray(value)
    ? value
        .filter((item) => item.type === "Text")
        .map((item) => item.data)
        .join("")
    : "";
}

function element(className) {
  const matches = findNodes(
    tree.fragment,
    (node) => node.type === "RegularElement" && classText(node).split(/\s+/).includes(className),
  );
  assert.equal(matches.length, 1, `Unique complete ${className} element`);
  return matches[0];
}

function expression(attr) {
  const node = attr.expression ?? attr.value?.expression ?? attr.value?.[0]?.expression;
  assert.ok(
    node && Number.isInteger(node.start) && Number.isInteger(node.end),
    "Complete expression",
  );
  return page.slice(node.start, node.end);
}

function evaluate(attr, layout) {
  const source = ts.transpileModule(`const value = ${expression(attr)};`, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
  }).outputText;
  return new Function("layout", `${source}\nreturn value;`)(layout);
}

const styleMatch = page.match(/<style>([^]*?)<\/style>/);
assert.ok(styleMatch, "Complete Page style");
const style = styleMatch[1];
const mobileStart = style.indexOf("@media (max-width: 720px)");
const mobileEnd = style.indexOf("@media (prefers-reduced-motion: reduce)", mobileStart);
assert.ok(mobileStart > 0 && mobileEnd > mobileStart, "Complete existing mobile block");
const desktop = style.slice(0, mobileStart);
const mobile = style.slice(mobileStart, mobileEnd);

function rule(scope, selector) {
  const normalized = scope.replace(/\s+/g, " ");
  const matches = [...normalized.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter(
    (match) => match[1].trim() === selector,
  );
  assert.equal(matches.length, 1, `Unique complete CSS rule ${selector}`);
  const properties = Object.create(null);
  for (const declaration of matches[0][2].split(";")) {
    const colon = declaration.indexOf(":");
    if (colon !== -1)
      properties[declaration.slice(0, colon).trim()] = declaration.slice(colon + 1).trim();
  }
  return properties;
}

test("workspace header retains the complete toolbar and tabs inside one auto-height grid item", () => {
  const header = element("workspace-header");
  const components = header.fragment.nodes.filter((node) => node.type === "Component");
  assert.deepEqual(
    components.map((node) => node.name),
    ["AppToolbar", "VaultTabs"],
  );
  assert.equal(
    findNodes(tree.fragment, (node) => node.type === "Component" && node.name === "AppToolbar")
      .length,
    1,
  );
  assert.equal(
    findNodes(tree.fragment, (node) => node.type === "Component" && node.name === "VaultTabs")
      .length,
    1,
  );
  assert.ok(attribute(components[0], "onsearchinput"));
  assert.ok(attribute(components[0], "onclearsearch"));
  assert.equal(rule(desktop, ".workspace-header")["min-width"], "0");
  assert.equal(rule(desktop, ".app-shell")["grid-template-rows"], "auto minmax(0, 1fr) auto");
});

test("detail position and visibility bind actual tracks without reading entry contents", () => {
  const main = element("main-content");
  const position = attribute(main, "detail-bottom", "ClassDirective");
  const visible = attribute(main, "detail-visible", "ClassDirective");
  const binding = attribute(main, "this", "BindDirective");
  assert.equal(expression(binding), "layout.mainContentElement");
  for (const detailPosition of ["right", "bottom"]) {
    for (const detailVisible of [false, true]) {
      const layout = {
        detailPosition,
        detailVisible,
        groupWidth: 200,
        detailWidth: 300,
        detailHeight: 220,
      };
      Object.defineProperty(layout, "selectedEntry", {
        get() {
          throw new Error("No entry content read");
        },
      });
      assert.equal(evaluate(position, layout), detailPosition === "bottom");
      assert.equal(evaluate(visible, layout), detailVisible);
      const value = evaluate(attribute(main, "style"), layout);
      assert.match(value, /--group-width:\s*200px/);
      assert.match(value, new RegExp(`--detail-width:\\s*${detailVisible ? 300 : 0}px`));
      assert.match(value, new RegExp(`--detail-height:\\s*${detailVisible ? 220 : 0}px`));
    }
  }
});

test("right and bottom detail panels occupy separate real grid tracks", () => {
  const main = rule(desktop, ".main-content");
  assert.equal(main.display, "grid");
  assert.equal(
    main["grid-template-columns"],
    "var(--group-width, 200px) minmax(0, 1fr) var(--detail-width, 0px)",
  );
  assert.equal(main["grid-template-rows"], "minmax(0, 1fr)");
  const detail = rule(desktop, ".detail-panel");
  assert.equal(detail.position, "relative");
  assert.equal(detail["grid-column"], "3");
  assert.equal(detail["grid-row"], "1");
  assert.equal(detail["min-width"], "0");
  assert.equal(detail["min-height"], "0");
  const bottom = rule(desktop, ".main-content.detail-bottom");
  assert.equal(bottom["grid-template-columns"], "var(--group-width, 200px) minmax(0, 1fr)");
  assert.equal(bottom["grid-template-rows"], "minmax(0, 1fr) var(--detail-height, 0px)");
  assert.equal(rule(desktop, ".main-content.detail-bottom .group-panel")["grid-row"], "1 / -1");
  assert.equal(rule(desktop, ".entry-panel")["grid-column"], "2");
  assert.equal(rule(desktop, ".entry-panel")["grid-row"], "1");
  assert.equal(rule(desktop, ".main-content.detail-bottom .detail-panel")["grid-column"], "2");
  assert.equal(rule(desktop, ".main-content.detail-bottom .detail-panel")["grid-row"], "2");
});

test("detail separator exposes both keyboard orientations and current controller bounds", () => {
  const separator = element("detail-resize-handle");
  assert.equal(attribute(separator, "role").value[0].data, "separator");
  assert.equal(attribute(separator, "tabindex").value[0].data, "0");
  assert.equal(attribute(separator, "aria-controls").value[0].data, "entry-detail-panel");
  assert.equal(attribute(element("detail-panel"), "id").value[0].data, "entry-detail-panel");
  assert.equal(expression(attribute(separator, "onpointerdown")), "layout.startDetailResize");
  assert.equal(expression(attribute(separator, "onkeydown")), "layout.handleDetailResizeKey");
  assert.equal(expression(attribute(separator, "aria-valuenow")), "layout.detailSeparatorValue");
  assert.equal(expression(attribute(separator, "aria-valuemin")), "layout.detailSeparatorMin");
  assert.equal(expression(attribute(separator, "aria-valuemax")), "layout.detailSeparatorMax");
  assert.equal(
    evaluate(attribute(separator, "aria-orientation"), { detailPosition: "right" }),
    "vertical",
  );
  assert.equal(
    evaluate(attribute(separator, "aria-orientation"), { detailPosition: "bottom" }),
    "horizontal",
  );
  const vertical = rule(desktop, ".detail-resize-handle");
  assert.equal(vertical.cursor, "col-resize");
  assert.equal(vertical.width, "10px");
  const horizontal = rule(desktop, ".main-content.detail-bottom .detail-resize-handle");
  assert.equal(horizontal.cursor, "row-resize");
  assert.equal(horizontal.height, "10px");
  assert.equal(horizontal.left, "var(--group-width, 200px)");
  assert.equal(horizontal.right, "0");
});

test("mobile retains a bounded full-detail overlay for both positions and hides both handles", () => {
  const main = rule(mobile, ".main-content, .main-content.detail-bottom");
  assert.equal(main.display, "block");
  assert.equal(main.height, "100%");
  assert.equal(main["min-width"], "0");
  const detail = rule(
    mobile,
    ".main-content .detail-panel, .main-content.detail-bottom .detail-panel",
  );
  assert.equal(detail.position, "absolute");
  assert.equal(detail.width, "100%");
  assert.equal(detail.height, "100%");
  assert.equal(detail.left, "0");
  assert.equal(detail.right, "0");
  assert.equal(rule(mobile, ".group-resize-handle, .detail-resize-handle").display, "none");
  assert.equal(rule(mobile, ".entry-panel").height, "100%");
  assert.equal(rule(mobile, ".app-shell.mobile-nav-open .group-panel").left, "0");
});

test("detail layout setting composes shared controls without another card or state implementation", () => {
  const settingTree = parse(settings, { modern: true });
  const radios = findNodes(
    settingTree.fragment,
    (node) => node.type === "Component" && node.name === "RadioGroup",
  );
  assert.equal(radios.length, 1);
  assert.match(settings, /position: "right" \| "bottom"/);
  assert.match(settings, /onchange: \(position: "right" \| "bottom"\) => void/);
  assert.match(settings, /value=\{position\}/);
  assert.match(settings, /value: "right", label: t\(lang, "general\.detailPaneRight"\)/);
  assert.match(settings, /value: "bottom", label: t\(lang, "general\.detailPaneBottom"\)/);
  assert.match(settings, /ariaLabel=\{t\(lang, "general\.detailPanePosition"\)\}/);
  assert.doesNotMatch(settings, /<style|updateGeneral|backendInvoke|\$lib\/services\/vault/);
});
