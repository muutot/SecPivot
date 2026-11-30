import { get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
import { vault, isVaultClosePending } from "$lib/services/vault";
import { lockVault } from "$lib/services/security";
import { reportCloseError } from "$lib/services/vault-close";
import { clearClipboard } from "$lib/utils/clipboard";

/** One poll in flight across settings navigation. Native tickets bind every
 * workspace lifetime; this view guard also refuses A→B→A renderer replies. */
export function installGlobalIdleLock(): () => void {
  if (!isTauriRuntime() || isMobile()) return () => {};
  let disposed = false;
  let supported = false;
  let running = false;
  let generation = 0;
  let signature = "";
  let activeEpoch: symbol | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const enabled = () =>
    supported && !!vault.get() && get(appSettings).security.lockAfterGlobalSeconds > 0;
  const clearTimer = () => {
    if (timer !== undefined) clearTimeout(timer);
    timer = undefined;
  };
  const schedule = () => {
    clearTimer();
    if (!disposed && !running && enabled()) timer = setTimeout(() => void poll(), 1000);
  };
  const sync = () => {
    const id = vault.getActiveSessionId();
    const nextEpoch = id ? vault.getSessionEpoch(id) : undefined;
    const next = JSON.stringify([
      id,
      get(vault.tabs).map((tab) => tab.sessionId),
      get(appSettings).security.lockAfterGlobalSeconds,
    ]);
    if (signature === next && activeEpoch === nextEpoch) return;
    signature = next;
    activeEpoch = nextEpoch;
    generation++;
    schedule();
  };
  async function poll(): Promise<void> {
    clearTimer();
    if (disposed || running || !enabled()) return;
    running = true;
    const query = generation;
    const current = () => !disposed && query === generation && enabled() && !isVaultClosePending();
    try {
      if (!current()) return;
      await appSettings.flush(true);
      if (!current()) return;
      const token = await invoke<string | null>("global_idle_lock_request");
      if (
        !current() ||
        typeof token !== "string" ||
        !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(token)
      )
        return;
      try {
        await lockVault({ globalIdleToken: token, preserveClipboard: true, whenCurrent: current });
        if (!disposed && !vault.getActiveSessionId() && get(appSettings).security.clearOnLock)
          await clearClipboard();
      } catch (error) {
        if (!disposed) reportCloseError(error, true);
      }
    } catch {
      // Configuration/API failure grants no native ticket and no lock/exit.
    } finally {
      running = false;
      schedule();
    }
  }
  const stopSettings = appSettings.subscribe(sync);
  const stopActive = vault.activeId.subscribe(sync);
  const stopTabs = vault.tabs.subscribe(sync);
  const stopVault = vault.subscribe(sync);
  void invoke<boolean>("global_idle_lock_supported")
    .then((value) => {
      if (disposed) return;
      supported = value === true;
      schedule();
    })
    .catch(() => {});
  return () => {
    disposed = true;
    generation++;
    clearTimer();
    stopSettings();
    stopActive();
    stopTabs();
    stopVault();
  };
}
