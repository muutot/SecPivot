<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { appSettings, isTauriRuntime, isMobile } from "$lib/services/settings";
  import type { AutoTypeMatchingSettings, AutoTypeSafetySettings } from "$lib/types/settings";
  import { t } from "$lib/i18n";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import AutoTypePickerColumns from "$lib/components/settings/AutoTypePickerColumns.svelte";
  import AutoTypeTimingCard from "$lib/components/settings/AutoTypeTimingCard.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  interface Props {
    onclose: () => void;
    showHeader?: boolean;
  }
  let { onclose, showHeader = true }: Props = $props();
  const lang = $derived($appSettings.general.language);
  let layoutSupported = $state(false);
  $effect(() => {
    let disposed = false;
    if (isTauriRuntime() && !isMobile()) {
      void invoke<boolean>("autotype_layout_supported")
        .then((supported) => {
          if (!disposed) layoutSupported = supported;
        })
        .catch(() => {});
    }
    return () => {
      disposed = true;
    };
  });
  const options = $derived($appSettings.integration.autoTypeMatching);
  const keys = [
    "matchTitle",
    "matchUrl",
    "matchHost",
    "matchTags",
    "normalizeDashes",
    "allowExpired",
    "alwaysShowSelection",
  ] as const;
  function change(key: keyof AutoTypeMatchingSettings, checked: boolean): void {
    appSettings.updateIntegration("autoTypeMatching", { ...options, [key]: checked });
  }
  const safety = $derived($appSettings.integration.autoTypeSafety);
  const safetyKeys = ["cancelOnWindowChange", "cancelOnTitleChange", "allowInterleaved"] as const;
  function changeSafety(
    key: Exclude<keyof AutoTypeSafetySettings, "abortOnWindows">,
    checked: boolean,
  ): void {
    appSettings.updateIntegration("autoTypeSafety", { ...safety, [key]: checked });
  }
  const initialFilters = untrack(() => safety.abortOnWindows.join("\n"));
  let savedFilters = $state(initialFilters);
  let draft = $state(initialFilters);
  let busy = $state(false);
  let error = $state("");
  let generation = 0;
  $effect(() => {
    const current = safety.abortOnWindows.join("\n");
    if (current !== savedFilters) {
      savedFilters = current;
      draft = current;
      error = "";
      busy = false;
      generation++;
    }
  });
  onDestroy(() => {
    generation++;
  });
  function cancelDraft(): void {
    draft = safety.abortOnWindows.join("\n");
    error = "";
    generation++;
  }
  async function applyFilters(): Promise<void> {
    if (busy || !isTauriRuntime() || isMobile()) return;
    const run = ++generation;
    busy = true;
    error = "";
    try {
      const patterns = draft.split(/\r?\n/);
      const valid = await invoke<string[]>("validate_autotype_abort_windows", { patterns });
      if (run !== generation) return;
      savedFilters = valid.join("\n");
      draft = savedFilters;
      appSettings.updateIntegration("autoTypeSafety", { ...safety, abortOnWindows: valid });
      await appSettings.flush(true);
    } catch (failure) {
      if (run !== generation) return;
      const row = /AUTOTYPE_FILTER_INVALID:(\d+)/.exec(String(failure));
      error = row
        ? t(lang, "autoType.abortInvalidRow", { row: row[1] })
        : String(failure).includes("AUTOTYPE_FILTER_LIMIT")
          ? t(lang, "autoType.abortLimit")
          : t(lang, "error.settingsPersistFailed");
    } finally {
      if (run === generation) busy = false;
    }
  }
</script>

{#if showHeader}
  <header>
    <div>
      <span class="eyebrow">Settings · {t(lang, "autoType.title")}</span>
      <h2>{t(lang, "autoType.title")}</h2>
      <p>{t(lang, "autoType.desc")}</p>
    </div>
    <button class="close-button" onclick={onclose} aria-label={t(lang, "common.close")}>×</button>
  </header>
{/if}

<div class="settings-scroll">
  <h3 class="settings-group-heading">{t(lang, "settings.group.autoTypeBehavior")}</h3>
  <AutoTypeTimingCard />
  {#if layoutSupported}
    <SettingToggleCard
      icon="keyboard"
      label={t(lang, "autoType.adjustKeyboardLayout")}
      description={t(lang, "autoType.adjustKeyboardLayoutDesc")}
      checked={$appSettings.integration.autoTypeAdjustKeyboardLayout}
      onchange={(checked) => appSettings.updateIntegration("autoTypeAdjustKeyboardLayout", checked)}
    />
  {/if}
  <AutoTypePickerColumns />
  <SettingToggleCard
    icon="keyboard"
    label={t(lang, "autoType.showAdvancedCommands")}
    description={t(lang, "autoType.showAdvancedCommandsDesc")}
    checked={$appSettings.general.showAdvAutoTypeCommands}
    onchange={(checked) => appSettings.updateGeneral("showAdvAutoTypeCommands", checked)}
  />
  <h3 class="settings-group-heading">{t(lang, "settings.group.autoTypeMatching")}</h3>
  {#each keys as key}
    <SettingToggleCard
      icon="keyboard"
      label={t(lang, `autoType.${key}`)}
      description={t(lang, `autoType.${key}Desc`)}
      checked={options[key]}
      onchange={(checked) => change(key, checked)}
    />
  {/each}
  <h3 class="settings-group-heading">{t(lang, "settings.group.autoTypeSafety")}</h3>
  {#each safetyKeys as key}
    <SettingToggleCard
      icon="keyboard"
      label={t(lang, `autoType.${key}`)}
      description={t(lang, `autoType.${key}Desc`)}
      checked={safety[key]}
      disabled={isMobile()}
      onchange={(checked) => changeSafety(key, checked)}
    />
  {/each}
  <h3 class="settings-group-heading">{t(lang, "settings.group.autoTypeExclude")}</h3>
  <section class="setting-card">
    <label class="settings-label" for="autotype-abort-windows"
      >{t(lang, "autoType.abortOnWindows")}</label
    >
    <p class="settings-note">{t(lang, "autoType.abortOnWindowsDesc")}</p>
    <TextField
      id="autotype-abort-windows"
      multiline
      rows={4}
      mono
      spellcheck={false}
      bind:value={draft}
      disabled={busy || isMobile()}
      oninput={() => (error = "")}
    />
    <div class="abort-filter-footer">
      <p class="settings-note">{t(lang, "autoType.abortSyntax")}</p>
      <div class="abort-filter-actions">
        <Button variant="action" disabled={busy || draft === savedFilters} onclick={cancelDraft}
          >{t(lang, "common.cancel")}</Button
        >
        <Button
          variant="action"
          {busy}
          disabled={busy || isMobile() || !isTauriRuntime() || (!error && draft === savedFilters)}
          onclick={() => void applyFilters()}>{t(lang, "common.apply")}</Button
        >
      </div>
    </div>
    {#if error}<Feedback inline message={error} />{/if}
  </section>
  {#if !showHeader}
    <p class="settings-note">{t(lang, "autoType.desc")}</p>
  {/if}
  <p class="auto-save-note">{t(lang, "settings.autoSaveNote")}</p>
</div>

<style>
  .abort-filter-footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    min-width: 0;
    margin-top: 8px;
  }

  .abort-filter-footer > .settings-note {
    flex: 1 1 200px;
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .abort-filter-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    min-width: 0;
    margin-left: auto;
  }
</style>
