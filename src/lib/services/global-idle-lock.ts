import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
import { reconcileNativeWorkspace, setNativeVaultClosePending } from "$lib/services/vault";

type IdleNotification = {
  requestId: string;
  phase: "closing" | "closed" | "retained";
  closedSessionIds: string[];
};
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;

/** Process-owned locking survives WebView suspension. This listener synchronizes
 * renderer state and flushes edited policy; it neither polls nor issues locks. */
export function installGlobalIdleLock(): () => void {
  if (!isTauriRuntime() || isMobile()) return () => {};
  let disposed = false;
  let signature = "";
  const requests = new Set<string>();
  const unlisten: Promise<UnlistenFn> = listen<IdleNotification>(
    "background-idle-lock",
    ({ payload }) => {
      if (
        disposed ||
        !payload ||
        typeof payload.requestId !== "string" ||
        !uuid.test(payload.requestId) ||
        !Array.isArray(payload.closedSessionIds) ||
        payload.closedSessionIds.length > 1024 ||
        !payload.closedSessionIds.every((id) => typeof id === "string" && uuid.test(id))
      )
        return;
      if (payload.phase === "closing") {
        if (payload.closedSessionIds.length !== 0 || requests.size >= 16) return;
        requests.add(payload.requestId);
        setNativeVaultClosePending(payload.requestId, true);
      } else if (payload.phase === "closed" || payload.phase === "retained") {
        requests.delete(payload.requestId);
        setNativeVaultClosePending(payload.requestId, false);
        // The backend lists current sessions: a late event cannot lock/clear a
        // newly opened workspace or run a delayed clipboard/window action.
        void reconcileNativeWorkspace(
          payload.phase === "closed" ? payload.closedSessionIds : [],
        ).catch(() => {});
      }
    },
  );
  void unlisten.catch(() => {});
  const stopSettings = appSettings.subscribe((settings) => {
    const next = JSON.stringify([
      settings.security.lockAfterGlobalSeconds,
      settings.security.exitInsteadOfLockingAfterTime,
      settings.security.alwaysExitInsteadOfLocking,
      settings.security.autoSaveOnClose,
      settings.security.clearOnLock,
      settings.security.minimizeAfterLocking,
      settings.security.rememberPassword,
      settings.rpc.keepSessionAfterLock,
    ]);
    if (disposed || signature === next) return;
    signature = next;
    void appSettings.flush(true).catch(() => {});
  });
  // A WebView mounted after a completed native close has missed its event.
  void unlisten
    .then(() => {
      if (!disposed) return reconcileNativeWorkspace();
    })
    .catch(() => {});
  return () => {
    disposed = true;
    stopSettings();
    for (const id of requests) setNativeVaultClosePending(id, false);
    requests.clear();
    void unlisten.then((stop) => stop()).catch(() => {});
  };
}
