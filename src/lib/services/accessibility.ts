import { readable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";

export interface AccessibilityState {
  enabled: boolean;
  systemActive: boolean;
}

// A failed system query keeps the last observation, as KeePass does. This is
// process-local metadata, never written to settings or associated with a vault.
let lastDetected = false;

/** One detector while any component subscribes; no work survives its lifetime. */
export const accessibility = readable<AccessibilityState>(
  { enabled: false, systemActive: false },
  (set) => {
    let manual = false;
    let disposed = false;
    let pending = false;
    const publish = (): void => {
      if (!disposed) set({ enabled: manual || lastDetected, systemActive: lastDetected });
    };
    const unsubscribe = appSettings.subscribe((value) => {
      manual = value.general.optimizeForScreenReader;
      publish();
    });
    if (typeof window === "undefined" || typeof document === "undefined") {
      return () => {
        disposed = true;
        unsubscribe();
      };
    }

    const refresh = async (): Promise<void> => {
      if (
        disposed ||
        pending ||
        document.visibilityState === "hidden" ||
        !isTauriRuntime() ||
        isMobile()
      )
        return;
      pending = true;
      try {
        const active = await invoke<boolean | null>("screen_reader_active");
        if (!disposed && typeof active === "boolean") {
          lastDetected = active;
          publish();
        }
      } catch {
        // An unavailable/failed read must not erase a successful observation.
      } finally {
        pending = false;
      }
    };
    const requestRefresh = (): void => {
      void refresh();
    };
    window.addEventListener("focus", requestRefresh);
    document.addEventListener("visibilitychange", requestRefresh);
    const timer = setInterval(requestRefresh, 5_000);
    requestRefresh();
    return () => {
      disposed = true;
      clearInterval(timer);
      window.removeEventListener("focus", requestRefresh);
      document.removeEventListener("visibilitychange", requestRefresh);
      unsubscribe();
    };
  },
);
