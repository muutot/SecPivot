export interface CsvRow {
  group: string;
  title: string;
  username: string;
  password: string;
  url: string;
  notes: string;
  totp: string;
  favorite: boolean;
}

function escapeCsv(value: string): string {
  // Spreadsheet formula-injection guard: a leading =, +, -, @, tab or CR
  // would execute as a formula when the export is opened in Excel or
  // LibreOffice; a leading apostrophe forces text interpretation.
  // Guard the value before RFC quoting so separators stay inside the cell.
  const cell = /^[=+\-@\t\r]/.test(value) ? `'${value}` : value;
  return /[",\r\n]/.test(cell) ? `"${cell.replace(/"/g, '""')}"` : cell;
}

/** Serialize entries as RFC 4180 CSV (CRLF, quoted cells, UTF-8 BOM). */
export function buildCsv(rows: CsvRow[]): string {
  const header = ["Group", "Title", "Username", "Password", "URL", "Notes", "TOTP", "Favorite"];
  const lines = [
    header,
    ...rows.map((row) => [
      row.group,
      row.title,
      row.username,
      row.password,
      row.url,
      row.notes,
      row.totp,
      row.favorite ? "true" : "false",
    ]),
  ];
  const body = lines.map((line) => line.map(escapeCsv).join(",")).join("\r\n");
  return `\uFEFF${body}\r\n`;
}

/** Content-free syntax error; import callers translate it for the UI. */
export class CsvParseError extends Error {
  constructor() {
    super("Invalid CSV quoting");
    this.name = "CsvParseError";
  }
}

/** Invalid explicit favorite cell; never includes the source cell value. */
export class CsvFavoriteError extends Error {
  constructor() {
    super("Invalid CSV favorite flag");
    this.name = "CsvFavoriteError";
  }
}

/** Parse quoted CSV text (optional UTF-8 BOM, CRLF/LF/CR records).
 * Reject malformed quotes before returning any rows. */
export function parseCsv(text: string): string[][] {
  const src = text.replace(/^\uFEFF/, "");
  const rows: string[][] = [];
  let row: string[] = [];
  let cell = "";
  let inQuotes = false;
  let closedQuote = false;
  let fieldStarted = false;
  const finishCell = () => {
    row.push(cell);
    cell = "";
    closedQuote = false;
    fieldStarted = false;
  };
  for (let i = 0; i < src.length; i++) {
    const ch = src[i];
    if (inQuotes) {
      if (ch === '"') {
        if (src[i + 1] === '"') {
          cell += '"';
          i++;
        } else {
          inQuotes = false;
          closedQuote = true;
        }
      } else {
        cell += ch;
      }
    } else if (ch === ",") {
      finishCell();
    } else if (ch === "\n" || ch === "\r") {
      finishCell();
      rows.push(row);
      row = [];
      if (ch === "\r" && src[i + 1] === "\n") i++;
    } else if (closedQuote) {
      throw new CsvParseError();
    } else if (ch === '"') {
      if (fieldStarted) throw new CsvParseError();
      inQuotes = true;
      fieldStarted = true;
    } else {
      cell += ch;
      fieldStarted = true;
    }
  }
  if (inQuotes) throw new CsvParseError();
  if (fieldStarted || row.length > 0) {
    finishCell();
    rows.push(row);
  }
  return rows;
}

export interface ImportCsvRow {
  group: string;
  /** Explicit LastPass path segments; forward slashes remain literal names. */
  groupParts?: string[];
  title: string;
  username: string;
  password: string;
  url: string;
  notes: string;
  totp: string;
  favorite?: boolean;
  /** LastPass source values stay protected in native snapshots. */
  customFields?: { name: string; value: string; protected: boolean }[];
}

const HEADERS = ["group", "title", "username", "password", "url", "notes", "totp", "favorite"];
/** LastPass CSV uses source aliases for title, notes, group and favorite. */
const HEADER_ALIASES: Record<string, string> = {
  name: "title",
  extra: "notes",
  grouping: "group",
  fav: "favorite",
};

export interface CsvImportOptions {
  /** Explicit source choice; preserve literal spellings by default. */
  lastPassXmlEntities?: boolean;
}

function isLastPassHeader(header: readonly string[]): boolean {
  const normalized = header.map((cell) => cell.trim().toLowerCase());
  return (
    ["url", "username", "password", "extra", "name", "grouping"].every((name) =>
      normalized.includes(name),
    ) && !["title", "notes", "group"].some((name) => normalized.includes(name))
  );
}

/** Only recognized source CSV can offer the explicit legacy Chrome choice. */
export function lastPassCsvHasXmlEntities(text: string): boolean {
  const rows = parseCsv(text);
  return (
    rows.length > 1 &&
    isLastPassHeader(rows[0]) &&
    rows.some((row) => row.some((cell) => /&(?:lt|gt|amp);/.test(cell)))
  );
}

function decodeLastPassXmlEntities(value: string): string {
  // Official replacement order performs one pass: &amp;lt; remains &lt;.
  return value.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&");
}

/**
 * Map raw parsed cells to rows. A leading row matching the known header names
 * (or KeePass-style columns) is treated as a header; otherwise cells are read
 * positionally as group, title, username, password, url, notes.
 */
export function parseCsvRows(raw: string[][], options: CsvImportOptions = {}): ImportCsvRow[] {
  let start = 0;
  let cols: number[] | null = null;
  let lastPass = false;
  let sourceUnits = 0;
  if (raw.length > 0) {
    const normalized = raw[0].map((c) => c.trim().toLowerCase());
    lastPass = isLastPassHeader(raw[0]);
    const indexOf = (header: string): number => {
      const exact = normalized.indexOf(header);
      if (exact >= 0) return exact;
      // HEADER_ALIASES maps alias -> canonical (e.g. name -> title), so
      // resolve the canonical header back to any alias present in the row.
      for (const [alias, canonical] of Object.entries(HEADER_ALIASES)) {
        if (canonical === header) {
          const hit = normalized.indexOf(alias);
          if (hit >= 0) return hit;
        }
      }
      return -1;
    };
    const indices = HEADERS.map(indexOf);
    // Require at least two known columns: a data row can legitimately contain
    // a single header-like cell (e.g. a title of "url"), which must not be
    // mistaken for a header row and silently dropped.
    if (indices.filter((i) => i >= 0).length >= 2) {
      cols = indices;
      start = 1;
    }
  }
  const decodeEntities = lastPass && options.lastPassXmlEntities === true;
  const sourceHeader = raw[0] ?? [];
  const displayHeader = decodeEntities ? sourceHeader.map(decodeLastPassXmlEntities) : sourceHeader;
  const headerChanged = displayHeader.some((cell, index) => cell !== sourceHeader[index]);
  const rows: ImportCsvRow[] = [];
  for (let i = start; i < raw.length; i++) {
    const sourceCells = raw[i];
    const cells = decodeEntities ? sourceCells.map(decodeLastPassXmlEntities) : sourceCells;
    const sourceChanged =
      decodeEntities && (headerChanged || cells.some((cell, index) => cell !== sourceCells[index]));
    if (cells.every((c) => c.trim() === "")) continue;
    const pick = (index: number): string =>
      (cols ? cells[cols[index]] : (cells[index + 1] ?? cells[index])) ?? "";
    const row: ImportCsvRow = cols
      ? {
          group: pick(0),
          title: pick(1),
          username: pick(2),
          password: pick(3),
          url: pick(4),
          notes: pick(5),
          totp: pick(6),
        }
      : {
          group: cells[0] ?? "",
          title: cells[1] ?? "",
          username: cells[2] ?? "",
          password: cells[3] ?? "",
          url: cells[4] ?? "",
          notes: cells[5] ?? "",
          totp: cells[6] ?? "",
        };
    // Only a named column defines the flag; legacy positional formats do not.
    if (cols && cols[7] >= 0) {
      const flag = pick(7).trim().toLowerCase();
      if (flag === "true" || flag === "1") row.favorite = true;
      else if (flag === "false" || flag === "0") row.favorite = false;
      else if (flag !== "") throw new CsvFavoriteError();
    }
    if (lastPass) {
      row.groupParts = row.group
        .split("\\")
        .map((part) => part.trim())
        .filter(Boolean);
      try {
        if (row.url.toLowerCase() === "http://sn")
          mapLastPassSecureNote(row, sourceCells[cols?.[5] ?? -1] ?? "");
        sourceUnits += mapLastPassSourceColumns(
          row,
          sourceHeader,
          sourceCells,
          cols ?? [],
          8_388_608 - sourceUnits,
          displayHeader,
          cells,
          sourceChanged,
        );
      } catch {
        // Never include a note, field name or source value in import errors.
        throw new CsvParseError();
      }
    }
    if (
      !row.title &&
      !row.username &&
      !row.password &&
      !row.url &&
      !row.notes &&
      !row.totp &&
      !row.customFields?.length
    )
      continue;
    rows.push(row);
  }
  return rows;
}

/** Preserve columns the fixed mapper cannot represent, including duplicates.
 * The protected row archive retains original header/cell positions and lengths. */
function mapLastPassSourceColumns(
  row: ImportCsvRow,
  header: string[],
  cells: string[],
  selectedColumns: readonly number[],
  remainingUnits: number,
  displayHeader: readonly string[] = header,
  displayCells: readonly string[] = cells,
  forceArchive = false,
): number {
  if (header.length > 4096 || cells.length > 4096)
    throw new Error("LastPass source column limit exceeded");
  const selected = new Set(selectedColumns);
  const extra: number[] = [];
  for (let index = 0; index < Math.max(header.length, cells.length); index++) {
    if (!selected.has(index)) extra.push(index);
  }
  if (!extra.length && !forceArchive) return 0;
  const fields = [...(row.customFields ?? [])];
  if (fields.length + extra.length + 1 > 4096)
    throw new Error("LastPass source column limit exceeded");
  const rawUnits = [...header, ...cells].reduce((sum, value) => sum + value.length, 0);
  if (rawUnits > 1_048_576 || rawUnits > remainingUnits)
    throw new Error("LastPass source row limit exceeded");
  const names = new Set(fields.map((field) => field.name));
  const next = new Map<string, number>();
  let units = 0;
  const add = (label: string, value: string) => {
    const base = `LastPass ${label}`;
    let name = base;
    let index = next.get(base) ?? 2;
    while (names.has(name)) name = `${base} (${index++})`;
    next.set(base, index);
    names.add(name);
    units += name.length + value.length;
    if (units > remainingUnits) throw new Error("LastPass source archive limit exceeded");
    fields.push({ name, value, protected: true });
  };
  add("Source Row", JSON.stringify({ columns: header, cells }));
  for (const index of extra) {
    const label = (displayHeader[index] ?? "").trim();
    // Oversized or unnamed labels remain exact in the archive and get a
    // compact positional display name instead of a huge field name.
    add(label && label.length <= 256 ? label : `Column ${index + 1}`, displayCells[index] ?? "");
  }
  row.customFields = fields;
  return units;
}

// Official ImportUtil.MapName exact password aliases; no fuzzy inference.
const PASSWORD_NAMES = new Set([
  "password",
  "pass word",
  "passphrase",
  "pass phrase",
  "pass",
  "code",
  "code word",
  "codeword",
  "secret",
  "secret word",
  "key",
  "keyword",
  "key word",
  "keyphrase",
  "key phrase",
  "form_pw",
  "wppassword",
  "pin",
  "pwd",
  "pw",
  "pword",
  "p",
  "serial",
  "serial#",
  "license key",
  "reg #",
  "passwort",
  "kennwort",
]);

/** Called only for a recognized LastPass header and its exact secure-note URL.
 * Keep the complete source protected, then expose bounded protected blocks.
 * Standard Notes/UserName/URL never receive parsed secure-note text. */
function mapLastPassSecureNote(row: ImportCsvRow, originalSource: string = row.notes): void {
  const source = row.notes;
  if (source.length > 1_048_576 || originalSource.length > 1_048_576)
    throw new Error("LastPass note limit exceeded");
  const fields: NonNullable<ImportCsvRow["customFields"]> = [];
  const names = new Set<string>();
  const next = new Map<string, number>();
  const add = (rawName: string, value: string) => {
    if (fields.length >= 4096) throw new Error("LastPass note field limit exceeded");
    const base = `LastPass ${rawName}`;
    let name = base;
    let index = next.get(base) ?? 2;
    while (names.has(name)) name = `${base} (${index++})`;
    next.set(base, index);
    names.add(name);
    fields.push({ name, value, protected: true });
  };
  add("Source Note", originalSource);
  let password = row.password;
  if (/^NoteType:/i.test(source)) {
    let fieldName = "Notes";
    let lines: string[] = [];
    let notesFound = false;
    const finish = () => {
      if (!lines.length) return;
      add(fieldName, lines.join("\n"));
      // Preserve the first nonempty password like the official importer;
      // all subsequent values and continuations retain independent fields.
      if (!password && PASSWORD_NAMES.has(fieldName.toLowerCase()) && lines[0] !== "")
        password = lines[0];
    };
    for (const line of source.replace(/\r\n?/g, "\n").split("\n")) {
      const colon = line.indexOf(":");
      const name = colon > 0 ? line.slice(0, colon).trim() : "";
      if (name && !notesFound) {
        finish();
        fieldName = name;
        lines = [line.slice(colon + 1)];
        // Official LastPass parsing treats exact Notes as the final free-text
        // block, so later colon-containing lines remain part of that note.
        notesFound = name === "Notes";
      } else {
        lines.push(line);
      }
    }
    finish();
  }
  // Publish the fully prepared row only after all field/resource gates pass.
  row.password = password;
  row.url = "";
  row.notes = "";
  row.customFields = fields;
}
