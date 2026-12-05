import { describe, it } from "node:test";
import assert from "node:assert/strict";

import {
  parseCsv,
  parseCsvRows,
  buildCsv,
  lastPassCsvHasXmlEntities,
} from "../src/lib/utils/csv.ts";

describe("parseCsvRows", () => {
  it("maps LastPass export headers via aliases", () => {
    const raw = parseCsv(
      "Name,Username,Password,URL,Extra,Grouping\nBank,bob,s3cret,https://b.example,a note,Finance\n",
    );
    const rows = parseCsvRows(raw);
    assert.equal(rows.length, 1);
    assert.equal(rows[0].title, "Bank");
    assert.equal(rows[0].username, "bob");
    assert.equal(rows[0].password, "s3cret");
    assert.equal(rows[0].notes, "a note");
    assert.equal(rows[0].group, "Finance");
  });

  it("maps canonical headers as before", () => {
    const raw = parseCsv("Group,Title,Username,Password,URL,Notes\nG,T,u,p,https://u.example,n\n");
    const rows = parseCsvRows(raw);
    assert.equal(rows.length, 1);
    assert.equal(rows[0].title, "T");
    assert.equal(rows[0].group, "G");
  });

  it("keeps rows that have content but no title or password", () => {
    const raw = parseCsv(
      "Group,Title,Username,Password,URL,Notes\nG,,user1,,https://u.example,note-only\n",
    );
    const rows = parseCsvRows(raw);
    assert.equal(rows.length, 1);
    assert.equal(rows[0].username, "user1");
    assert.equal(rows[0].url, "https://u.example");
  });

  it("keeps a positional first row whose title happens to match a header name", () => {
    const raw = parseCsv("Finance,url,bob,s3cret,https://u.example,note\n");
    const rows = parseCsvRows(raw);
    assert.equal(rows.length, 1);
    assert.equal(rows[0].group, "Finance");
    assert.equal(rows[0].title, "url");
  });

  it("neutralizes spreadsheet formula prefixes on export", () => {
    const csv = buildCsv([
      {
        group: "",
        title: "=1+1",
        username: "+2",
        password: "-3",
        url: "@cmd",
        notes: "",
        totp: "",
        favorite: false,
      },
    ]);
    assert.ok(csv.includes("'=1+1"));
    assert.ok(csv.includes("'+2"));
    assert.ok(csv.includes("'-3"));
    assert.ok(csv.includes("'@cmd"));
  });

  it("keeps guarded values within RFC quotes without changing column boundaries", () => {
    const values = [
      "=SUM(1,2)",
      '+"quoted"',
      "-first\r\nsecond",
      "@one,two",
      "\tone,two",
      "\rone\r\ntwo",
      'plain,"quoted"\r\nnext',
      "'literal,apostrophe",
    ];
    const csv = buildCsv(
      values.map((title) => ({
        group: "",
        title,
        username: "user",
        password: "",
        url: "https://synthetic.example",
        notes: "tail",
        totp: "",
        favorite: false,
      })),
    );
    const cells = [
      '"\'=SUM(1,2)"',
      '"\'+""quoted"""',
      '"\'-first\r\nsecond"',
      '"\'@one,two"',
      '"\'\tone,two"',
      '"\'\rone\r\ntwo"',
      '"plain,""quoted""\r\nnext"',
      '"\'literal,apostrophe"',
    ];
    const expected =
      "\uFEFFGroup,Title,Username,Password,URL,Notes,TOTP,Favorite\r\n" +
      cells.map((cell) => `,${cell},user,,https://synthetic.example,tail,,false\r\n`).join("");
    assert.equal(csv, expected);
    const decoded = parseCsv(csv);
    assert.equal(decoded.length, 9);
    for (let index = 0; index < values.length; index++) {
      assert.equal(decoded[index + 1].length, 8);
      assert.equal(decoded[index + 1][1], index < 6 ? "'" + values[index] : values[index]);
    }
  });

  it("rejects malformed quotes without returning partial rows or exposing field contents", () => {
    const marker = "synthetic-sensitive-marker";
    for (const text of [
      `Group,Title\r\n,valid\r\n,"${marker}`,
      `Group,Title\r\n,"${marker}"junk\r\n`,
      `Group,Title\r\n,${marker}"tail\r\n`,
    ]) {
      assert.throws(
        () => parseCsv(text),
        (error) => error instanceof Error && !error.message.includes(marker),
      );
    }
  });

  it("preserves empty quoted fields, escaped quotes, multiline text and record boundaries", () => {
    assert.deepEqual(parseCsv('""'), [[""]]);
    assert.deepEqual(parseCsv('\uFEFF"a,b","one\r\ntwo","a""b"\r\n,,\r\n'), [
      ["a,b", "one\r\ntwo", 'a"b'],
      ["", "", ""],
    ]);
    assert.deepEqual(parseCsv("a,b\rc,d\r"), [
      ["a", "b"],
      ["c", "d"],
    ]);
    assert.deepEqual(parseCsv(" a , b \nlast,"), [
      [" a ", " b "],
      ["last", ""],
    ]);
  });
});

