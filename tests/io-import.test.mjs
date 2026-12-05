import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
const calls = [];
const configurationWrites = [];
let syntheticPicker = null;
let syntheticGroupImport = null;
const state = {
  revision: 1,
  path: "synthetic.kdbx",
  fileName: "synthetic.kdbx",
  dirty: true,
  readOnly: false,
  root: { uuid: "root", name: "", children: [], entries: [] },
};
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (syntheticPicker && command === "plugin:dialog|open") {
      syntheticPicker.events.push(command);
      syntheticPicker.text = await syntheticPicker.pick(args.options.filters);
      return syntheticPicker.text === null ? null : "synthetic-picked-file";
    }
    if (syntheticPicker && command === "read_text_file") {
      syntheticPicker.events.push(command);
      return syntheticPicker.text;
    }
    if (command === "set_config") {
      assert.deepEqual(Object.keys(args), ["config"]);
      assert.ok(args.config && typeof args.config === "object" && !Array.isArray(args.config));
      const config = structuredClone(args.config);
      configurationWrites.push({ command, config });
      return structuredClone(config);
    }
    calls.push({ command, args });
    if (syntheticGroupImport) {
      if (command === "add_group") {
        const find = (group, uuid) =>
          group.uuid === uuid
            ? group
            : group.children.map((child) => find(child, uuid)).find(Boolean);
        const parent = find(syntheticGroupImport.state.root, args.input.parentUuid);
        assert.ok(parent);
        parent.children.push({
          uuid: `created-${syntheticGroupImport.next++}`,
          parentUuid: parent.uuid,
          name: args.input.name,
          children: [],
          entries: [],
        });
        syntheticGroupImport.state.revision++;
        await syntheticGroupImport.afterCreate?.();
      }
      return structuredClone(syntheticGroupImport.state);
    }
    return state;
  },
};
const {
  importRowsToEntries,
  importEntries,
  importTextFile,
  csvToImportEntries,
  chooseLastPassCsvDecoding,
} = await import("../src/lib/services/io.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const { SessionViewGuard, LatestOperationGuard } =
  await import("../src/lib/utils/session-state.ts");
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
const { get } = await import("svelte/store");
// A listed synthetic session; service publication epochs have their own tests.
const syntheticEpoch = Symbol("synthetic-open-session");
vault.getSessionEpoch = () => syntheticEpoch;

test("structured import retains protected flags and OTP through the real bulk IPC pipeline", async () => {
  const customFields = [
    { name: "1Password PIN", value: "synthetic-pin", protected: true },
    { name: "1Password Label", value: "public", protected: false },
  ];
  const row = {
    group: "",
    title: "Synthetic Login",
    username: "demo",
    password: "synthetic-password",
    url: "https://one.example https://two.example",
    notes: "note",
    totp: "JBSWY3DPEHPK3PXP",
    customFields,
  };
  const sessionView = new SessionViewGuard();
  sessionView.activate("owner");
  const notices = [];
  await importEntries(
    {
      sessionView,
      operations: new LatestOperationGuard(),
      setBusy: () => {},
      currentState: () => state,
      notify: (message) => notices.push(message),
    },
    importRowsToEntries([row]),
    sessionView.capture(),
    null,
  );
  const call = calls.find((c) => c.command === "import_entries");
  assert.ok(call, "the real import pipeline must submit the batch");
  assert.equal(call.args.sessionId, "owner");
  assert.deepEqual(call.args.inputs[0].customFields, customFields);
  assert.equal(call.args.inputs[0].totp, row.totp);
  assert.equal(call.args.inputs[0].password, row.password);
  assert.equal(call.args.inputs[0].url, row.url);
  assert.equal(notices.length, 1);
});

test("browser XML wire fixtures retain their fields through the production bulk mapping", async () => {
  const fixture = JSON.parse(
    readFileSync(new URL("./fixtures/xml-migration-wire.json", import.meta.url), "utf8"),
  );
  assert.equal(fixture.cases.length, 3);
  for (const item of fixture.cases) {
    calls.length = 0;
    const sessionView = new SessionViewGuard();
    sessionView.activate("xml-wire-owner");
    const { groupUuid: _groupUuid, attachments: _attachments, ...row } = item.input;
    await importEntries(
      {
        sessionView,
        operations: new LatestOperationGuard(),
        setBusy: () => {},
        currentState: () => state,
        notify: () => {},
      },
      [{ ...row, group: "" }],
      sessionView.capture(),
      null,
    );
    assert.equal(calls.length, 1);
    assert.equal(calls[0].command, "import_entries");
    assert.equal(calls[0].args.sessionId, "xml-wire-owner");
    assert.deepEqual(JSON.parse(JSON.stringify(calls[0].args.inputs[0])), item.input);
  }
});

test("structured import preserves explicit quality flags and legacy defaults in each bulk row", async () => {
  calls.length = 0;
  const row = {
    group: "",
    title: "Synthetic",
    username: "",
    password: "",
    url: "",
    notes: "",
    customFields: [],
  };
  const sessionView = new SessionViewGuard();
  sessionView.activate("quality-owner");
  await importEntries(
    {
      sessionView,
      operations: new LatestOperationGuard(),
      setBusy: () => {},
      currentState: () => state,
      notify: () => {},
    },
    importRowsToEntries([{ ...row, qualityCheck: false }, { ...row, qualityCheck: true }, row]),
    sessionView.capture(),
    null,
  );
  const call = calls.find((c) => c.command === "import_entries");
  assert.ok(call);
  assert.deepEqual(
    call.args.inputs.map((input) => input.qualityCheck),
    [false, true, undefined],
  );
});

test("browser bulk import retains quality metadata with KeePass defaults", async () => {
  const native = globalThis.__TAURI_INTERNALS__;
  delete globalThis.__TAURI_INTERNALS__;
  try {
    await vault.open("synthetic-import-browser.kdbx", "synthetic-master");
    const row = {
      groupUuid: "root",
      title: "Synthetic import metadata",
      username: "",
      password: "",
      url: "",
      notes: "",
    };
    const result = await vault.addEntries([
      { ...row, qualityCheck: false },
      { ...row, qualityCheck: true },
      row,
    ]);
    const imported = result.root.entries.filter((entry) => entry.title === row.title);
    assert.deepEqual(
      imported.map((entry) => entry.qualityCheck),
      [false, true, true],
    );
    await vault.closeAll();
  } finally {
    globalThis.__TAURI_INTERNALS__ = native;
  }
});

test("CSV conversion rejects a whole malformed document with localized content-free errors", () => {
  const marker = "synthetic-sensitive-marker";
  for (const language of ["en", "zh-CN"]) {
    for (const text of [
      `Group,Title\r\n,valid\r\n,"${marker}`,
      `Group,Title\r\n,"${marker}"junk\r\n`,
    ]) {
      assert.throws(
        () => csvToImportEntries(text, language),
        (error) =>
          error.message === t(language, "error.invalidCsv") && !error.message.includes(marker),
      );
    }
  }
});

function importPageFixture(pick, handlerName = "handleImportCsv", overrides = {}) {
  calls.length = 0;
  const source = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
  const script = source.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
  const handler = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === handlerName,
  );
  assert.ok(handler);
  const js = ts.transpileModule(handler.getText(ast), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const sessionView = new SessionViewGuard();
  sessionView.activate("csv-owner");
  const notices = [];
  const host = {
    sessionView,
    operations: new LatestOperationGuard(),
    setBusy: () => {},
    currentState: () => state,
    notify: (message) => notices.push(message),
  };
  const context = {
    currentVault: state,
    busy: false,
    sessionView,
    selectedGroup: null,
    ioHost: host,
    settings: { general: { language: "zh-CN" } },
    isTauriRuntime: () => false,
    // The extracted handler and real service share one Error constructor in the app.
    Error,
    t,
    csvToImportEntries,
    chooseLastPassCsvDecoding,
    runImportTextFile: importTextFile,
    flash: (message) => notices.push(message),
    ...overrides,
  };
  syntheticPicker = {
    events: [],
    text: null,
    pick: (filters) => pick(host, sessionView.capture(), filters),
  };
  runInNewContext(js, context);
  return {
    context,
    sessionView,
    notices,
    picker: syntheticPicker,
    run: () => context[handlerName](),
  };
}

test("the actual CSV page handler reports malformed quoting and preserves valid multiline fields", async () => {
  for (const text of ['Group,Title\r\n,valid\r\n,"truncated', 'Group,Title\r\n,"bad"junk']) {
    const f = importPageFixture(async () => text);
    await f.run();
    assert.equal(calls.length, 0, "malformed input must never create groups or submit entries");
    assert.equal(f.notices.length, 1);
    assert.equal(f.notices[0], t("zh-CN", "io.importFailedGeneric"));
    assert.ok(
      !f.notices[0].includes("Error:"),
      "localized feedback must not add an English Error prefix",
    );
  }
  const f = importPageFixture(
    async () =>
      'Group,Title,Username,Password,URL,Notes\r\n,"First,""quoted""",user,,https://synthetic.example,"one\r\ntwo"\r\n',
  );
  await f.run();
  const batch = calls.find((call) => call.command === "import_entries");
  assert.ok(batch);
  assert.equal(batch.args.sessionId, "csv-owner");
  assert.equal(batch.args.inputs.length, 1);
  assert.equal(batch.args.inputs[0].title, 'First,"quoted"');
  assert.equal(batch.args.inputs[0].notes, "one\r\ntwo");
});

test("the actual CSV page handler ignores an old picker completion after A to B to A", async () => {
  let release;
  const f = importPageFixture(
    () =>
      new Promise((resolve) => {
        release = resolve;
      }),
  );
  const pending = f.run();
  f.sessionView.activate("other-owner");
  f.sessionView.activate("csv-owner");
  release('Group,Title\r\n,"truncated');
  await pending;
  assert.equal(calls.length, 0);
  assert.equal(f.notices.length, 0);
});

test("the actual XML page handler catches localized parser rejection before writes", async () => {
  for (const reason of ["error.invalidXml", "error.encryptedKeepassXml"]) {
    const message = t("zh-CN", reason);
    const f = importPageFixture(async () => "synthetic rejected XML", "handleImportXml", {
      xmlToImportEntries: () => {
        throw new Error(message);
      },
    });
    await f.run();
    assert.equal(calls.length, 0);
    assert.equal(f.notices.length, 1);
    assert.equal(f.notices[0], t("zh-CN", "io.importFailedGeneric"));
    assert.ok(!f.notices[0].includes("Error:"));
  }
});

test("the actual XML page handler selects XML only and retains valid mapped fields", async () => {
  const row = {
    group: "",
    title: "Synthetic XML",
    username: "user",
    password: "",
    url: "",
    notes: "one\r\ntwo",
    totp: "",
    customFields: [],
  };
  let pickedFilters;
  const f = importPageFixture(
    async (_host, _view, filters) => {
      pickedFilters = filters;
      return "synthetic valid XML";
    },
    "handleImportXml",
    {
      xmlToImportEntries: (text, language) => {
        assert.equal(text, "synthetic valid XML");
        assert.equal(language, "zh-CN");
        return [row];
      },
    },
  );
  await f.run();
  assert.deepEqual(
    Array.from(pickedFilters, (filter) => Array.from(filter.extensions)),
    [["xml"]],
  );
  const batch = calls.find((call) => call.command === "import_entries");
  assert.ok(batch);
  assert.equal(batch.args.inputs[0].notes, row.notes);
  assert.equal(batch.args.inputs[0].title, row.title);
});

test("the actual XML page handler discards an old picker before parsing or feedback", async () => {
  let release;
  let parses = 0;
  const f = importPageFixture(
    () =>
      new Promise((resolve) => {
        release = resolve;
      }),
    "handleImportXml",
    {
      xmlToImportEntries: () => {
        parses++;
        throw new Error("synthetic parser must not run");
      },
    },
  );
  const pending = f.run();
  f.sessionView.activate("other-owner");
  f.sessionView.activate("csv-owner");
  release("synthetic obsolete XML");
  await pending;
  assert.equal(parses, 0);
  assert.equal(calls.length, 0);
  assert.equal(f.notices.length, 0);
});

test("actual text-import page guards refuse busy and closed views before selecting a file", async () => {
  for (const handlerName of ["handleImportCsv", "handleImportXml"]) {
    for (const blocked of ["busy", "closed"]) {
      let picks = 0;
      const f = importPageFixture(
        async () => {
          picks++;
          return "synthetic input";
        },
        handlerName,
        { xmlToImportEntries: () => [] },
      );
      if (blocked === "busy") f.context.busy = true;
      else f.context.currentVault = null;
      await f.run();
      assert.equal(picks, 0);
      assert.equal(calls.length, 0);
      assert.equal(f.notices.length, 0);
    }
  }
});

test("CSV export and structured favorite flags survive the actual bulk import wire", async () => {
  calls.length = 0;
  const base = {
    group: "",
    title: "Synthetic favorite",
    username: "",
    password: "",
    url: "",
    notes: "",
    customFields: [],
  };
  const sessionView = new SessionViewGuard();
  sessionView.activate("favorite-owner");
  const host = {
    sessionView,
    operations: new LatestOperationGuard(),
    setBusy: () => {},
    currentState: () => state,
    notify: () => {},
  };
  await importEntries(
    host,
    importRowsToEntries([{ ...base, favorite: true }, { ...base, favorite: false }, base]),
    sessionView.capture(),
    null,
  );
  assert.deepEqual(
    calls.find((c) => c.command === "import_entries").args.inputs.map((i) => i.favorite),
    [true, false, undefined],
  );
  calls.length = 0;
  await importEntries(
    host,
    csvToImportEntries("Title,Favorite\r\nFavorite,true\r\nOrdinary,false\r\n"),
    sessionView.capture(),
    null,
  );
  assert.deepEqual(
    calls.find((c) => c.command === "import_entries").args.inputs.map((i) => i.favorite),
    [true, false],
  );
});

test("browser bulk import retains favorite metadata without rewriting ordinary edits", async () => {
  const native = globalThis.__TAURI_INTERNALS__;
  delete globalThis.__TAURI_INTERNALS__;
  try {
    await vault.open("synthetic-favorite-browser.kdbx", "synthetic-master");
    const row = {
      groupUuid: "root",
      title: "Favorite import metadata",
      username: "",
      password: "",
      url: "",
      notes: "",
    };
    const result = await vault.addEntries([
      { ...row, favorite: true },
      { ...row, favorite: false },
      row,
    ]);
    const entries = result.root.entries.filter((e) => e.title === row.title);
    assert.deepEqual(
      entries.map((e) => Boolean(e.favorite)),
      [true, false, false],
    );
    await vault.updateEntry(entries[0].uuid, { ...row, notes: "changed" });
    let current;
    const stop = vault.subscribe((v) => (current = v));
    stop();
    assert.equal(current.root.entries.find((e) => e.uuid === entries[0].uuid).favorite, true);
    await vault.closeAll();
  } finally {
    globalThis.__TAURI_INTERNALS__ = native;
  }
});

test("invalid CSV favorites fail before rows with localized content-free feedback", () => {
  for (const language of ["en", "zh-CN"]) {
    assert.throws(
      () =>
        csvToImportEntries(
          "Title,Favorite\nEarlier,true\nSynthetic,synthetic-sensitive-flag\n",
          language,
        ),
      (error) =>
        error.message === t(language, "error.invalidCsvFavorite") &&
        !error.message.includes("synthetic-sensitive-flag"),
    );
  }
});

test("LastPass fav aliases survive the real CSV mapper and native batch wire", async () => {
  calls.length = 0;
  const sessionView = new SessionViewGuard();
  sessionView.activate("lastpass-owner");
  const host = {
    sessionView,
    operations: new LatestOperationGuard(),
    setBusy: () => {},
    currentState: () => state,
    notify: () => {},
  };
  await importEntries(
    host,
    csvToImportEntries(
      "url,username,password,extra,name,grouping,fav\r\nhttps://one.example,user, secret ,n,One,,1\r\nhttps://two.example,user,p,n,Two,,0\r\n,,p,n,Three,,\r\n",
    ),
    sessionView.capture(),
    null,
  );
  const payload = calls.find((call) => call.command === "import_entries").args;
  assert.equal(payload.sessionId, "lastpass-owner");
  assert.deepEqual(
    payload.inputs.map((input) => input.favorite),
    [true, false, undefined],
  );
  assert.deepEqual(
    payload.inputs.map((input) => input.title),
    ["One", "Two", "Three"],
  );
  assert.equal(payload.inputs[0].password, " secret ");
  assert.equal(payload.inputs[0].url, "https://one.example");
  assert.ok(payload.inputs.every((input) => input.groupUuid === "root"));
});

test("LastPass secure notes retain protected blocks through the complete CSV-to-bulk wire", async () => {
  calls.length = 0;
  const fixture = JSON.parse(
    readFileSync(new URL("./fixtures/lastpass-secure-note-wire.json", import.meta.url), "utf8"),
  );
  const sessionView = new SessionViewGuard();
  sessionView.activate("lastpass-note-owner");
  const source =
    "NoteType:Server\r\nUsername:synthetic-account\r\nPassword:synthetic-note-password\r\nNotes:tail\r\nURL:literal";
  await importEntries(
    {
      sessionView,
      operations: new LatestOperationGuard(),
      setBusy: () => {},
      currentState: () => state,
      notify: () => {},
    },
    csvToImportEntries(fixture.csv),
    sessionView.capture(),
    null,
  );
  assert.equal(calls.length, 1);
  const { command, args } = calls[0];
  assert.equal(command, "import_entries");
  assert.equal(args.sessionId, "lastpass-note-owner");
  assert.equal(args.inputs.length, 1);
  assert.deepEqual(JSON.parse(JSON.stringify(args.inputs)), fixture.inputs);
  const input = args.inputs[0];
  assert.equal(input.groupUuid, "root");
  assert.equal(input.password, "synthetic-note-password");
  assert.equal(input.username, "");
  assert.equal(input.url, "");
  assert.equal(input.notes, "");
  assert.equal(input.favorite, true);
  assert.deepEqual(input.customFields, [
    { name: "LastPass Source Note", value: source, protected: true },
    { name: "LastPass NoteType", value: "Server", protected: true },
    { name: "LastPass Username", value: "synthetic-account", protected: true },
    { name: "LastPass Password", value: "synthetic-note-password", protected: true },
    { name: "LastPass Notes", value: "tail\nURL:literal", protected: true },
  ]);
});

test("LastPass group segments use the real group and batch wires without same-text generic cache collisions", async () => {
  calls.length = 0;
  const sessionView = new SessionViewGuard();
  sessionView.activate("lastpass-group-owner");
  const entries = csvToImportEntries(
    "url,username,password,extra,name,grouping,fav\nhttps://one.example,,,,Source one,Parent/Child,1\nhttps://two.example,,,,Source two,Parent/Child,0\n,,,,Source root,,\n",
  );
  entries.push(...csvToImportEntries("Group,Title\nParent/Child,Generic\n"));
  syntheticGroupImport = {
    state: {
      ...structuredClone(state),
      root: {
        ...structuredClone(state.root),
        children: [
          {
            uuid: "chosen",
            parentUuid: "root",
            name: "Chosen",
            children: [
              { uuid: "parent", parentUuid: "chosen", name: "Parent", children: [], entries: [] },
            ],
            entries: [],
          },
        ],
      },
    },
    next: 1,
    afterCreate: () => {
      // An asynchronous caller must not change already captured group routing.
      entries[0].group = "changed";
      entries[0].groupParts[0] = "changed";
    },
  };
  try {
    await importEntries(
      {
        sessionView,
        operations: new LatestOperationGuard(),
        setBusy: () => {},
        currentState: () => syntheticGroupImport.state,
        notify: () => {},
      },
      entries,
      sessionView.capture(),
      "chosen",
    );
    const creates = calls.filter((call) => call.command === "add_group");
    assert.deepEqual(
      creates.map((call) => [
        call.args.sessionId,
        call.args.input.parentUuid,
        call.args.input.name,
      ]),
      [
        ["lastpass-group-owner", "chosen", "Parent/Child"],
        ["lastpass-group-owner", "parent", "Child"],
      ],
    );
    const batches = calls.filter((call) => call.command === "import_entries");
    assert.equal(batches.length, 1);
    assert.equal(batches[0].args.sessionId, "lastpass-group-owner");
    assert.deepEqual(
      batches[0].args.inputs.map((input) => input.groupUuid),
      ["created-1", "created-1", "chosen", "created-2"],
    );
    assert.ok(batches[0].args.inputs.every((input) => !("groupParts" in input)));
    assert.deepEqual(
      batches[0].args.inputs.map((input) => input.title),
      ["Source one", "Source two", "Source root", "Generic"],
    );
  } finally {
    syntheticGroupImport = null;
  }
});

test("LastPass group imports refuse a late group completion before the entry batch", async () => {
  calls.length = 0;
  const sessionView = new SessionViewGuard();
  sessionView.activate("lastpass-stale-group-owner");
  const notices = [];
  syntheticGroupImport = {
    state: structuredClone(state),
    next: 1,
    afterCreate: () => sessionView.activate("different-owner"),
  };
  try {
    await importEntries(
      {
        sessionView,
        operations: new LatestOperationGuard(),
        setBusy: () => {},
        currentState: () => syntheticGroupImport.state,
        notify: (message) => notices.push(message),
      },
      csvToImportEntries(
        "url,username,password,extra,name,grouping\nhttps://synthetic.example,,,,Synthetic,Parent\\Child\n",
      ),
      sessionView.capture(),
      null,
    );
    assert.deepEqual(
      calls.map((call) => call.command),
      ["add_group"],
    );
    assert.equal(calls[0].args.sessionId, "lastpass-stale-group-owner");
    assert.equal(calls[0].args.input.name, "Parent");
    assert.equal(notices.length, 0);
  } finally {
    syntheticGroupImport = null;
  }
});

test("LastPass unselected columns survive the real CSV and native bulk wire", async () => {
  calls.length = 0;
  const fixture = JSON.parse(
    readFileSync(new URL("./fixtures/lastpass-source-columns-wire.json", import.meta.url), "utf8"),
  );
  const sessionView = new SessionViewGuard();
  sessionView.activate("lastpass-source-owner");
  await importEntries(
    {
      sessionView,
      operations: new LatestOperationGuard(),
      setBusy: () => {},
      currentState: () => state,
      notify: () => {},
    },
    csvToImportEntries(fixture.csv),
    sessionView.capture(),
    null,
  );
  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "import_entries");
  assert.equal(calls[0].args.sessionId, "lastpass-source-owner");
  assert.deepEqual(JSON.parse(JSON.stringify(calls[0].args.inputs)), fixture.inputs);
});

