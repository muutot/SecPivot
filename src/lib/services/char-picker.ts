/** Ephemeral character-selection UI. Hidden values stay native; this
 * controller stores only positions until an explicit reveal succeeds. */
export interface CharPickerRequest {
  id: string;
  length: number;
  count: number;
  hidden: boolean;
  remainingMs: number;
  kind?: "characters" | "passwordReference";
}
export interface CharPickerPreview {
  selected: string | null;
  source: string | null;
}
export interface CharPickerState {
  request: CharPickerRequest | null;
  indices: number[];
  hidden: boolean;
  selected: string | null;
  source: string | null;
  busy: boolean;
  error: boolean;
}
interface Dependencies {
  query: () => Promise<CharPickerRequest | null>;
  reply: (
    id: string,
    indices: number[],
    hidden: boolean,
    accept: boolean,
  ) => Promise<CharPickerPreview>;
  cancel: (id: string) => Promise<unknown>;
  canRevealSource: () => boolean;
  publish: (state: CharPickerState) => void;
}
function empty(): CharPickerState {
  return {
    request: null,
    indices: [],
    hidden: true,
    selected: null,
    source: null,
    busy: false,
    error: false,
  };
}
function valid(request: CharPickerRequest | null): request is CharPickerRequest {
  return (
    !!request &&
    typeof request.id === "string" &&
    /^[a-f0-9-]{36}$/i.test(request.id) &&
    Number.isInteger(request.length) &&
    (request.kind === "passwordReference"
      ? request.length === 0 && request.count === 0 && request.hidden === true
      : (request.kind === undefined || request.kind === "characters") && request.length > 0) &&
    request.length <= 4096 &&
    Number.isInteger(request.count) &&
    request.count >= 0 &&
    request.count <= 4096 &&
    typeof request.hidden === "boolean" &&
    Number.isFinite(request.remainingMs) &&
    request.remainingMs > 0 &&
    request.remainingMs <= 120_000
  );
}

export class CharPickerController {
  private state = empty();
  private generation = 0;
  private disposed = false;
  private querying = false;
  private queryAgain = false;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private expiry: ReturnType<typeof setTimeout> | undefined;
  constructor(private readonly dependencies: Dependencies) {}

  private publish(next: CharPickerState): void {
    if (this.disposed) return;
    this.state = next;
    this.dependencies.publish(next);
  }
  private cancelTimers(): void {
    if (this.timer !== undefined) clearTimeout(this.timer);
    if (this.expiry !== undefined) clearTimeout(this.expiry);
    this.timer = undefined;
    this.expiry = undefined;
  }
  private close(): void {
    this.generation++;
    this.cancelTimers();
    this.publish(empty());
  }
  closed(id: string): void {
    if (this.state.request?.id === id) this.close();
  }
  concealSource(): void {
    if (!this.dependencies.canRevealSource() && this.state.source !== null) {
      this.publish({ ...this.state, source: null });
    }
  }

  async sync(): Promise<void> {
    if (this.disposed) return;
    if (this.querying) {
      this.queryAgain = true;
      return;
    }
    this.querying = true;
    const generation = this.generation;
    try {
      const request = await this.dependencies.query();
      if (this.disposed || generation !== this.generation) return;
      if (!valid(request)) {
        this.close();
        return;
      }
      if (this.state.request?.id !== request.id) {
        this.generation++;
        this.cancelTimers();
        this.publish({ ...empty(), request, hidden: request.hidden });
        const id = request.id;
        this.expiry = setTimeout(() => {
          if (this.state.request?.id === id) this.dismiss();
        }, request.remainingMs);
        if (!request.hidden) void this.apply([], false);
      }
      this.concealSource();
      if (this.timer !== undefined) clearTimeout(this.timer);
      this.timer = setTimeout(() => void this.sync(), 250);
    } catch {
      if (!this.disposed && generation === this.generation) this.dismiss();
    } finally {
      this.querying = false;
      if (this.queryAgain && !this.disposed) {
        this.queryAgain = false;
        void this.sync();
      }
    }
  }

  private async apply(indices: number[], hidden: boolean): Promise<boolean> {
    const request = this.state.request;
    if (
      !request ||
      request.kind === "passwordReference" ||
      this.state.busy ||
      this.disposed ||
      indices.length > 4096 ||
      (request.count > 0 && indices.length > request.count) ||
      indices.some((index) => !Number.isInteger(index) || index < 0 || index >= request.length)
    )
      return false;
    const generation = this.generation;
    // Conceal immediately, before waiting for IPC; old replies cannot reveal a
    // replacement request because every completion owns this generation.
    this.publish({
      ...this.state,
      indices: [...indices],
      hidden,
      busy: true,
      error: false,
      selected: null,
      source: null,
    });
    try {
      const preview = await this.dependencies.reply(request.id, [...indices], hidden, false);
      if (this.disposed || generation !== this.generation || this.state.request?.id !== request.id)
        return false;
      if (
        (preview.selected !== null &&
          (typeof preview.selected !== "string" || preview.selected.length > 4096)) ||
        (preview.source !== null &&
          (typeof preview.source !== "string" || preview.source.length !== request.length))
      ) {
        this.dismiss();
        return false;
      }
      this.publish({
        ...this.state,
        busy: false,
        selected: hidden ? null : preview.selected,
        source: hidden || !this.dependencies.canRevealSource() ? null : preview.source,
      });
      return true;
    } catch {
      if (!this.disposed && generation === this.generation) {
        this.publish({ ...this.state, busy: false, selected: null, source: null, error: true });
      }
      return false;
    }
  }

  async select(index: number, start: number, end: number): Promise<void> {
    const indices = [...this.state.indices];
    start = Math.max(0, Math.min(indices.length, start));
    end = Math.max(start, Math.min(indices.length, end));
    indices.splice(start, end - start, index);
    if (await this.apply(indices, this.state.hidden)) {
      const request = this.state.request;
      // The official picker accepts automatically at the requested count.
      if (request && request.count > 0 && this.state.indices.length === request.count)
        await this.confirm();
    }
  }
  async remove(start: number, end: number): Promise<void> {
    const indices = [...this.state.indices];
    start = Math.max(0, Math.min(indices.length, start));
    end = Math.max(start, Math.min(indices.length, end));
    indices.splice(start, end - start);
    await this.apply(indices, this.state.hidden);
  }
  async setHidden(hidden: boolean): Promise<void> {
    await this.apply(this.state.indices, hidden);
  }
  async clear(): Promise<void> {
    await this.apply([], this.state.hidden);
  }

  async confirm(): Promise<void> {
    const request = this.state.request;
    if (
      !request ||
      this.state.busy ||
      this.disposed ||
      (request.count > 0 && this.state.indices.length !== request.count) ||
      (request.kind === "passwordReference" &&
        (this.state.indices.length !== 0 || !this.state.hidden))
    )
      return;
    const generation = this.generation;
    this.publish({ ...this.state, busy: true, error: false, selected: null, source: null });
    try {
      await this.dependencies.reply(request.id, [...this.state.indices], this.state.hidden, true);
      if (!this.disposed && generation === this.generation) this.close();
    } catch {
      if (!this.disposed && generation === this.generation)
        this.publish({ ...this.state, busy: false, error: true });
    }
  }
  dismiss(): void {
    const id = this.state.request?.id;
    this.close();
    if (id) void this.dependencies.cancel(id).catch(() => {});
  }
  dispose(): void {
    if (this.disposed) return;
    this.dismiss();
    this.disposed = true;
    this.state = empty();
  }
}