describe("CSV favorite migration", () => {
  it("round-trips the own export flag and supports reordered explicit columns", () => {
    const row = {
      group: "",
      title: "Synthetic",
      username: "",
      password: "",
      url: "",
      notes: "",
      totp: "",
    };
    assert.deepEqual(
      parseCsvRows(
        parseCsv(
          buildCsv([
            { ...row, favorite: true },
            { ...row, favorite: false },
          ]),
        ),
      ).map((r) => r.favorite),
      [true, false],
    );
    assert.deepEqual(
      parseCsvRows(parseCsv("Favorite,Title\nTRUE,A\nfalse,B\n1,C\n0,D\n,E\n")).map(
        (r) => r.favorite,
      ),
      [true, false, true, false, undefined],
    );
    assert.equal(parseCsvRows(parseCsv("Title,Notes\nLegacy,Note\n"))[0].favorite, undefined);
  });
});

describe("LastPass favorite alias", () => {
  it("preserves the documented fav column with quoted notes, raw credentials and missing flags", () => {
    const rows = parseCsvRows(
      parseCsv(
        'url,username,password,extra,name,grouping,fav\r\nhttps://one.example,user, secret ,"first, note\r\nnext",One,Work,1\r\nhttps://two.example,user,p,n,Two,Work,0\r\n,,p,n,Three,,\r\n',
      ),
    );
    assert.equal(rows.length, 3);
    assert.deepEqual(
      rows.map((row) => row.favorite),
      [true, false, undefined],
    );
    assert.equal(rows[0].password, " secret ");
    assert.equal(rows[0].notes, "first, note\r\nnext");
    assert.equal(rows[0].title, "One");
    assert.equal(rows[0].group, "Work");
  });

  it("keeps canonical favorite priority and refuses invalid explicit fav before returning any rows", () => {
    assert.deepEqual(
      parseCsvRows(parseCsv("name,FAV,favorite,extra\nOne,0,true,n\nTwo,1,false,n\n")).map(
        (row) => row.favorite,
      ),
      [true, false],
    );
    const marker = "synthetic-lastpass-flag";
    assert.throws(
      () =>
        parseCsvRows(
          parseCsv(
            `url,username,password,extra,name,grouping,fav\n,u,p,n,Valid,g,1\n,u,p,n,Invalid,g,${marker}\n`,
          ),
        ),
      (error) =>
        error instanceof Error &&
        error.name === "CsvFavoriteError" &&
        !error.message.includes(marker),
    );
  });
});

