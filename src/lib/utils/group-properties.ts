import type {
  GroupPropertiesPatch,
  GroupPropertyValues,
  GroupInheritedTagSource,
  GroupSearchingChoice,
  GroupAutoTypePropertiesPatch,
  GroupPropertyIconChange,
  CustomDataEntry,
} from "$lib/types/vault";
import { parseEditableTags } from "$lib/utils/editable-tags";

const uuidPattern = /^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i;
const encoder = new TextEncoder();
const fail = (): never => {
  throw new Error("GROUP_PROPERTIES_INVALID");
};

export function isGroupPropertyHandle(value: unknown): value is string {
  return typeof value === "string" && (value === "root" || uuidPattern.test(value));
}

export function groupPropertyUuidRepresentations(uuid: string): { hex: string; base64: string } {
  if (!uuidPattern.test(uuid)) return fail();
  const hex = uuid.replaceAll("-", "").toUpperCase();
  const bytes = new Uint8Array(16);
  for (let index = 0; index < bytes.length; index++) {
    bytes[index] = Number.parseInt(hex.slice(index * 2, index * 2 + 2), 16);
  }
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let base64 = "";
  for (let index = 0; index < bytes.length; index += 3) {
    const block = (bytes[index] << 16) | ((bytes[index + 1] ?? 0) << 8) | (bytes[index + 2] ?? 0);
    base64 += alphabet[(block >>> 18) & 63] + alphabet[(block >>> 12) & 63];
    base64 += index + 1 < bytes.length ? alphabet[(block >>> 6) & 63] : "=";
    base64 += index + 2 < bytes.length ? alphabet[block & 63] : "=";
  }
  return { hex, base64 };
}

function text(value: unknown, maximum: number): value is string {
  return (
    typeof value === "string" && !value.includes("\0") && encoder.encode(value).length <= maximum
  );
}

function tags(value: unknown): value is string[] {
  return (
    Array.isArray(value) &&
    value.length <= 4096 &&
    Array.from(value).every((tag) => text(tag, 4096)) &&
    value.reduce((size, tag) => size + encoder.encode(tag).length, 0) <= 1_048_576
  );
}

function copyGroupInheritedTags(value: unknown, uuid: string): GroupInheritedTagSource[] {
  if (!Array.isArray(value) || value.length > 4096) return fail();
  const identities = new Set([uuid.toLowerCase()]);
  let count = 0;
  let bytes = 0;
  return Array.from(value, (item: unknown) => {
    if (!item || typeof item !== "object" || Array.isArray(item)) return fail();
    const source = item as GroupInheritedTagSource;
    if (
      Object.keys(source).some((key) => !["uuid", "name", "tags"].includes(key)) ||
      !text(source.uuid, 36) ||
      !uuidPattern.test(source.uuid) ||
      identities.has(source.uuid.toLowerCase()) ||
      !text(source.name, 4096) ||
      !tags(source.tags) ||
      !source.tags.length
    )
      return fail();
    identities.add(source.uuid.toLowerCase());
    count += source.tags.length;
    bytes +=
      36 +
      encoder.encode(source.name).length +
      source.tags.reduce((size, tag) => size + encoder.encode(tag).length, 0);
    if (count > 4096 || bytes > 1_048_576) return fail();
    return { uuid: source.uuid, name: source.name, tags: [...source.tags] };
  });
}

function customDataKeys(value: unknown): value is string[] {
  return (
    Array.isArray(value) &&
    value.length <= 4096 &&
    Array.from(value).every(
      (key) => typeof key === "string" && encoder.encode(key).length <= 4096,
    ) &&
    new Set(value).size === value.length &&
    value.reduce((size, key) => size + encoder.encode(key).length, 0) <= 1_048_576
  );
}

function customDataBinarySize(value: unknown): number {
  if (typeof value !== "string" || value.length > 1_398_104 || value.length % 4 !== 0)
    return fail();
  const padding = value.endsWith("==") ? 2 : value.endsWith("=") ? 1 : 0;
  const end = value.length - padding;
  if (/[^A-Za-z0-9+/]/.test(value.slice(0, end))) return fail();
  const last = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".indexOf(
    value[end - 1],
  );
  if ((padding === 2 && (last & 15) !== 0) || (padding === 1 && (last & 3) !== 0)) return fail();
  const bytes = (value.length / 4) * 3 - padding;
  if (bytes > 1_048_576) return fail();
  return bytes;
}

