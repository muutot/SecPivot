import type { EntryListDerefOptions, EntryListValuesResult, VaultState } from "$lib/types/vault";

export interface EntryListProjectionContext {
  sessionId: string;
  epoch: symbol;
  revision: number;
  source: VaultState;
  whenCurrent: () => boolean;
}

export interface EntryListProjectionState {
  values: ReadonlyMap<string, string>;
  pending: ReadonlySet<string>;
}

export interface EntryListProjectionRequest {
  context: EntryListProjectionContext;
  options: EntryListDerefOptions;
  entryIds: string[];
  columnIds: string[];
  /** Only these public cells need a query or a pending placeholder. */
  cells: string[];
}

export function entryListCellKey(entryId: string, columnId: string): string {
  return JSON.stringify([entryId.toLowerCase(), columnId]);
}

export function isEntryListProjectionColumn(columnId: string): boolean {
  return ["title", "username", "url", "notes"].includes(columnId) || columnId.startsWith("custom:");
}

interface Run {
  input: EntryListProjectionRequest;
  key: string;
  chunks: { entryIds: string[]; columnIds: string[] }[];
  values: Map<string, string>;
  pending: Set<string>;
  requestId: string | null;
  timer?: ReturnType<typeof setTimeout>;
}

interface Host {
  read: (
    context: EntryListProjectionContext,
    entryIds: string[],
    columnIds: string[],
    requestId: string,
    whenCurrent: () => boolean,
  ) => Promise<EntryListValuesResult>;
  cancel: (requestId: string) => Promise<void>;
  publish: (state: EntryListProjectionState) => void;
}

/** One viewport owns one projection. Values never survive a snapshot, policy,
 * session or viewport replacement and never enter the vault snapshot itself. */
export class EntryListValuesController {
  private run: Run | null = null;
  private disposed = false;

  constructor(private readonly host: Host) {}

  /** Guard render reads before the effect has invalidated an old viewport. */
  matches(input: EntryListProjectionRequest | null): boolean {
    const run = this.run;
    return (
      !!input &&
      !!run &&
      this.current(run) &&
      run.input.context.source === input.context.source &&
      run.input.context.sessionId === input.context.sessionId &&
      run.input.context.epoch === input.context.epoch &&
      run.input.context.revision === input.context.revision &&
      run.key === JSON.stringify([input.options, input.entryIds, input.columnIds, input.cells])
    );
  }

  update(input: EntryListProjectionRequest | null): void {
    if (this.disposed) return;
    if (!input || !input.options.enabled || !input.context.whenCurrent() || !input.cells.length) {
      this.clear();
      return;
    }
    const key = JSON.stringify([input.options, input.entryIds, input.columnIds, input.cells]);
    const previous = this.run;
    if (
      previous?.key === key &&
      previous.input.context.source === input.context.source &&
      previous.input.context.sessionId === input.context.sessionId &&
      previous.input.context.epoch === input.context.epoch &&
      previous.input.context.revision === input.context.revision
    )
      return;
    this.clear();
    const chunks: Run["chunks"] = [];
    for (let i = 0; i < input.entryIds.length; i += 256) {
      for (let j = 0; j < input.columnIds.length; j += 32) {
        chunks.push({
          entryIds: input.entryIds.slice(i, i + 256),
          columnIds: input.columnIds.slice(j, j + 32),
        });
      }
    }
    const run: Run = {
      input,
      key,
      chunks,
      values: new Map(),
      pending: new Set(input.cells),
      requestId: null,
    };
    this.run = run;
    this.publish(run);
    if (input.options.asynchronous) {
      run.timer = setTimeout(() => {
        run.timer = undefined;
        void this.process(run, 0, 0);
      }, 24);
    } else {
      void this.process(run, 0, 0);
    }
  }

  private current(run: Run): boolean {
    return !this.disposed && this.run === run && run.input.context.whenCurrent();
  }

  private publish(run: Run): void {
    if (this.current(run))
      this.host.publish({ values: new Map(run.values), pending: new Set(run.pending) });
  }

  private clear(): void {
    const previous = this.run;
    this.run = null;
    if (previous?.timer !== undefined) clearTimeout(previous.timer);
    if (previous?.requestId) void this.host.cancel(previous.requestId).catch(() => {});
    previous?.values.clear();
    previous?.pending.clear();
    this.host.publish({ values: new Map(), pending: new Set() });
  }

  private async process(run: Run, index: number, attempt: number): Promise<void> {
    if (!this.current(run)) {
      if (this.run === run) this.clear();
      return;
    }
    const chunk = run.chunks[index];
    if (!chunk) {
      run.pending.clear();
      this.publish(run);
      return;
    }
    const requestId = crypto.randomUUID();
    run.requestId = requestId;
    try {
      const result = await this.host.read(
        run.input.context,
        chunk.entryIds,
        chunk.columnIds,
        requestId,
        () => this.current(run),
      );
      if (!this.current(run)) {
        if (this.run === run) this.clear();
        return;
      }
      const options = run.input.options;
      if (
        result.revision !== run.input.context.revision ||
        result.options.enabled !== options.enabled ||
        result.options.asynchronous !== options.asynchronous ||
        result.options.andRefs !== options.andRefs ||
        !Array.isArray(result.cells) ||
        result.cells.length > chunk.entryIds.length * chunk.columnIds.length
      ) {
        throw new Error("ENTRY_LIST_STALE");
      }
      const allowed = new Set(
        chunk.entryIds.flatMap((id) => chunk.columnIds.map((col) => entryListCellKey(id, col))),
      );
      const accepted = new Map<string, string>();
      for (const cell of result.cells) {
        if (
          typeof cell.entryId !== "string" ||
          typeof cell.columnId !== "string" ||
          typeof cell.value !== "string" ||
          cell.value.length > 4096
        )
          throw new Error("ENTRY_LIST_INVALID_RESPONSE");
        const key = entryListCellKey(cell.entryId, cell.columnId);
        if (!allowed.has(key) || !run.input.cells.includes(key) || accepted.has(key))
          throw new Error("ENTRY_LIST_INVALID_RESPONSE");
        accepted.set(key, cell.value);
      }
      for (const key of allowed) run.pending.delete(key);
      for (const [key, value] of accepted) run.values.set(key, value);
      this.publish(run);
      void this.process(run, index + 1, 0);
    } catch (error) {
      if (!this.current(run)) {
        if (this.run === run) this.clear();
        return;
      }
      if (String(error).includes("ENTRY_LIST_BUSY") && attempt < 3) {
        run.timer = setTimeout(
          () => {
            run.timer = undefined;
            void this.process(run, index, attempt + 1);
          },
          60 * (attempt + 1),
        );
      } else {
        // Keep the original literal on refusal; a list read never prompts for
        // credentials or performs an implicit reveal to finish its projection.
        run.pending.clear();
        this.publish(run);
      }
    } finally {
      if (run.requestId === requestId) run.requestId = null;
    }
  }

  dispose(): void {
    this.clear();
    this.disposed = true;
  }
}
