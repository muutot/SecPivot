import { ADVANCED_AUTOTYPE_COMMANDS } from "$lib/utils/autotype-commands";

export type AutoTypeSequenceMode = "inherit" | "override";
export interface AutoTypeSequenceEdit {
  mode: AutoTypeSequenceMode;
  sequence: string;
}

export const MAX_AUTO_TYPE_SEQUENCE_BYTES = 65_536;
export const MAX_AUTO_TYPE_KEY_REPETITIONS = 4096;
export const MAX_AUTO_TYPE_DELAY_MILLISECONDS = 2_147_483_647;

export const AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS = [
  { id: "u", label: "sequenceEditor.transformUpper" },
  { id: "l", label: "sequenceEditor.transformLower" },
  { id: "base64", label: "sequenceEditor.transformBase64" },
  { id: "base64-dec", label: "sequenceEditor.transformBase64Decode" },
  { id: "hex", label: "sequenceEditor.transformHex" },
  { id: "hex-dec", label: "sequenceEditor.transformHexDecode" },
  { id: "uri", label: "sequenceEditor.transformUri" },
  { id: "uri-dec", label: "sequenceEditor.transformUriDecode" },
] as const;

/** Validate literal configuration text without resolving fields or executing keys. */
export function isAutoTypeSequenceLiteral(value: unknown): value is string {
  if (typeof value !== "string" || value.length > MAX_AUTO_TYPE_SEQUENCE_BYTES) return false;
  let bytes = 0;
  for (let index = 0; index < value.length; index += 1) {
    const unit = value.charCodeAt(index);
    if (unit === 0) return false;
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = value.charCodeAt(index + 1);
      if (!(next >= 0xdc00 && next <= 0xdfff)) return false;
      index += 1;
      bytes += 4;
    } else if (unit >= 0xdc00 && unit <= 0xdfff) {
      return false;
    } else {
      bytes += unit <= 0x7f ? 1 : unit <= 0x7ff ? 2 : 3;
    }
    if (bytes > MAX_AUTO_TYPE_SEQUENCE_BYTES) return false;
  }
  return true;
}

/** Replace the textarea's UTF-16 selection literally, preserving scalar boundaries. */
export function insertAutoTypeSequence(
  sequence: string,
  insertion: string,
  start: number,
  end: number,
): { value: string; caret: number } {
  const splitPair = (index: number): boolean => {
    const previous = sequence.charCodeAt(index - 1);
    const next = sequence.charCodeAt(index);
    return previous >= 0xd800 && previous <= 0xdbff && next >= 0xdc00 && next <= 0xdfff;
  };
  if (
    !isAutoTypeSequenceLiteral(sequence) ||
    !isAutoTypeSequenceLiteral(insertion) ||
    !Number.isSafeInteger(start) ||
    !Number.isSafeInteger(end) ||
    start < 0 ||
    end < start ||
    end > sequence.length ||
    splitPair(start) ||
    splitPair(end)
  ) {
    throw new Error("AUTOTYPE_SEQUENCE_EDIT_INVALID");
  }
  const value = sequence.slice(0, start) + insertion + sequence.slice(end);
  if (!isAutoTypeSequenceLiteral(value)) throw new Error("AUTOTYPE_SEQUENCE_EDIT_INVALID");
  return { value, caret: start + insertion.length };
}

export const AUTO_TYPE_SEQUENCE_CATEGORIES = [
  "fields",
  "identity",
  "group",
  "localDate",
  "utcDate",
  "urlParts",
  "paths",
  "otp",
  "selection",
  "transforms",
  "keys",
  "function",
  "numpad",
  "characters",
  "literals",
  "timing",
] as const;
type InsertionCategory = (typeof AUTO_TYPE_SEQUENCE_CATEGORIES)[number];
function commands(category: InsertionCategory, names: readonly string[]) {
  const parameterKind =
    category === "timing"
      ? "milliseconds"
      : category === "keys" ||
          category === "function" ||
          category === "numpad" ||
          category === "characters"
        ? "repeat"
        : "none";
  return names.map((name) => ({ id: name, category, parameterKind, sequence: `{${name}}` }));
}