test("actual CSV handler applies the explicit LastPass choice through the shared complete native wire", async () => {
  const wire = JSON.parse(
    readFileSync(new URL("./fixtures/lastpass-xml-entities-wire.json", import.meta.url), "utf8"),
  );
  const f = importPageFixture(async () => wire.csv);
  const requests = [];
  f.context.ioHost.requestLastPassCsvSettings = async (view, current) => {
    requests.push({ view, current });
    assert.equal(current(), true);
    return true;
  };
  try {
    await f.run();
    assert.equal(requests.length, 1);
    assert.equal(requests[0].view.sessionId, "csv-owner");
    assert.deepEqual(Object.keys(requests[0]), ["view", "current"]);
    assert.equal(calls.length, 1);
    assert.equal(calls[0].command, "import_entries");
    assert.deepEqual(JSON.parse(JSON.stringify(calls[0].args.inputs)), wire.inputs);
  } finally {
    syntheticPicker = null;
  }
});

test("actual CSV handler keeps literal values on preserve and submits nothing on cancel or invalid choices", async () => {
  const wire = JSON.parse(
    readFileSync(new URL("./fixtures/lastpass-xml-entities-wire.json", import.meta.url), "utf8"),
  );
  for (const chosen of [false, null, "true"]) {
    const f = importPageFixture(async () => wire.csv);
    f.context.ioHost.requestLastPassCsvSettings = async () => chosen;
    try {
      await f.run();
      if (chosen === false) {
        assert.equal(calls.length, 1);
        assert.equal(calls[0].args.inputs[0].password, "synthetic&amp;lt;password&gt;");
        assert.deepEqual(calls[0].args.inputs[0].customFields, []);
      } else {
        assert.equal(calls.length, 0);
        assert.equal(f.notices.length, 0);
      }
    } finally {
      syntheticPicker = null;
    }
  }
});