function copyGroupCustomData(value: unknown): CustomDataEntry[] {
  if (!Array.isArray(value) || value.length > 4096) return fail();
  const keys = new Set<string>();
  let size = 0;
  return Array.from(value, (item: unknown) => {
    if (!item || typeof item !== "object" || Array.isArray(item)) return fail();
    const source = item as CustomDataEntry;
    if (
      Object.keys(source).some((key) => !["key", "value", "binary", "modified"].includes(key)) ||
      typeof source.key !== "string" ||
      encoder.encode(source.key).length > 4096 ||
      keys.has(source.key) ||
      (source.value !== undefined && source.binary !== undefined)
    )
      return fail();
    keys.add(source.key);
    size += encoder.encode(source.key).length;
    const copied: CustomDataEntry = { key: source.key };
    if (source.value !== undefined) {
      if (typeof source.value !== "string") return fail();
      const bytes = encoder.encode(source.value).length;
      if (bytes > 1_048_576) return fail();
      size += bytes;
      copied.value = source.value;
    }
    if (source.binary !== undefined) {
      size += customDataBinarySize(source.binary);
      copied.binary = source.binary;
    }
    if (source.modified !== undefined) {
      if (!text(source.modified, 64)) return fail();
      copied.modified = source.modified;
    }
    if (size > 4_194_304) return fail();
    return copied;
  });
}

function validUtcExpiry(value: string): boolean {
  const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.\d{1,9})?Z$/.exec(value);
  if (!match) return false;
  const [year, month, day, hour, minute, second] = match.slice(1).map(Number);
  const date = new Date(value);
  return (
    Number.isFinite(date.getTime()) &&
    year >= 1 &&
    year <= 9999 &&
    date.getUTCFullYear() === year &&
    date.getUTCMonth() + 1 === month &&
    date.getUTCDate() === day &&
    date.getUTCHours() === hour &&
    date.getUTCMinutes() === minute &&
    date.getUTCSeconds() === second
  );
}

export function copyGroupPropertyValues(value: unknown): GroupPropertyValues {
  if (!value || typeof value !== "object" || Array.isArray(value)) return fail();
  const group = value as GroupPropertyValues;
  if (
    !text(group.uuid, 36) ||
    !uuidPattern.test(group.uuid) ||
    !text(group.name, 4096) ||
    (group.notes !== null && !text(group.notes, 1_048_576)) ||
    !tags(group.tags) ||
    (group.searchingSetting !== null && typeof group.searchingSetting !== "boolean") ||
    (group.expiryEnabled !== null && typeof group.expiryEnabled !== "boolean") ||
    (group.expiry !== null && !text(group.expiry, 64)) ||
    (group.autoTypeSetting !== null && typeof group.autoTypeSetting !== "boolean") ||
    (group.autoTypeSequence !== null && !text(group.autoTypeSequence, 65_536)) ||
    typeof group.searchingInherited !== "boolean" ||
    typeof group.autoTypeInherited !== "boolean" ||
    !text(group.autoTypeInheritedSequence, 65_536) ||
    (group.iconIndex !== null &&
      (!Number.isInteger(group.iconIndex) ||
        group.iconIndex < 0 ||
        group.iconIndex > 4_294_967_295)) ||
    (group.customIcon !== null &&
      (typeof group.customIcon !== "string" || !uuidPattern.test(group.customIcon)))
  )
    return fail();
  return {
    uuid: group.uuid,
    name: group.name,
    notes: group.notes,
    tags: [...group.tags],
    inheritedTags: copyGroupInheritedTags(group.inheritedTags, group.uuid),
    searchingSetting: group.searchingSetting,
    expiryEnabled: group.expiryEnabled,
    expiry: group.expiry,
    autoTypeSetting: group.autoTypeSetting,
    autoTypeSequence: group.autoTypeSequence,
    searchingInherited: group.searchingInherited,
    autoTypeInherited: group.autoTypeInherited,
    autoTypeInheritedSequence: group.autoTypeInheritedSequence,
    iconIndex: group.iconIndex,
    customIcon: group.customIcon,
    customData: copyGroupCustomData(group.customData),
  };
}

