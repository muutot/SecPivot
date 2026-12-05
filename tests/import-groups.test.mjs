import assert from "node:assert/strict";
import test from "node:test";
import { register } from "node:module";

register("./helpers/lib-alias-loader.mjs", import.meta.url);

const { resolveImportGroupPath } = await import("../src/lib/utils/import-groups.ts");

test("every async group creation keeps the import's captured session", async () => {
  const owners = [];
  let activeSession = "A";
  const resolver = {
    state: { children: new Map() },
    baseUuid: "root",
    groups: new Map(),
  };

  const resolved = await resolveImportGroupPath({
    path: "Parent / Child",
    sessionId: "A",
    lang: "zh-CN",
    resolver,
    createGroup: async (sessionId, parentUuid, name) => {
      owners.push(sessionId);
      const uuid = `${parentUuid}:${name}`;
      resolver.state.children.set(`${parentUuid}/${name}`, uuid);
      activeSession = "B";
      await Promise.resolve();
      return resolver.state;
    },
    findCreatedUuid: (state, parentUuid, name) =>
      state.children.get(`${parentUuid}/${name}`) ?? null,
  });

  assert.equal(activeSession, "B");
  assert.deepEqual(owners, ["A", "A"]);
  assert.equal(resolved, "root:Parent:Child");
});

test("existing path segments are reused without duplicate creates", async () => {
  const resolver = {
    state: {},
    baseUuid: "root",
    groups: new Map([
      ["root", new Map([["Parent", "parent"]])],
      ["parent", new Map([["Child", "child"]])],
    ]),
  };
  let creates = 0;

  const resolved = await resolveImportGroupPath({
    path: "Parent / Child",
    sessionId: "A",
    lang: "zh-CN",
    resolver,
    createGroup: async () => {
      creates += 1;
      return resolver.state;
    },
    findCreatedUuid: () => null,
  });

  assert.equal(resolved, "child");
  assert.equal(creates, 0);
});

test("explicit source segments preserve literal slashes and reuse exact existing children", async () => {
  const created = [];
  const resolver = {
    state: {},
    baseUuid: "chosen",
    groups: new Map([["chosen", new Map([["Parent / API", "parent"]])]]),
  };
  const result = await resolveImportGroupPath({
    path: "ignored / legacy / path",
    parts: [" Parent / API ", "", " Child / Name "],
    sessionId: "owner",
    lang: "en",
    resolver,
    createGroup: async (sessionId, parentUuid, name) => {
      created.push({ sessionId, parentUuid, name });
      return {};
    },
    findCreatedUuid: () => "child",
  });
  assert.equal(result, "child");
  assert.deepEqual(created, [{ sessionId: "owner", parentUuid: "parent", name: "Child / Name" }]);
  assert.equal(resolver.groups.get("parent").get("Child / Name"), "child");
});

test("explicit paths snapshot their segments before async creates and empty arrays select the base", async () => {
  const source = ["First", "Second / Literal"];
  const names = [];
  const resolver = { state: {}, baseUuid: "base", groups: new Map() };
  const result = await resolveImportGroupPath({
    path: "ignored",
    parts: source,
    sessionId: "origin",
    lang: "en",
    resolver,
    createGroup: async (sessionId, parentUuid, name) => {
      assert.equal(sessionId, "origin");
      names.push(name);
      source[1] = "changed";
      await Promise.resolve();
      return { uuid: parentUuid + ":" + name };
    },
    findCreatedUuid: (state) => state.uuid,
  });
  assert.deepEqual(names, ["First", "Second / Literal"]);
  assert.equal(result, "base:First:Second / Literal");
  assert.equal(
    await resolveImportGroupPath({
      path: "ignored / nonempty",
      parts: [],
      sessionId: "origin",
      lang: "en",
      resolver,
      createGroup: () => {
        throw new Error("must not create");
      },
      findCreatedUuid: () => null,
    }),
    "base",
  );
});