describe("LastPass protected secure notes", () => {
  const header = ["url", "username", "password", "extra", "name", "grouping", "fav"];
  const noteRow = (source, password = "") =>
    parseCsvRows([header, ["http://sn", "", password, source, "Synthetic note", "", "1"]])[0];

  it("maps a real quoted CSV note to protected blocks and the first password alias", () => {
    const source =
      "NoteType:Bank Account\r\nBank: Synthetic Bank\r\nPIN: 0123 \r\nNotes: first, note\r\nPassword: remains note\r\n";
    const csv =
      'URL,USERNAME,PASSWORD,EXTRA,NAME,GROUPING,FAV\r\nHTTP://SN,,,"' +
      source +
      '",Synthetic note,,1\r\n';
    const row = parseCsvRows(parseCsv(csv))[0];
    assert.equal(row.url, "");
    assert.equal(row.notes, "");
    assert.equal(row.password, " 0123 ");
    assert.equal(row.title, "Synthetic note");
    assert.equal(row.favorite, true);
    assert.deepEqual(row.customFields, [
      { name: "LastPass Source Note", value: source, protected: true },
      { name: "LastPass NoteType", value: "Bank Account", protected: true },
      { name: "LastPass Bank", value: " Synthetic Bank", protected: true },
      { name: "LastPass PIN", value: " 0123 ", protected: true },
      { name: "LastPass Notes", value: " first, note\nPassword: remains note\n", protected: true },
    ]);
  });

  it("retains duplicate labels, literal suffix collisions, blank values and continuations", () => {
    const source =
      "NoteType:Custom\nSource Note:original label\nField:first\ncontinued\nField (2):literal suffix\nField:\n";
    const row = noteRow(source);
    assert.deepEqual(
      row.customFields.map((field) => [field.name, field.value]),
      [
        ["LastPass Source Note", source],
        ["LastPass NoteType", "Custom"],
        ["LastPass Source Note (2)", "original label"],
        ["LastPass Field", "first\ncontinued"],
        ["LastPass Field (2)", "literal suffix"],
        ["LastPass Field (3)", "\n"],
      ],
    );
    assert.equal(
      new Set(row.customFields.map((field) => field.name)).size,
      row.customFields.length,
    );
    assert.ok(row.customFields.every((field) => field.protected));
  });

  it("keeps outer credentials and the exact Notes tail boundary without fuzzy password inference", () => {
    const row = noteRow(
      "NoteType:Server\rPassword: inner\rpassword:second\rNotes:tail\rURL:still note",
      "outer",
    );
    assert.equal(row.password, "outer");
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Password").value,
      " inner",
    );
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass password").value,
      "second",
    );
    assert.equal(row.customFields.at(-1).value, "tail\nURL:still note");
    const fuzzy = noteRow("NoteType:Server\nPassword hint:keep protected\nnotes:lowercase\nPIN:7");
    assert.equal(fuzzy.password, "7");
    assert.ok(fuzzy.customFields.some((field) => field.name === "LastPass PIN"));
  });

  it("protects unstructured and empty notes without interpreting their contents", () => {
    for (const source of [
      "raw synthetic secret\r\nURL:literal",
      "",
      " NoteType:literal\nPassword:literal",
    ]) {
      const row = noteRow(source);
      assert.equal(row.url, "");
      assert.equal(row.notes, "");
      assert.equal(row.password, "");
      assert.deepEqual(row.customFields, [
        { name: "LastPass Source Note", value: source, protected: true },
      ]);
    }
    assert.equal(parseCsvRows([header, ["http://sn", "", "", "", "", "", ""]]).length, 1);
  });

  it("leaves ordinary, mixed canonical, partial and non-sentinel CSV values literal", () => {
    const source = "NoteType:Server\nPassword:synthetic";
    for (const raw of [
      [
        ["Title", "URL", "Notes"],
        ["Generic", "http://sn", source],
      ],
      [
        [...header, "Notes"],
        ["http://sn", "", "", source, "Mixed", "", "", "canonical"],
      ],
      [
        ["name", "url", "extra"],
        ["Partial", "http://sn", source],
      ],
      [header, ["http://sn/", "", "", source, "Ordinary", "", ""]],
      [header, [" http://sn", "", "", source, "Whitespace", "", ""]],
    ]) {
      const row = parseCsvRows(raw)[0];
      assert.equal(row.customFields, undefined);
      assert.notEqual(row.url, "");
      assert.notEqual(row.notes, "");
      assert.equal(row.password, "");
    }
  });

  it("accepts exact note and field limits and rejects the whole import without content-bearing errors", () => {
    const marker = "synthetic-sensitive-note-limit";
    assert.equal(noteRow("x".repeat(1_048_576)).customFields[0].value.length, 1_048_576);
    const boundary =
      "NoteType:Custom\n" + Array.from({ length: 4094 }, (_, index) => `F${index}:v`).join("\n");
    assert.equal(noteRow(boundary).customFields.length, 4096);
    for (const source of [marker + "x".repeat(1_048_576), boundary + `\n${marker}:v`]) {
      assert.throws(
        () =>
          parseCsvRows([
            header,
            ["", "", "", "earlier", "Earlier", "", ""],
            ["http://sn", "", "", source, "Rejected", "", ""],
          ]),
        (error) => error.name === "CsvParseError" && !error.message.includes(marker),
      );
    }
  });
});

