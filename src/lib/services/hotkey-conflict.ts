/** Nonsecret Polish Ctrl+Alt+A warning lifetime; no keyboard input is sent. */
export interface HotkeyWarning {
  layoutId: string;
  character: string;
  shortcut: string;
}

export interface HotkeyWarningState {
  request: HotkeyWarning | null;
  busy: boolean;
  error: boolean;
}

interface Options {
  settings: () => { enabled: boolean; shortcut: string };
  available: () => boolean;
  blocked: () => boolean;
  query: () => Promise<HotkeyWarning | null>;
  disable: (whenCurrent: () => boolean) => Promise<boolean>;
  publish: (state: HotkeyWarningState) => void;
}

function identity(request: HotkeyWarning): string {
  return JSON.stringify([request.shortcut, request.layoutId, request.character]);
}

export class HotkeyConflictController {
  private state: HotkeyWarningState = { request: null, busy: false, error: false };
  private epoch = 0;
  private disposed = false;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private settingsKey = "";
  private dismissed = new Set<string>();
  private savingDisabled = false;

  constructor(private options: Options) {}

  private publish(state: HotkeyWarningState): void {
    this.state = state;
    this.options.publish(state);
  }

  sync(): void {
    if (this.disposed) return;
    const current = this.options.settings();
    const key = JSON.stringify([current.enabled, current.shortcut]);
    if (key === this.settingsKey) return;
    this.settingsKey = key;
    // A confirmed disable is published by the settings store before its save
    // settles. Keep the busy prompt alive until persistence succeeds/fails.
    if (this.savingDisabled && current.shortcut === this.state.request?.shortcut) return;
    this.dismissed.clear();
    this.invalidate();
    this.wake();
  }

  invalidate(): void {
    this.epoch += 1;
    if (this.timer !== undefined) clearTimeout(this.timer);
    this.timer = undefined;
    this.publish({ request: null, busy: false, error: false });
  }

  wake(): void {
    if (
      this.disposed ||
      this.state.request ||
      !this.options.available() ||
      !this.options.settings().enabled
    )
      return;
    if (this.timer !== undefined) clearTimeout(this.timer);
    const epoch = ++this.epoch;
    this.defer(epoch, 240);
  }

  private defer(epoch: number, attempts: number): void {
    this.timer = setTimeout(() => {
      this.timer = undefined;
      if (!this.current(epoch)) return;
      if (this.options.blocked()) {
        if (attempts > 0) this.defer(epoch, attempts - 1);
        return;
      }
      void this.check(epoch);
    }, 250);
  }

  private current(epoch: number): boolean {
    return !this.disposed && epoch === this.epoch && this.options.available();
  }

  private async check(epoch: number): Promise<void> {
    try {
      const request = await this.options.query();
      if (!this.current(epoch)) return;
      if (this.options.blocked()) {
        this.defer(epoch, 240);
        return;
      }
      const settings = this.options.settings();
      if (
        !request ||
        !settings.enabled ||
        settings.shortcut !== request.shortcut ||
        this.dismissed.has(identity(request))
      )
        return;
      this.publish({ request, busy: false, error: false });
    } catch {
      // Unsupported/unavailable probing is not evidence of a conflict.
    }
  }

  dismiss(): void {
    if (this.state.busy || !this.state.request) return;
    this.remember(this.state.request);
    this.invalidate();
  }

  private remember(request: HotkeyWarning): void {
    if (this.dismissed.size >= 32) this.dismissed.clear();
    this.dismissed.add(identity(request));
  }

  async confirm(doNotShowAgain: boolean): Promise<void> {
    const request = this.state.request;
    if (!request || this.state.busy || this.disposed) return;
    const epoch = this.epoch;
    const current = () =>
      this.current(epoch) &&
      this.state.request === request &&
      this.options.settings().shortcut === request.shortcut;
    this.publish({ request, busy: true, error: false });
    try {
      // Re-query the real layout before acknowledging; an obsolete warning
      // must never switch off checking for the user's new layout/hotkey.
      const latest = await this.options.query();
      if (!current()) return;
      if (!latest || identity(latest) !== identity(request)) {
        this.invalidate();
        this.wake();
        return;
      }
      if (doNotShowAgain) {
        this.savingDisabled = true;
        if (!(await this.options.disable(current))) return;
        if (!current()) return;
      }
      this.remember(request);
      this.invalidate();
    } catch {
      if (current()) this.publish({ request, busy: false, error: true });
    } finally {
      this.savingDisabled = false;
      if (current() && this.state.busy) this.publish({ ...this.state, busy: false });
    }
  }

  dispose(): void {
    this.disposed = true;
    this.invalidate();
    this.dismissed.clear();
  }
}
