import { get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
import { vault, isVaultClosePending } from "$lib/services/vault";

type Owner = { generation: number; id: string; ids: string[]; epoch: symbol | undefined };
type Lease = { token: string; generation: number; renewAt: number };
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;

/** Observe scalar activity only. Native time and native active-end leases reject
 * paused/queued/stale events; no key, pointer position or field value enters IPC. */
export function installNativeApplicationIdle(
  onAvailable: (available: boolean) => void,
  onActivityAccepted: (startedAt: number) => void,
  onPeriodChanged: () => void,
): {
  activity: (event: Event) => void;
  dispose: () => void;
} {
  if (!isTauriRuntime() || isMobile()) return { activity: () => {}, dispose: () => {} };
  let disposed = false;
  let available = false;
  let capabilityGeneration = 0;
  let generation = 0;
  let signature = "";
  let periodSignature = "";
  let epoch: symbol | undefined;
  let lease: Lease | undefined;
  let queued: Owner | undefined;
  let running = false;
  let lastSentAt = Number.NEGATIVE_INFINITY;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let previousMinutes = get(appSettings).security.autoLockMinutes;
  const now = () => performance.now();
  const clearTimer = () => {
    if (timer !== undefined) clearTimeout(timer);
    timer = undefined;
  };
  const setAvailable = (value: boolean) => {
    if (disposed || available === value) return;
    available = value;
    generation++;
    lease = undefined;
    queued = undefined;
    clearTimer();
    onAvailable(value);
  };
  const capture = (): Owner | undefined => {
    const id = vault.getActiveSessionId();
    if (
      !id ||
      !vault.get() ||
      !available ||
      disposed ||
      isVaultClosePending() ||
      get(appSettings).security.autoLockMinutes <= 0 ||
      document.visibilityState !== "visible" ||
      !document.hasFocus()
    )
      return;
    return {
      generation,
      id,
      ids: get(vault.tabs)
        .map((tab) => tab.sessionId)
        .sort(),
      epoch: vault.getSessionEpoch(id),
    };
  };
  const current = (owner: Owner) => {
    const active = capture();
    return (
      !!active &&
      owner.generation === active.generation &&
      owner.id === active.id &&
      owner.epoch === active.epoch &&
      JSON.stringify(owner.ids) === JSON.stringify(active.ids)
    );
  };
  const schedule = () => {
    if (disposed || running || !queued || timer !== undefined) return;
    timer = setTimeout(() => void send(), Math.max(0, 1000 - (now() - lastSentAt)));
  };
  async function send(): Promise<void> {
    clearTimer();
    const owner = queued;
    queued = undefined;
    if (!owner || !current(owner) || running) return;
    running = true;
    lastSentAt = now();
    try {
      if (!lease || lease.generation !== owner.generation || now() >= lease.renewAt) {
        const token = await invoke<string | null>("application_idle_lock_observe", {
          sessionId: owner.id,
          workspaceSessionIds: owner.ids,
        });
        if (!current(owner) || typeof token !== "string" || !uuid.test(token)) return;
        // Native lease is30s. Renew on actual activity, never via a heartbeat.
        lease = { token, generation: owner.generation, renewAt: now() + 20_000 };
      }
      if (!current(owner)) return;
      const token = lease.token;
      const accepted = await invoke<boolean>("application_idle_lock_activity", {
        activityToken: token,
      });
      if (current(owner) && accepted === true) onActivityAccepted(lastSentAt);
      if (current(owner) && accepted !== true && lease?.token === token) lease = undefined;
    } catch {
      // Preserve the browser/mobile timer path if native activity IPC fails.
      if (current(owner)) setAvailable(false);
    } finally {
      running = false;
      schedule();
    }
  }
  const sync = () => {
    const id = vault.getActiveSessionId();
    const nextEpoch = id ? vault.getSessionEpoch(id) : undefined;
    const minutes = get(appSettings).security.autoLockMinutes;
    const next = JSON.stringify([
      id,
      get(vault.tabs)
        .map((tab) => tab.sessionId)
        .sort(),
      minutes,
    ]);
    const nextPeriod = JSON.stringify([
      get(vault.tabs)
        .map((tab) => tab.sessionId)
        .sort(),
      minutes,
    ]);
    if (periodSignature !== nextPeriod) {
      periodSignature = nextPeriod;
      if (available) onPeriodChanged();
    }
    if (minutes !== previousMinutes) {
      previousMinutes = minutes;
      void appSettings.flush(true).catch(() => setAvailable(false));
    }
    if (signature === next && epoch === nextEpoch) return;
    signature = next;
    epoch = nextEpoch;
    generation++;
    lease = undefined;
    queued = undefined;
    clearTimer();
  };
  const stopSettings = appSettings.subscribe(sync);
  const stopActive = vault.activeId.subscribe(sync);
  const stopTabs = vault.tabs.subscribe(sync);
  const stopVault = vault.subscribe(sync);
  const stopCapability = listen<boolean>("background-idle-capability", ({ payload }) => {
    if (disposed || payload !== false) return;
    capabilityGeneration++;
    setAvailable(false);
  });
  void stopCapability
    .then(async () => {
      const query = capabilityGeneration;
      const supported = await invoke<boolean>("application_idle_lock_supported");
      if (!disposed && query === capabilityGeneration) setAvailable(supported === true);
    })
    .catch(() => setAvailable(false));
  return {
    activity: (event) => {
      if (!event.isTrusted) return;
      const owner = capture();
      if (!owner) return;
      queued = owner;
      schedule();
    },
    dispose: () => {
      disposed = true;
      generation++;
      lease = undefined;
      queued = undefined;
      clearTimer();
      stopSettings();
      stopActive();
      stopTabs();
      stopVault();
      void stopCapability.then((stop) => stop()).catch(() => {});
    },
  };
}