describe("LastPass backslash group paths", () => {
  const header = ["url", "username", "password", "extra", "name", "grouping", "fav"];

  it("splits source backslashes while preserving forward slashes inside a name", () => {
    const group = "Work\\API / Services\\\\Production";
    const row = parseCsvRows([
      header,
      ["https://synthetic.example", "", "", "", "Synthetic", group, ""],
    ])[0];
    assert.equal(row.group, group);
    assert.deepEqual(row.groupParts, ["Work", "API / Services", "Production"]);
    assert.equal(row.customFields, undefined);
  });

  it("keeps the existing name-trimming policy and handles empty/root paths", () => {
    const paths = ["", "\\\\", "  Work  \\ Child \\", "\\ Parent\\\\Child\\"];
    const rows = parseCsvRows([
      header,
      ...paths.map((group, index) => ["http://sn", "", "", "", `Note ${index}`, group, ""]),
    ]);
    assert.deepEqual(
      rows.map((row) => row.groupParts),
      [[], [], ["Work", "Child"], ["Parent", "Child"]],
    );
    assert.ok(rows.every((row) => row.customFields[0].protected));
  });

  it("leaves canonical, mixed and partial header dialects on their existing path contract", () => {
    for (const raw of [
      [
        ["Group", "Title"],
        ["Parent\\Child", "Canonical"],
      ],
      [
        [...header, "Group"],
        ["", "", "", "", "Mixed", "Ignored\\Path", "", "Canonical / Child"],
      ],
      [
        ["name", "grouping"],
        ["Partial", "Parent\\Child"],
      ],
    ]) {
      assert.equal(parseCsvRows(raw)[0].groupParts, undefined);
    }
    const row = parseCsvRows([
      ["FAV", "GROUPING", "NAME", "EXTRA", "PASSWORD", "USERNAME", "URL"],
      ["1", "Parent\\Child", "Reordered", "", "", "", ""],
    ])[0];
    assert.deepEqual(row.groupParts, ["Parent", "Child"]);
  });
});