export function copyGroupPropertyIcon(value: unknown): GroupPropertyIconChange {
  if (!value || typeof value !== "object" || Array.isArray(value)) return fail();
  const icon = value as GroupPropertyIconChange;
  if (icon.kind === "default" && Object.keys(icon).every((key) => key === "kind"))
    return { kind: "default" };
  if (
    icon.kind === "builtIn" &&
    Object.keys(icon).every((key) => ["kind", "index"].includes(key)) &&
    Number.isInteger(icon.index) &&
    icon.index >= 0 &&
    icon.index <= 68
  )
    return { kind: "builtIn", index: icon.index };
  if (
    icon.kind === "custom" &&
    Object.keys(icon).every((key) => ["kind", "uuid"].includes(key)) &&
    typeof icon.uuid === "string" &&
    uuidPattern.test(icon.uuid)
  )
    return { kind: "custom", uuid: icon.uuid };
  return fail();
}

export function groupPropertyIcon(group: GroupPropertyValues): GroupPropertyIconChange {
  if (group.customIcon) return { kind: "custom", uuid: group.customIcon };
  return group.iconIndex === null
    ? { kind: "default" }
    : { kind: "builtIn", index: group.iconIndex };
}

export function sameGroupPropertyIcon(
  a: GroupPropertyIconChange,
  b: GroupPropertyIconChange,
): boolean {
  if (a.kind === "default") return b.kind === "default";
  if (a.kind === "builtIn") return b.kind === "builtIn" && a.index === b.index;
  return b.kind === "custom" && a.uuid.toLowerCase() === b.uuid.toLowerCase();
}

export function copyGroupPropertiesPatch(value: unknown): GroupPropertiesPatch {
  if (!value || typeof value !== "object" || Array.isArray(value)) return fail();
  const source = value as GroupPropertiesPatch;
  if (
    Object.keys(source).some(
      (key) =>
        ![
          "name",
          "notes",
          "tags",
          "searching",
          "expiry",
          "autoType",
          "icon",
          "customDataRemove",
        ].includes(key),
    )
  )
    return fail();
  const patch: GroupPropertiesPatch = {};
  if (source.customDataRemove !== undefined) {
    if (!customDataKeys(source.customDataRemove)) return fail();
    patch.customDataRemove = [...source.customDataRemove];
  }
  if (source.icon !== undefined) patch.icon = copyGroupPropertyIcon(source.icon);
  if (source.name !== undefined) {
    if (!text(source.name, 4096)) return fail();
    patch.name = source.name;
  }
  if (source.notes !== undefined) {
    if (!text(source.notes, 1_048_576)) return fail();
    patch.notes = source.notes;
  }
  if (source.tags !== undefined) {
    if (!tags(source.tags)) return fail();
    patch.tags = [...source.tags];
  }
  if (source.searching !== undefined) {
    if (!["inherit", "enabled", "disabled"].includes(source.searching)) return fail();
    patch.searching = source.searching;
  }
  if (source.autoType !== undefined) {
    const autoType = source.autoType;
    if (
      !autoType ||
      typeof autoType !== "object" ||
      Array.isArray(autoType) ||
      Object.keys(autoType).some((key) => !["enabled", "sequence"].includes(key))
    )
      return fail();
    const copied: GroupAutoTypePropertiesPatch = {};
    if (autoType.enabled !== undefined) {
      if (!["inherit", "enabled", "disabled"].includes(autoType.enabled)) return fail();
      copied.enabled = autoType.enabled;
    }
    if (autoType.sequence !== undefined) {
      const sequence = autoType.sequence;
      if (!sequence || typeof sequence !== "object" || Array.isArray(sequence)) return fail();
      if (sequence.kind === "inherit") {
        if (Object.keys(sequence).some((key) => key !== "kind")) return fail();
        copied.sequence = { kind: "inherit" };
      } else if (sequence.kind === "override") {
        if (
          Object.keys(sequence).some((key) => !["kind", "value"].includes(key)) ||
          !text(sequence.value, 65_536)
        )
          return fail();
        copied.sequence = { kind: "override", value: sequence.value };
      } else return fail();
    }
    patch.autoType = copied;
  }
  if (source.expiry !== undefined) {
    const expiry = source.expiry;
    if (!expiry || typeof expiry !== "object" || Array.isArray(expiry)) return fail();
    if (expiry.kind === "never") {
      if (Object.keys(expiry).some((key) => key !== "kind")) return fail();
      patch.expiry = { kind: "never" };
    } else if (expiry.kind === "at") {
      if (
        Object.keys(expiry).some((key) => !["kind", "value"].includes(key)) ||
        !text(expiry.value, 64) ||
        !validUtcExpiry(expiry.value)
      )
        return fail();
      patch.expiry = { kind: "at", value: expiry.value };
    } else return fail();
  }
  return patch;
}

