/** Supported KeePass AceAutoTypeCtxFlags; title is mandatory, password absent. */
export const DEFAULT_AUTOTYPE_CTX_FLAGS = 0x2b;
export const AUTOTYPE_PICKER_COLUMNS = [
  { bit: 0x2, label: "autoType.pickerUsername" },
  { bit: 0x8, label: "autoType.pickerUrl" },
  { bit: 0x10, label: "autoType.pickerNotes" },
  { bit: 0x20, label: "autoType.pickerSequence" },
  { bit: 0x40, label: "autoType.pickerComments" },
] as const;

export function normalizeAutoTypeCtxFlags(value: unknown): number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 0x7f
    ? (value & 0x7b) | 0x1
    : DEFAULT_AUTOTYPE_CTX_FLAGS;
}
