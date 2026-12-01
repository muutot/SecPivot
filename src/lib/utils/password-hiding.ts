import type { VaultEntry } from "$lib/types/vault";
import type { SecuritySettings } from "$lib/types/settings";

/** Only nonsecret visibility choices are stored. New database opens reset
 * the main view unless the user explicitly asks to remember its state. */
export class PasswordHidingWorkspace {
  private known = new Set<string>();

  observe(sessionIds: readonly string[], remember: boolean): boolean {
    const next = new Set(sessionIds);
    const opened = sessionIds.some((id) => !this.known.has(id));
    this.known = next;
    return opened && !remember;
  }
}

export function entryWindowPasswordHidden(
  settings: SecuritySettings,
  passwordColumnVisible = true,
): boolean {
  return settings.separateHidingSettings
    ? settings.hideInEntryWindow
    : settings.hidePasswordsMain || !passwordColumnVisible;
}

/** A mask must not disclose whether an absent/empty protected value exists
 * unless the explicit empty-value preference is enabled. Unknown is masked. */
export function hiddenPasswordText(empty: boolean, unhideEmpty: boolean, mask = "••••••"): string {
  return empty && unhideEmpty ? "" : mask;
}

export function entryPasswordEmpty(entry: VaultEntry): boolean {
  return entry.hasPassword === false || (entry.hasPassword === undefined && entry.password === "");
}

/** Plaintext belongs only to the currently rendered entry objects. This
 * bounded-concurrency reader discards replies after hide, scroll, replacement
 * or destruction. It never adds values to the vault/configuration snapshot. */
export class VisiblePasswordCache {
  private generation = 0;
  private values = new Map<VaultEntry, string>();
  private queue: VaultEntry[] = [];
  private read: ((entry: VaultEntry) => Promise<string | null>) | undefined;
  private activeReads = 0;
  private pumping = false;
  private notifying = false;

  constructor(private readonly changed: () => void) {}

  value(entry: VaultEntry): string | undefined {
    return this.values.get(entry);
  }

  clear(): void {
    this.generation += 1;
    this.queue = [];
    this.read = undefined;
    this.values.clear();
    this.notifyChanged();
  }

  synchronize(
    entries: readonly VaultEntry[],
    hidden: boolean,
    read: (entry: VaultEntry) => Promise<string | null>,
  ): void {
    this.generation += 1;
    this.values.clear();
    this.queue = hidden ? [] : [...new Set(entries)].filter((entry) => !entryPasswordEmpty(entry));
    this.read = hidden ? undefined : read;
    this.notifyChanged();
    this.pump();
  }

  private notifyChanged(): void {
    if (this.notifying) return;
    this.notifying = true;
    try {
      this.changed();
    } finally {
      this.notifying = false;
    }
  }

  private pump(): void {
    if (this.pumping) return;
    this.pumping = true;
    try {
      while (this.activeReads < 4 && this.queue.length > 0 && this.read) {
        const entry = this.queue.shift()!;
        const generation = this.generation;
        const read = this.read;
        this.activeReads += 1;
        void this.load(entry, generation, read);
      }
    } finally {
      this.pumping = false;
    }
  }

  private async load(
    entry: VaultEntry,
    generation: number,
    read: (entry: VaultEntry) => Promise<string | null>,
  ): Promise<void> {
    let value: string | null = null;
    try {
      value = await read(entry);
    } catch {
      /* The cell stays masked. */
    } finally {
      this.activeReads -= 1;
      try {
        if (generation === this.generation && value !== null) {
          this.values.set(entry, value);
          this.notifyChanged();
        }
      } finally {
        this.pump();
      }
    }
  }
}