export function localGroupExpiry(value: string | null): string {
  if (!value) return "";
  const date = new Date(value);
  if (!Number.isFinite(date.getTime()) || date.getFullYear() < 1 || date.getFullYear() > 9999)
    return "";
  const pad = (part: number, width = 2) => String(part).padStart(width, "0");
  return (
    `${pad(date.getFullYear(), 4)}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}` +
    `T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`
  );
}

function groupExpiryIso(value: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})(?::(\d{2}))?$/.exec(value);
  if (!match) return fail();
  const [year, month, day, hour, minute, second] = match
    .slice(1)
    .map((part) => Number(part ?? "0"));
  const date = new Date(
    `${match[1]}-${match[2]}-${match[3]}T${match[4]}:${match[5]}:${match[6] ?? "00"}`,
  );
  if (
    !Number.isFinite(date.getTime()) ||
    date.getFullYear() !== year ||
    date.getMonth() + 1 !== month ||
    date.getDate() !== day ||
    date.getHours() !== hour ||
    date.getMinutes() !== minute ||
    date.getSeconds() !== second ||
    year < 1 ||
    year > 9999
  )
    return fail();
  return date.toISOString();
}

export interface GroupPropertiesLocalDraft {
  name: string;
  notes: string;
  tags: string;
  searching: GroupSearchingChoice;
  expiryEnabled: boolean;
  expiryLocal: string;
  autoType: GroupSearchingChoice;
  autoTypeSequenceMode: "inherit" | "override";
  autoTypeSequence: string;
  icon: GroupPropertyIconChange;
  customDataRemove: string[];
}

export function groupSearchingChoice(flag: boolean | null): GroupSearchingChoice {
  return flag === null ? "inherit" : flag ? "enabled" : "disabled";
}

export function buildGroupPropertiesPatch(
  original: GroupPropertyValues,
  draft: GroupPropertiesLocalDraft,
): GroupPropertiesPatch {
  if (!["inherit", "override"].includes(draft.autoTypeSequenceMode)) return fail();
  const patch: GroupPropertiesPatch = {};
  if (!customDataKeys(draft.customDataRemove)) return fail();
  const customDataKeysInSource = new Set(original.customData.map((item) => item.key));
  if (draft.customDataRemove.some((key) => !customDataKeysInSource.has(key))) return fail();
  if (draft.customDataRemove.length) patch.customDataRemove = [...draft.customDataRemove];
  if (!sameGroupPropertyIcon(draft.icon, groupPropertyIcon(original)))
    patch.icon = copyGroupPropertyIcon(draft.icon);
  if (draft.name !== original.name) patch.name = draft.name;
  if (draft.notes !== (original.notes ?? "")) patch.notes = draft.notes;
  if (draft.tags !== original.tags.join(", ")) patch.tags = parseEditableTags(draft.tags);
  if (draft.searching !== groupSearchingChoice(original.searchingSetting))
    patch.searching = draft.searching;
  const autoType: GroupAutoTypePropertiesPatch = {};
  if (draft.autoType !== groupSearchingChoice(original.autoTypeSetting))
    autoType.enabled = draft.autoType;
  const originalSequenceMode = original.autoTypeSequence ? "override" : "inherit";
  if (
    draft.autoTypeSequenceMode !== originalSequenceMode ||
    (draft.autoTypeSequenceMode === "override" &&
      draft.autoTypeSequence !== original.autoTypeSequence)
  ) {
    autoType.sequence =
      draft.autoTypeSequenceMode === "inherit"
        ? { kind: "inherit" }
        : { kind: "override", value: draft.autoTypeSequence };
  }
  if (Object.keys(autoType).length) patch.autoType = autoType;
  const dateChanged = draft.expiryLocal !== localGroupExpiry(original.expiry);
  if (draft.expiryEnabled !== (original.expiryEnabled === true) || dateChanged) {
    patch.expiry = draft.expiryEnabled
      ? {
          kind: "at",
          value:
            !dateChanged && original.expiry ? original.expiry : groupExpiryIso(draft.expiryLocal),
        }
      : { kind: "never" };
  }
  return copyGroupPropertiesPatch(patch);
}