/** Fixed configuration tokens only; never populate this catalog from entry values. */
export const AUTO_TYPE_SEQUENCE_INSERTIONS = [
  ...commands("fields", ["TITLE", "USERNAME", "PASSWORD", "URL", "NOTES"]),
  ...commands("identity", ["UUID"]),
  ...commands("group", ["GROUP", "GROUP_PATH", "GROUP_NOTES"]),
  ...commands("localDate", [
    "DT_YEAR",
    "DT_MONTH",
    "DT_DAY",
    "DT_HOUR",
    "DT_MINUTE",
    "DT_SECOND",
    "DT_SIMPLE",
  ]),
  ...commands("utcDate", [
    "DT_UTC_YEAR",
    "DT_UTC_MONTH",
    "DT_UTC_DAY",
    "DT_UTC_HOUR",
    "DT_UTC_MINUTE",
    "DT_UTC_SECOND",
    "DT_UTC_SIMPLE",
  ]),
  ...commands("urlParts", [
    "URL:RMVSCM",
    "URL:SCM",
    "URL:HOST",
    "URL:PORT",
    "URL:PATH",
    "URL:QUERY",
    "URL:USERINFO",
    "URL:USERNAME",
    "URL:PASSWORD",
  ]),
  ...commands("paths", [
    "DB_PATH",
    "DB_DIR",
    "DB_NAME",
    "DB_BASENAME",
    "DB_EXT",
    "DOCDIR",
    "APPDIR",
    "ENV_DIRSEP",
    "ENV_PROGRAMFILES_X86",
  ]),
  ...commands("otp", ["TIMEOTP", "HMACOTP"]),
  ...commands("selection", ["PICKCHARS", "PICKCHARS:Password:C=3"]),
  {
    id: "T-CONV",
    category: "transforms",
    parameterKind: "none",
    sequence: "{T-CONV:/{USERNAME}/u/}",
  },
  ...commands("keys", [
    "TAB",
    "ENTER",
    "UP",
    "DOWN",
    "LEFT",
    "RIGHT",
    "HOME",
    "END",
    "PGUP",
    "PGDN",
    "INSERT",
    "DELETE",
    "SPACE",
    "BACKSPACE",
    "BREAK",
    "CAPSLOCK",
    "ESC",
    "WIN",
    "LWIN",
    "RWIN",
    "APPS",
    "HELP",
    "NUMLOCK",
    "PRTSC",
    "SCROLLLOCK",
    "CLEAR",
  ]),
  // A fixed multi-step command has neither repetition nor extra modifiers.
  { id: "CLEARFIELD", category: "keys", parameterKind: "none", sequence: "{CLEARFIELD}" },
  ...commands(
    "function",
    Array.from({ length: 24 }, (_, index) => `F${index + 1}`),
  ),
  ...commands("numpad", [
    "ADD",
    "SUBTRACT",
    "MULTIPLY",
    "DIVIDE",
    ...Array.from({ length: 10 }, (_, index) => `NUMPAD${index}`),
  ]),
  ...commands("timing", ["DELAY 1000", "DELAY=200"]),
  ...commands("characters", [
    ...Array.from({ length: 26 }, (_, index) => String.fromCharCode(97 + index)),
    ...Array.from({ length: 10 }, (_, index) => String(index)),
  ]),
  ...commands("literals", ["{", "}", "^", "+", "%", "~", "(", ")"]),
] as const;

export const AUTO_TYPE_SEQUENCE_MODIFIERS = [
  { id: "control", flag: 2, label: "sequenceEditor.control" },
  { id: "alt", flag: 4, label: "sequenceEditor.alt" },
  { id: "shift", flag: 1, label: "sequenceEditor.shift" },
] as const;

export const AUTO_TYPE_SEQUENCE_RECIPES = ADVANCED_AUTOTYPE_COMMANDS;

export interface AutoTypeCustomFieldInsertion {
  id: string;
  category: "customFields";
  parameterKind: "none";
  sequence: string;
}

