<script lang="ts">
  import { onMount } from "svelte";
  import "../app.css";
  import { appSettings } from "$lib/services/settings";
  import { vault } from "$lib/services/vault";
  import { applySettingsToDocument } from "$lib/services/settings-bootstrap";
  import {
    installAutoLock,
    installFocusLock,
    lockVaultAutomatically,
  } from "$lib/services/security";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import BridgeApprovalPrompt from "$lib/components/BridgeApprovalPrompt.svelte";
  import RpcSideChannelPrompt from "$lib/components/RpcSideChannelPrompt.svelte";
  import TipsHost from "$lib/components/TipsHost.svelte";
  import HotkeyConflictPrompt from "$lib/components/HotkeyConflictPrompt.svelte";
  import CharPickerPrompt from "$lib/components/CharPickerPrompt.svelte";
  import { installSystemLock } from "$lib/services/system-lock";
  import { installGlobalIdleLock } from "$lib/services/global-idle-lock";

  let { children } = $props();

  /** The TCATO overlay window loads this SPA with a `#/tcato` hash. It must
   * not install idle/focus locks: blurring the overlay while typing into the
   * target app would lock the vault out from under the injection. */
  const isTcatoOverlay =
    typeof window !== "undefined" && window.location.hash.startsWith("#/tcato");

  if (typeof document !== "undefined") {
    applySettingsToDocument();
  }

  onMount(() => {
    const unsubscribe = appSettings.subscribe((s) => {
      applySettingsToDocument();
    });
    // Kill middle-button autoscroll globally: WebView2/Chromium engages it on
    // mousedown, so a capture-phase preventDefault here beats any element
    // handler (which would otherwise fire too late, on auxclick/mouseup).
    const onMiddleDown = (event: MouseEvent): void => {
      if (event.button === 1) event.preventDefault();
    };
    document.addEventListener("mousedown", onMiddleDown, true);
    // Auto-lock lives here (not in +page) so it survives navigation to
    // /settings; focus-lock already lived here.
    const stopFocusLock = isTcatoOverlay ? () => {} : installFocusLock();
    const stopAutoLock = isTcatoOverlay ? () => {} : installAutoLock();
    const stopSystemLock = isTcatoOverlay ? () => {} : installSystemLock();
    const stopGlobalIdleLock = isTcatoOverlay ? () => {} : installGlobalIdleLock();
    // System tray "锁定数据库" action. Keep the promise: if cleanup runs
    // before listen() resolves, the then-callback still unregisters.
    let stopTrayLock: Promise<UnlistenFn> | undefined;
    if (!isTcatoOverlay && typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
      stopTrayLock = listen("tray-lock", () => void lockVaultAutomatically());
    }
    // Window-size persistence must survive navigation to /settings — the main
    // page unmounts there and its resize listener would otherwise miss drags
    // performed while the settings view is open, causing a snap-back on return.
    let hasVault = false;
    const unsubVault = vault.subscribe((v) => {
      hasVault = !!v;
    });
    let resizeTimer: ReturnType<typeof setTimeout> | undefined;
    const rememberWindowSize = (): void => {
      if (!hasVault || isTcatoOverlay) return;
      if (resizeTimer) clearTimeout(resizeTimer);
      resizeTimer = setTimeout(() => {
        appSettings.updateGeneral("windowWidth", window.innerWidth);
        appSettings.updateGeneral("windowHeight", window.innerHeight);
      }, 300);
    };
    window.addEventListener("resize", rememberWindowSize);
    return () => {
      unsubscribe();
      unsubVault();
      document.removeEventListener("mousedown", onMiddleDown, true);
      window.removeEventListener("resize", rememberWindowSize);
      if (resizeTimer) clearTimeout(resizeTimer);
      stopFocusLock();
      stopAutoLock();
      stopSystemLock();
      stopGlobalIdleLock();
      void stopTrayLock?.then((fn) => fn());
    };
  });
</script>

{@render children()}

{#if !isTcatoOverlay}
  <BridgeApprovalPrompt />
  <RpcSideChannelPrompt />
  <TipsHost />
  <HotkeyConflictPrompt />
  <CharPickerPrompt />
{/if}
