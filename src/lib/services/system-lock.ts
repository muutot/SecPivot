import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
import { reconcileNativeWorkspace, setNativeVaultClosePending } from "$lib/services/vault";

type SystemNotification = {
  requestId: string;
  phase: "closing" | "closed" | "retained";
  closedSessionIds: string[];
};
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
const sessionId = (id: unknown): id is string =>
  typeof id === "string" && id.length > 0 && id.length <= 128 && !/[\u0000-\u001f\u007f]/.test(id);

/** Native system/minimize locking survives WebView suspension. This listener
 * synchronizes sessions and policy; it performs no lock, clipboard or OS action. */
export function installSystemLock(): () => void {
  if (!isTauriRuntime()) return () => {};
  let disposed = false;
  let signature = "";
  const requests = new Set<string>();
  const stop: Promise<UnlistenFn> = listen<SystemNotification>(
    "background-system-lock",
    ({ payload }) => {
      if (
        disposed ||
        !payload ||
        typeof payload.requestId !== "string" ||
        !uuid.test(payload.requestId) ||
        !Array.isArray(payload.closedSessionIds) ||
        payload.closedSessionIds.length > 1024 ||
        !payload.closedSessionIds.every(sessionId)
      )
        return;
      if (payload.phase === "closing") {
        if (payload.closedSessionIds.length !== 0 || requests.size >= 16) return;
        requests.add(payload.requestId);
        setNativeVaultClosePending(payload.requestId, true);
      } else if (payload.phase === "closed" || payload.phase === "retained") {
        requests.delete(payload.requestId);
        setNativeVaultClosePending(payload.requestId, false);
        // The existing topology queue queries current native sessions. A delayed
        // event cannot wipe a different session opened after the originating close.
        void reconcileNativeWorkspace(
          payload.phase === "closed" ? payload.closedSessionIds : [],
        ).catch(() => {});
      }
    },
  );
  void stop.catch(() => {});
  const stopMobileResume = isMobile()
    ? listen("background-system-lock-resumed", () => {
        if (disposed) return;
        // Events are advisory. Query current native topology after every
        // Android resume so a missed pause/close delivery cannot leave a stale
        // unlocked view.
        void reconcileNativeWorkspace().catch(() => {});
      })
    : null;
  void stopMobileResume?.catch(() => {});
  const stopSettings = appSettings.subscribe((settings) => {
    const next = JSON.stringify([
      settings.security.lockOnWindowMinimize,
      settings.security.lockOnSessionSwitch,
      settings.security.lockOnSuspend,
      settings.security.lockOnRemoteControlChange,
      settings.security.autoSaveOnClose,
      settings.security.clearOnLock,
      settings.security.minimizeAfterLocking,
      settings.security.rememberPassword,
      settings.security.alwaysExitInsteadOfLocking,
      settings.rpc.keepSessionAfterLock,
    ]);
    if (disposed || signature === next) return;
    signature = next;
    void appSettings.flush(true).catch(() => {});
  });
  // Remount after a native close reconciles even when its events were missed.
  void stop
    .then(() => {
      if (!disposed) return reconcileNativeWorkspace();
    })
    .catch(() => {});
  return () => {
    disposed = true;
    stopSettings();
    for (const id of requests) setNativeVaultClosePending(id, false);
    requests.clear();
    void stop.then((unlisten) => unlisten()).catch(() => {});
    void stopMobileResume?.then((unlisten) => unlisten()).catch(() => {});
  };
}
