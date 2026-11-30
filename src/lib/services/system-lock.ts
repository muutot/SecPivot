import { get } from "svelte/store";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { vault } from "$lib/services/vault";
import { lockVault } from "$lib/services/security";
import { reportCloseError } from "$lib/services/vault-close";
import { appSettings, isTauriRuntime } from "$lib/services/settings";
import { clearClipboard } from "$lib/utils/clipboard";

/** Main-layout lifetime: settings navigation retains native system locks.
 * Native admission checks saved preferences and every originating session. */
export function installSystemLock(): () => void {
  if (!isTauriRuntime()) return () => {};
  let disposed = false;
  let running = false;
  let pending: string | null = null;

  async function drain(): Promise<void> {
    if (running || disposed) return;
    running = true;
    try {
      while (!disposed && pending) {
        const token = pending;
        pending = null;
        if (!vault.get() && !vault.getActiveSessionId()) continue;
        try {
          // A refused/stale ticket must not clear the current workspace's copy.
          await lockVault({
            preserveClipboard: true,
            systemLockToken: token,
            whenCurrent: () => !disposed,
          });
          if (!disposed && !vault.getActiveSessionId() && get(appSettings).security.clearOnLock) {
            await clearClipboard();
          }
        } catch (error) {
          if (!disposed) reportCloseError(error, true);
        }
      }
    } finally {
      running = false;
    }
  }

  const stop: Promise<UnlistenFn> = listen<{ requestId: string }>(
    "workspace-lock-request",
    (event) => {
      const token = event.payload?.requestId;
      if (
        disposed ||
        typeof token !== "string" ||
        !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(token)
      )
        return;
      pending = token;
      void drain();
    },
  );
  void stop.catch(() => {});
  return () => {
    disposed = true;
    pending = null;
    void stop.then((unlisten) => unlisten()).catch(() => {});
  };
}