describe("LastPass unselected source columns", () => {
  const header = ["url", "username", "password", "extra", "name", "grouping"];

  it("retains duplicate known columns and the ignored favorite alias without replacing canonical values", () => {
    const columns = [...header, "password", "fav", "Favorite", "constructor"];
    const cells = [
      "https://synthetic.example",
      "user",
      "primary",
      "note",
      "Synthetic",
      "",
      "secondary",
      "0",
      "true",
      "unknown",
    ];
    const row = parseCsvRows([columns, cells])[0];
    assert.equal(row.password, "primary");
    assert.equal(row.favorite, true);
    assert.deepEqual(row.customFields, [
      { name: "LastPass Source Row", value: JSON.stringify({ columns, cells }), protected: true },
      { name: "LastPass password", value: "secondary", protected: true },
      { name: "LastPass fav", value: "0", protected: true },
      { name: "LastPass constructor", value: "unknown", protected: true },
    ]);
  });

  it("keeps missing cells distinct from empty cells and allocates compact collision-safe names", () => {
    const long = "L".repeat(257);
    const source = "NoteType:Custom\nSource Row:inner\nNotes:private";
    const columns = [...header, "Source Row", "", long, "Missing"];
    const cells = ["http://sn", "", "", source, "Synthetic", "", "outer", "", "long-label-value"];
    const row = parseCsvRows([columns, cells])[0];
    assert.equal(row.notes, "");
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Source Row").value,
      "inner",
    );
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Source Row (2)").value,
      JSON.stringify({ columns, cells }),
    );
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Source Row (3)").value,
      "outer",
    );
    assert.equal(row.customFields.find((field) => field.name === "LastPass Column 8").value, "");
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Column 9").value,
      "long-label-value",
    );
    assert.equal(row.customFields.find((field) => field.name === "LastPass Missing").value, "");
    assert.ok(row.customFields.every((field) => field.protected));
    const trailing = parseCsvRows([header, ["", "", "", "", "Only extra", "", "unlabeled"]])[0];
    assert.equal(trailing.customFields.at(-1).name, "LastPass Column 7");
    assert.equal(trailing.customFields.at(-1).value, "unlabeled");
  });

  it("keeps the existing unique-column and ordinary CSV output contracts", () => {
    assert.equal(
      parseCsvRows([header, ["", "", "", "note", "Known", ""]])[0].customFields,
      undefined,
    );
    assert.equal(
      parseCsvRows([
        ["Title", "Unknown"],
        ["Generic", "literal"],
      ])[0].customFields,
      undefined,
    );
    assert.equal(
      parseCsvRows([
        ["name", "extra", "Unknown"],
        ["Partial", "note", "literal"],
      ])[0].customFields,
      undefined,
    );
    const unknownOnly = parseCsvRows([
      [...header, "Hidden"],
      ["", "", "", "", "", "", "synthetic-only-secret"],
    ]);
    assert.equal(unknownOnly.length, 1);
    assert.equal(unknownOnly[0].customFields.at(-1).value, "synthetic-only-secret");
  });

  it("bounds column counts, row size and aggregate archive expansion with content-free whole-import errors", () => {
    const columns = [...header, ...Array.from({ length: 4090 }, (_, index) => `F${index}`)];
    assert.equal(
      parseCsvRows([columns, columns.map((_, index) => (index === 4 ? "Boundary" : ""))])[0]
        .customFields.length,
      4091,
    );
    const marker = "synthetic-sensitive-source-column";
    const largeCells = ["", "", "", "", "Synthetic", "", "x".repeat(600_000)];
    assert.equal(
      parseCsvRows([[...header, "Hidden"], ...Array.from({ length: 6 }, () => [...largeCells])])
        .length,
      6,
    );
    for (const raw of [
      [[...columns, marker], Array(4097).fill("")],
      [
        [...header, marker],
        ["", "", "", "", "Synthetic", "", "x".repeat(1_048_576)],
      ],
      [[...header, marker], ...Array.from({ length: 7 }, () => [...largeCells])],
    ]) {
      // Give the oversized row content so the normal blank-record gate cannot skip it.
      raw[1][4] = "Synthetic";
      assert.throws(
        () => parseCsvRows(raw),
        (error) => error.name === "CsvParseError" && !error.message.includes(marker),
      );
    }
  });
});

