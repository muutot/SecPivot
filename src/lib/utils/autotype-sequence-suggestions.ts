import type { AutoTypeSequenceSuggestions } from "$lib/types/vault";
import { isAutoTypeSequenceLiteral } from "$lib/utils/autotype-sequence";

/** Copy a complete bounded response; no source field is resolved or discarded. */
export function copyAutoTypeSequenceSuggestions(value: unknown): AutoTypeSequenceSuggestions {
  const fail = (): never => {
    throw new Error("AUTOTYPE_SEQUENCE_SUGGESTIONS_INVALID");
  };
  if (!value || typeof value !== "object" || Array.isArray(value)) return fail();
  const object = value as Record<string, unknown>;
  const keys = Object.keys(object);
  if (
    keys.length !== 4 ||
    keys.some((key) => !["revision", "groupUuid", "groupSequence", "sequences"].includes(key)) ||
    !Number.isSafeInteger(object.revision) ||
    (object.revision as number) < 0 ||
    typeof object.groupUuid !== "string" ||
    !/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(object.groupUuid) ||
    !isAutoTypeSequenceLiteral(object.groupSequence) ||
    !Array.isArray(object.sequences) ||
    object.sequences.length > 4096
  )
    return fail();
  const seen = new Set<string>();
  let bytes = 0;
  const sequences: string[] = [];
  const encoder = new TextEncoder();
  for (const sequence of Array.from(object.sequences)) {
    if (!isAutoTypeSequenceLiteral(sequence) || sequence.length === 0 || seen.has(sequence))
      return fail();
    bytes += encoder.encode(sequence).length;
    if (bytes > 1_048_576) return fail();
    seen.add(sequence);
    sequences.push(sequence);
  }
  if (
    !seen.has(object.groupSequence) ||
    !seen.has("{USERNAME}{TAB}{PASSWORD}{ENTER}") ||
    !seen.has("{PASSWORD}")
  )
    return fail();
  return {
    revision: object.revision as number,
    groupUuid: object.groupUuid,
    groupSequence: object.groupSequence,
    sequences,
  };
}