test("actual CSV handler refuses a late source choice after view ABA, operation supersession or native lifetime replacement", async () => {
  const wire = JSON.parse(
    readFileSync(new URL("./fixtures/lastpass-xml-entities-wire.json", import.meta.url), "utf8"),
  );
  const originalEpoch = vault.getSessionEpoch;
  for (const change of ["switch", "operation", "epoch"]) {
    let epoch = Symbol("synthetic-choice-source");
    vault.getSessionEpoch = () => epoch;
    const f = importPageFixture(async () => wire.csv);
    let release;
    let current;
    f.context.ioHost.requestLastPassCsvSettings = (_view, valid) => {
      current = valid;
      return new Promise((resolve) => {
        release = resolve;
      });
    };
    try {
      const pending = f.run();
      const deadline = Date.now() + 1000;
      while (!release) {
        assert(Date.now() < deadline, "bounded source-choice setup");
        await new Promise((resolve) => setTimeout(resolve, 1));
      }
      assert.equal(typeof release, "function");
      if (change === "switch") {
        f.sessionView.activate("other");
        f.sessionView.activate("csv-owner");
      } else if (change === "operation") f.context.ioHost.operations.begin();
      else epoch = Symbol("replacement");
      assert.equal(current(), false);
      release(true);
      await pending;
      assert.equal(calls.length, 0);
      assert.equal(f.notices.length, 0);
    } finally {
      syntheticPicker = null;
      vault.getSessionEpoch = originalEpoch;
    }
  }
});

