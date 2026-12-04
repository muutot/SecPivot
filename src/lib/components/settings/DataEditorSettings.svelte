<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import type { DataEditorFont } from "$lib/types/settings";
  import {
    DEFAULT_DATA_EDITOR_FONT,
    normalizeDataEditorFont,
  } from "$lib/utils/data-editor-settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Select from "$lib/components/Select.svelte";
  import FontFamilySettings from "$lib/components/settings/FontFamilySettings.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  const lang = $derived($appSettings.general.language);
  const font = $derived($appSettings.general.dataEditorFont);
  let fontReset = $state(0);
  const sizeOptions = $derived([
    { value: 0, label: t(lang, "settings.previewFontDefault") },
    ...Array.from({ length: 25 }, (_, index) => ({ value: index + 8, label: `${index + 8}px` })),
  ]);
  function changeFont<K extends keyof DataEditorFont>(key: K, value: DataEditorFont[K]): void {
    appSettings.updateGeneral("dataEditorFont", normalizeDataEditorFont({ ...font, [key]: value }));
  }

  function changeFamily(family: DataEditorFont["family"], customFamily: string): void {
    appSettings.updateGeneral(
      "dataEditorFont",
      normalizeDataEditorFont({ ...font, family, customFamily }),
    );
  }

  function resetFont(): void {
    fontReset += 1;
    appSettings.updateGeneral("dataEditorFont", { ...DEFAULT_DATA_EDITOR_FONT });
  }
</script>

<SettingToggleCard
  icon="file"
  label={t(lang, "settings.previewWordWrap")}
  description={t(lang, "settings.previewWordWrapDesc")}
  checked={$appSettings.general.dataEditorWordWrap}
  onchange={(checked) => appSettings.updateGeneral("dataEditorWordWrap", checked)}
/>
<section class="setting-card">
  <div class="setting-heading">
    <span class="setting-icon"><AppIcon name="file" size={17} /></span>
    <div>
      <strong>{t(lang, "settings.previewFont")}</strong>
      <p>{t(lang, "settings.previewFontDesc")}</p>
    </div>
  </div>
  {#key fontReset}
    <FontFamilySettings
      family={font.family}
      customFamily={font.customFamily}
      label={t(lang, "settings.previewFontFamily")}
      defaultLabel={t(lang, "settings.previewFontDefault")}
      onchange={changeFamily}
    />
  {/key}
  <div class="setting-row">
    <span class="settings-label">{t(lang, "settings.previewFontSize")}</span>
    <Select
      value={font.size}
      options={sizeOptions}
      ariaLabel={t(lang, "settings.previewFontSize")}
      onchange={(value) => changeFont("size", value)}
    />
  </div>
  <div class="setting-row">
    <span class="settings-label">{t(lang, "settings.previewFontBold")}</span>
    <Toggle
      checked={font.bold}
      ariaLabel={t(lang, "settings.previewFontBold")}
      onchange={(value) => changeFont("bold", value)}
    />
  </div>
  <div class="setting-row">
    <span class="settings-label">{t(lang, "settings.previewFontItalic")}</span>
    <Toggle
      checked={font.italic}
      ariaLabel={t(lang, "settings.previewFontItalic")}
      onchange={(value) => changeFont("italic", value)}
    />
  </div>
  <div class="setting-row">
    <Button variant="action" onclick={resetFont}>
      {t(lang, "settings.previewFontReset")}
    </Button>
  </div>
</section>
