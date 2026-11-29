<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import type { AutoTypeMatchingSettings } from "$lib/types/settings";
  import { t } from "$lib/i18n";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  interface Props {
    onclose: () => void;
    showHeader?: boolean;
  }
  let { onclose, showHeader = true }: Props = $props();
  const lang = $derived($appSettings.general.language);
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
  {#each keys as key}
    <SettingToggleCard
      icon="keyboard"
      label={t(lang, `autoType.${key}`)}
      description={t(lang, `autoType.${key}Desc`)}
      checked={options[key]}
      onchange={(checked) => change(key, checked)}
    />
  {/each}
  <p class="settings-note">{t(lang, "autoType.desc")}</p>
  <p class="auto-save-note">{t(lang, "settings.autoSaveNote")}</p>
</div>