test("actual CSV choice stays source-bound while real settings writes use a separate acknowledged transport", async () => {
  const wire = JSON.parse(
    readFileSync(new URL("./fixtures/lastpass-xml-entities-wire.json", import.meta.url), "utf8"),
  );
  await appSettings.flush(true);
  configurationWrites.length = 0;
  const originalFocus = get(appSettings).general.focusSearchOnType;
  const originalEpoch = vault.getSessionEpoch;
  try {
    for (const change of ["current", "switch", "operation", "epoch"]) {
      let epoch = Symbol("synthetic-interleaved-choice-source");
      vault.getSessionEpoch = () => epoch;
      const f = importPageFixture(async () => wire.csv);
      let release;
      let current;
      let pending;
      f.context.ioHost.requestLastPassCsvSettings = (_view, valid) => {
        current = valid;
        return new Promise((resolve) => {
          release = resolve;
        });
      };
      try {
        pending = f.run();
        const deadline = Date.now() + 1000;
        while (!release) {
          assert(Date.now() < deadline, "bounded interleaved source-choice setup");
          await new Promise((resolve) => setTimeout(resolve, 1));
        }
        assert.equal(current(), true);
        assert.equal(calls.length, 0);
        assert.equal(f.notices.length, 0);
        const writeCount = configurationWrites.length;
        appSettings.updateGeneral("focusSearchOnType", !get(appSettings).general.focusSearchOnType);
        const submitted = structuredClone(get(appSettings));
        await appSettings.flush(true);
        assert.equal(configurationWrites.length, writeCount + 1);
        const write = configurationWrites[writeCount];
        assert.equal(write.command, "set_config");
        assert.deepEqual(write.config, submitted);
        assert.deepEqual(get(appSettings), submitted);
        assert.equal(current(), true);
        assert.equal(calls.length, 0);
        assert.equal(f.notices.length, 0);
        if (change === "switch") {
          f.sessionView.activate("other");
          f.sessionView.activate("csv-owner");
        } else if (change === "operation") f.context.ioHost.operations.begin();
        else if (change === "epoch") epoch = Symbol("interleaved-replacement");
        assert.equal(current(), change === "current");
        release(true);
        await pending;
        if (change === "current") {
          assert.equal(calls.length, 1);
          assert.equal(calls[0].command, "import_entries");
          assert.equal(calls[0].args.sessionId, "csv-owner");
          assert.deepEqual(JSON.parse(JSON.stringify(calls[0].args.inputs)), wire.inputs);
          assert.equal(f.notices.length, 1);
        } else {
          assert.equal(calls.length, 0);
          assert.equal(f.notices.length, 0);
        }
      } finally {
        f.context.ioHost.operations.begin();
        release?.(false);
        try {
          await pending;
        } finally {
          syntheticPicker = null;
        }
      }
    }
  } finally {
    vault.getSessionEpoch = originalEpoch;
    appSettings.updateGeneral("focusSearchOnType", originalFocus);
    await appSettings.flush(true);
    assert.equal(get(appSettings).general.focusSearchOnType, originalFocus);
  }
});