describe("explicit LastPass legacy Chrome entity decoding", () => {
  const header = ["url", "username", "password", "extra", "name", "grouping"];

  it("preserves literal spellings by default and uses exact ordered replacements only when chosen", () => {
    const cells = [
      "https://synthetic.example/?x=&lt;&amp;y=&gt;",
      "user&lt;name&gt;",
      "synthetic&amp;lt;password&gt;",
      "&quot; &#60; &LT; &amp;amp;",
      "A&lt;B&gt;",
      "Parent&amp;Child\\Leaf",
    ];
    const raw = [header, cells];
    const before = structuredClone(raw);
    assert.equal(parseCsvRows(raw)[0].password, cells[2]);
    assert.equal(parseCsvRows(raw, { lastPassXmlEntities: false })[0].customFields, undefined);
    const row = parseCsvRows(raw, { lastPassXmlEntities: true })[0];
    assert.equal(row.password, "synthetic&lt;password>");
    assert.equal(row.username, "user<name>");
    assert.equal(row.title, "A<B>");
    assert.equal(row.notes, "&quot; &#60; &LT; &amp;");
    assert.equal(row.url, "https://synthetic.example/?x=<&y=>");
    assert.deepEqual(row.groupParts, ["Parent&Child", "Leaf"]);
    assert.deepEqual(row.customFields, [
      {
        name: "LastPass Source Row",
        value: JSON.stringify({ columns: header, cells }),
        protected: true,
      },
    ]);
    assert.deepEqual(raw, before);
  });

  it("keeps raw secure-note archives while decoding bounded protected blocks and password aliases", () => {
    const source =
      "NoteType:Custom\r\nPassword:synthetic&amp;lt;secret&gt;\r\nSource Row:&amp;\r\nNotes:&lt;literal&gt;\r\nTail:&amp;";
    const cells = ["http://sn", "", "", source, "Secure&lt;note&gt;", ""];
    const row = parseCsvRows([header, cells], { lastPassXmlEntities: true })[0];
    assert.equal(row.password, "synthetic&lt;secret>");
    assert.equal(row.notes, "");
    assert.equal(row.url, "");
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Source Note").value,
      source,
    );
    assert.equal(row.customFields.find((field) => field.name === "LastPass Source Row").value, "&");
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Source Row (2)").value,
      JSON.stringify({ columns: header, cells }),
    );
    assert.equal(
      row.customFields.find((field) => field.name === "LastPass Notes").value,
      "<literal>\nTail:&",
    );
    assert.ok(row.customFields.every((field) => field.protected));
  });

  it("decodes extra display labels and values without losing original duplicate source columns", () => {
    const columns = [...header, "Secret&lt;label&gt;", "Secret<label>"];
    const cells = ["", "", "", "", "Extra", "", "first&amp;", "second&gt;"];
    const row = parseCsvRows([columns, cells], { lastPassXmlEntities: true })[0];
    assert.deepEqual(row.customFields, [
      { name: "LastPass Source Row", value: JSON.stringify({ columns, cells }), protected: true },
      { name: "LastPass Secret<label>", value: "first&", protected: true },
      { name: "LastPass Secret<label> (2)", value: "second>", protected: true },
    ]);
  });

  it("isolates detection and conversion from ordinary, partial and mixed CSV", () => {
    const asCsv = (columns, cells) => columns.join(",") + "\r\n" + cells.join(",") + "\r\n";
    assert.equal(
      lastPassCsvHasXmlEntities(asCsv(header, ["", "", "x&amp;y", "", "LastPass", ""])),
      true,
    );
    assert.equal(
      lastPassCsvHasXmlEntities(asCsv(header, ["", "", "x&#38;y", "", "LastPass", ""])),
      false,
    );
    for (const columns of [
      ["Title", "Password"],
      ["name", "password", "extra"],
      [...header, "Title"],
    ]) {
      const cells = columns.map(() => "literal&amp;");
      assert.equal(lastPassCsvHasXmlEntities(asCsv(columns, cells)), false);
      assert.deepEqual(
        parseCsvRows([columns, cells], { lastPassXmlEntities: true }),
        parseCsvRows([columns, cells]),
      );
    }
    assert.equal(lastPassCsvHasXmlEntities(header.join(",")), false);
    assert.throws(
      () => lastPassCsvHasXmlEntities(header.join(",") + '\n"truncated'),
      (error) => error.name === "CsvParseError",
    );
    assert.equal(
      parseCsvRows([header, ["", "", "x&amp;y", "", "LastPass", ""]], {
        lastPassXmlEntities: "true",
      })[0].password,
      "x&amp;y",
    );
  });

  it("applies source archive limits even when all columns are mapped and decoding shrinks the output", () => {
    const marker = "synthetic-sensitive-entity-source";
    const cells = ["", "", "&amp;".repeat(209_716), "", marker, ""];
    assert.throws(
      () => parseCsvRows([header, cells], { lastPassXmlEntities: true }),
      (error) => error.name === "CsvParseError" && !error.message.includes(marker),
    );
    const unchanged = parseCsvRows([header, ["", "", "ordinary", "", "Same", ""]], {
      lastPassXmlEntities: true,
    })[0];
    assert.equal(unchanged.customFields, undefined);
  });
});
