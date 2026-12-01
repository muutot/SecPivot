/** An ASCII mnemonic refers to an offset in the unchanged visible label. */
export interface MenuAccessKey {
  key: string;
  index: number;
}

/** Allocate independently per sibling menu, in displayed order. Literal '&'
 * stays text; the first unused ASCII letter/digit becomes the mnemonic.
 * Disabled rows consume no keys, and labels have a finite scan boundary. */
export function assignMenuAccessKeys(
  items: readonly { label: string; disabled?: boolean }[],
): (MenuAccessKey | undefined)[] {
  const used = new Set<string>();
  return items.map((item) => {
    if (item.disabled || used.size === 36) return undefined;
    const limit = Math.min(item.label.length, 4096);
    for (let index = 0; index < limit; index++) {
      const character = item.label[index];
      if (!/^[A-Za-z0-9]$/.test(character)) continue;
      const key = character.toLowerCase();
      if (used.has(key)) continue;
      used.add(key);
      return { key, index };
    }
    return undefined;
  });
}