/** Build names-only metadata; never accept field values or execute a command. */
export function buildAutoTypeCustomFieldInsertions(
  names: readonly string[],
): AutoTypeCustomFieldInsertion[] {
  if (!Array.isArray(names) || names.length > 4096) return [];
  const encoder = new TextEncoder();
  const accepted = new Set<string>();
  const foldedCounts = new Map<string, number>();
  const fold = (name: string): string => name.replace(/[A-Z]/g, (letter) => letter.toLowerCase());
  const standard = new Set(["title", "username", "password", "url", "notes"]);
  let bytes = 0;
  for (const name of names) {
    if (
      typeof name !== "string" ||
      !name.length ||
      !isAutoTypeSequenceLiteral(name) ||
      /[{}\u0000-\u001f\u007f]/u.test(name)
    )
      continue;
    const size = encoder.encode(name).length;
    if (size > 4096) continue;
    if (accepted.has(name)) continue;
    bytes += size;
    if (bytes > 1_048_576) return [];
    accepted.add(name);
    const key = fold(name);
    foldedCounts.set(key, (foldedCounts.get(key) ?? 0) + 1);
  }
  return Array.from(accepted)
    .filter((name) => !standard.has(fold(name)) && foldedCounts.get(fold(name)) === 1)
    .map<AutoTypeCustomFieldInsertion>((name) => ({
      id: `S:${name}`,
      category: "customFields",
      parameterKind: "none",
      sequence: `{S:${name}}`,
    }));
}

/** Construct a read-only field transform from names and fixed mode metadata. */
export function buildAutoTypeSequenceTransformInsertion(
  fieldId: string,
  transformId: string,
): string {
  const invalid = (): never => {
    throw new Error("AUTOTYPE_SEQUENCE_TRANSFORM_INVALID");
  };
  if (
    typeof fieldId !== "string" ||
    typeof transformId !== "string" ||
    !AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS.some((mode) => mode.id === transformId)
  )
    return invalid();
  let source: string;
  if (["TITLE", "USERNAME", "PASSWORD", "URL", "NOTES"].includes(fieldId)) {
    source = `{${fieldId}}`;
  } else if (fieldId.startsWith("S:")) {
    const item = buildAutoTypeCustomFieldInsertions([fieldId.slice(2)])[0];
    if (!item || item.id !== fieldId) return invalid();
    source = item.sequence;
  } else {
    return invalid();
  }
  // Parameters are parsed before their field values. Pick one separator not
  // present in the source token, retaining arbitrary admitted field names.
  const used = new Set(source);
  let separator = ["/", "|", ":", ";", "!", "#", "@", "~", "§", "¦", "¬"].find(
    (candidate) => !used.has(candidate),
  );
  if (!separator) {
    for (let scalar = 0x00a1; scalar <= 0x2fff; scalar += 1) {
      const candidate = String.fromCodePoint(scalar);
      if (!used.has(candidate) && !/[\p{C}\s]/u.test(candidate)) {
        separator = candidate;
        break;
      }
    }
  }
  if (!separator) return invalid();
  const result = `{T-CONV:${separator}${source}${separator}${transformId}${separator}}`;
  if (!isAutoTypeSequenceLiteral(result)) return invalid();
  return result;
}

/** Build a fixed configuration token, never a field-derived command. */
export function buildAutoTypeSequenceInsertion(
  id: string,
  parameter?: number,
  modifierMask = 0,
): string {
  const token = AUTO_TYPE_SEQUENCE_INSERTIONS.find((candidate) => candidate.id === id);
  const invalid = (): never => {
    throw new Error("AUTOTYPE_SEQUENCE_PARAMETER_INVALID");
  };
  if (!token || !Number.isSafeInteger(modifierMask) || modifierMask < 0 || modifierMask > 7) {
    return invalid();
  }
  if (token.parameterKind !== "repeat" && modifierMask !== 0) return invalid();
  if (token.parameterKind === "none") {
    if (parameter !== undefined) return invalid();
    return token.sequence;
  }
  if (token.parameterKind === "milliseconds") {
    const milliseconds = parameter === undefined ? (id === "DELAY 1000" ? 1000 : 200) : parameter;
    if (
      !Number.isSafeInteger(milliseconds) ||
      milliseconds < 0 ||
      milliseconds > MAX_AUTO_TYPE_DELAY_MILLISECONDS
    )
      return invalid();
    return id === "DELAY 1000" ? `{DELAY ${milliseconds}}` : `{DELAY=${milliseconds}}`;
  }
  const count = parameter === undefined ? 1 : parameter;
  if (!Number.isSafeInteger(count) || count < 0 || count > MAX_AUTO_TYPE_KEY_REPETITIONS) {
    return invalid();
  }
  const prefix = `${modifierMask & 2 ? "^" : ""}${modifierMask & 4 ? "%" : ""}${modifierMask & 1 ? "+" : ""}`;
  return prefix + (count === 1 ? token.sequence : `{${token.id} ${count}}`);
}
