<script lang="ts">
  import { onMount } from "svelte";
  import { get } from "svelte/store";
  import { invoke } from "@tauri-apps/api/core";
  import { appSettings, isTauriRuntime } from "$lib/services/settings";
  import {
    HotkeyConflictController,
    type HotkeyWarning,
    type HotkeyWarningState,
  } from "$lib/services/hotkey-conflict";
  import { isAnyModalOpen } from "$lib/utils/escape-stack";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";

  let warningState = $state.raw<HotkeyWarningState>({ request: null, busy: false, error: false });
  let doNotShowAgain = $state(false);
  let controller: HotkeyConflictController | undefined;
  const lang = $derived($appSettings.general.language);

  onMount(() => {
    if (!isTauriRuntime()) return;
    controller = new HotkeyConflictController({
      settings: () => {
        const settings = get(appSettings);
        return {
          enabled: settings.integration.checkHotKeys,
          shortcut: settings.keyboard.autoTypeGlobal,
        };
      },
      available: () => document.hasFocus() && document.visibilityState === "visible",
      blocked: isAnyModalOpen,
      query: () => invoke<HotkeyWarning | null>("check_auto_type_hotkey"),
      disable: (whenCurrent) => appSettings.disableHotkeyWarning(whenCurrent),
      publish: (next) => {
        if (next.request !== warningState.request) doNotShowAgain = false;
        warningState = next;
      },
    });
    const unsubscribe = appSettings.subscribe(() => controller?.sync());
    const wake = () => controller?.wake();
    const blur = () => controller?.invalidate();
    const visibility = () => (document.visibilityState === "visible" ? wake() : blur());
    window.addEventListener("focus", wake);
    window.addEventListener("blur", blur);
    document.addEventListener("visibilitychange", visibility);
    wake();
    return () => {
      unsubscribe();
      window.removeEventListener("focus", wake);
      window.removeEventListener("blur", blur);
      document.removeEventListener("visibilitychange", visibility);
      controller?.dispose();
      controller = undefined;
    };
  });
</script>

{#if warningState.request}
  <ModalShell
    title={t(lang, "keyboard.conflictTitle")}
    description={t(lang, "keyboard.conflictDesc", { character: warningState.request.character })}
    size="small"
    prompt
    showClose={!warningState.busy}
    closeOnEscape={!warningState.busy}
    onclose={() => controller?.dismiss()}
  >
    {#snippet icon()}<AppIcon name="keyboard" size={18} />{/snippet}
    {#snippet children()}
      <p class="settings-note">{t(lang, "keyboard.conflictHint")}</p>
      <section class="setting-card toggle-card">
        <div class="setting-heading"><strong>{t(lang, "keyboard.conflictNoShow")}</strong></div>
        <Toggle
          bind:checked={doNotShowAgain}
          disabled={warningState.busy}
          ariaLabel={t(lang, "keyboard.conflictNoShow")}
        />
      </section>
      {#if warningState.error}<Feedback
          inline
          message={t(lang, "keyboard.conflictSaveFailed")}
        />{/if}
    {/snippet}
    {#snippet actions()}
      <Button
        variant="primary"
        disabled={warningState.busy}
        onclick={() => void controller?.confirm(doNotShowAgain)}>{t(lang, "common.ok")}</Button
      >
    {/snippet}
  </ModalShell>
{/if}
