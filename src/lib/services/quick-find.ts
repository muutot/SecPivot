import type { QuickFindResult } from "$lib/types/vault";

export interface QuickFindContext {
  sessionId: string;
  epoch: symbol;
  revision: number;
  query: string;
  options: QuickFindResult["options"];
  whenCurrent: () => boolean;
}

export interface QuickFindState {
  entryIds: Set<string> | null;
  pending: boolean;
  error: boolean;
}

interface Options {
  query: (
    context: QuickFindContext,
    requestId: string,
    whenCurrent: () => boolean,
  ) => Promise<QuickFindResult>;
  cancel: (requestId: string) => Promise<void>;
  publish: (state: QuickFindState) => void;
}

function sameOptions(a: QuickFindResult["options"], b: QuickFindResult["options"]): boolean {
  return (
    a.searchInPasswords === b.searchInPasswords &&
    a.derefData === b.derefData &&
    a.excludeExpired === b.excludeExpired
  );
}

/** Owns one debounced search. No search text or matched field is persisted. */
export class QuickFindController {
  private context: QuickFindContext | null = null;
  private generation = 0;
  private requestId: string | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private resolveReady: ((ready: boolean) => void) | undefined;
  private readiness = Promise.resolve(false);
  private disposed = false;

  constructor(private options: Options) {}

  update(next: QuickFindContext | null): void {
    if (this.disposed) return;
    const old = this.context;
    if (
      next &&
      old &&
      old.whenCurrent() &&
      next.sessionId === old.sessionId &&
      next.epoch === old.epoch &&
      next.revision === old.revision &&
      next.query === old.query &&
      sameOptions(next.options, old.options)
    )
      return;
    this.invalidate();
    this.context = next;
    if (!next) {
      this.options.publish({ entryIds: null, pending: false, error: false });
      return;
    }
    const generation = this.generation;
    this.options.publish({ entryIds: new Set(), pending: true, error: false });
    this.readiness = new Promise((resolve) => {
      this.resolveReady = resolve;
    });
    this.timer = setTimeout(() => {
      this.timer = undefined;
      void this.run(next, generation, 10);
    }, 120);
  }

  private invalidate(): void {
    this.generation += 1;
    if (this.timer !== undefined) clearTimeout(this.timer);
    this.timer = undefined;
    const requestId = this.requestId;
    this.requestId = null;
    if (requestId) void this.options.cancel(requestId).catch(() => undefined);
    this.resolveReady?.(false);
    this.resolveReady = undefined;
    this.context = null;
  }

  private current(context: QuickFindContext, generation: number): boolean {
    return (
      !this.disposed &&
      this.context === context &&
      this.generation === generation &&
      context.whenCurrent()
    );
  }

  private async run(context: QuickFindContext, generation: number, retries: number): Promise<void> {
    if (!this.current(context, generation)) {
      if (!this.disposed && this.context === context && this.generation === generation) {
        this.options.publish({ entryIds: new Set(), pending: false, error: false });
        this.resolveReady?.(false);
        this.resolveReady = undefined;
      }
      return;
    }
    const requestId = crypto.randomUUID();
    this.requestId = requestId;
    try {
      const result = await this.options.query(context, requestId, () =>
        this.current(context, generation),
      );
      if (!this.current(context, generation)) {
        if (!this.disposed && this.context === context && this.generation === generation) {
          this.options.publish({ entryIds: new Set(), pending: false, error: false });
          this.resolveReady?.(false);
          this.resolveReady = undefined;
        }
        return;
      }
      if (result.revision !== context.revision || !sameOptions(result.options, context.options))
        throw new Error("QUICK_FIND_STALE");
      this.options.publish({ entryIds: new Set(result.entryIds), pending: false, error: false });
      this.resolveReady?.(true);
      this.resolveReady = undefined;
    } catch (error) {
      if (!this.current(context, generation)) return;
      if (
        (String(error).includes("QUICK_FIND_BUSY") ||
          String(error).includes("QUICK_FIND_CANCELLED")) &&
        retries > 0
      ) {
        this.timer = setTimeout(() => {
          this.timer = undefined;
          void this.run(context, generation, retries - 1);
        }, 100);
        return;
      }
      this.options.publish({ entryIds: new Set(), pending: false, error: true });
      this.resolveReady?.(false);
      this.resolveReady = undefined;
    } finally {
      if (this.requestId === requestId) this.requestId = null;
      if (
        !this.disposed &&
        this.context === context &&
        this.generation === generation &&
        !context.whenCurrent()
      ) {
        this.options.publish({ entryIds: new Set(), pending: false, error: false });
        this.resolveReady?.(false);
        this.resolveReady = undefined;
      }
    }
  }

  /** Search-result focus may await this without moving the input caret early. */
  ready(): Promise<boolean> {
    return this.readiness;
  }

  /** Prevent a rendered derivation from using old IDs before the next effect. */
  matches(next: Omit<QuickFindContext, "whenCurrent">): boolean {
    const current = this.context;
    return (
      !this.disposed &&
      !!current &&
      current.whenCurrent() &&
      current.sessionId === next.sessionId &&
      current.epoch === next.epoch &&
      current.revision === next.revision &&
      current.query === next.query &&
      sameOptions(current.options, next.options)
    );
  }

  dispose(): void {
    this.disposed = true;
    this.invalidate();
    this.options.publish({ entryIds: null, pending: false, error: false });
  }
}
