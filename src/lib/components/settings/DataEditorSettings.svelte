<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import type { DataEditorFont, FontSizeUnit } from "$lib/types/settings";
  import {
    DEFAULT_DATA_EDITOR_FONT,
    normalizeDataEditorFont,
  } from "$lib/utils/data-editor-settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import FontFamilySettings from "$lib/components/settings/FontFamilySettings.svelte";
  import FontSizeSettings from "$lib/components/settings/FontSizeSettings.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  const lang = $derived($appSettings.general.language);
  const font = $derived($appSettings.general.dataEditorFont);
  let fontReset = $state(0);
  function changeFont<K extends keyof DataEditorFont>(key: K, value: DataEditorFont[K]): void {
    appSettings.updateGeneral("dataEditorFont", normalizeDataEditorFont({ ...font, [key]: value }));
  }

  function changeFamily(family: DataEditorFont["family"], customFamily: string): void {
    appSettings.updateGeneral(
      "dataEditorFont",
      normalizeDataEditorFont({ ...font, family, customFamily }),
    );
  }

  function changeSize(size: number, sizeUnit: FontSizeUnit): void {
    appSettings.updateGeneral(
      "dataEditorFont",
      normalizeDataEditorFont({ ...font, size, sizeUnit }),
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
  <div class="font-controls">
    {#key fontReset}
      <FontFamilySettings
        family={font.family}
        customFamily={font.customFamily}
        label={t(lang, "settings.previewFontFamily")}
        defaultLabel={t(lang, "settings.previewFontDefault")}
        onchange={changeFamily}
      />
      <FontSizeSettings
        size={font.size}
        sizeUnit={font.sizeUnit}
        maxPixels={32}
        label={t(lang, "settings.previewFontSize")}
        onchange={changeSize}
      />
    {/key}
    <div class="font-style-row">
      <div class="font-toggle-grid">
        <div class="font-toggle-cell">
          <span class="settings-label">{t(lang, "settings.previewFontBold")}</span>
          <Toggle
            checked={font.bold}
            ariaLabel={t(lang, "settings.previewFontBold")}
            onchange={(value) => changeFont("bold", value)}
          />
        </div>
        <div class="font-toggle-cell">
          <span class="settings-label">{t(lang, "settings.previewFontItalic")}</span>
          <Toggle
            checked={font.italic}
            ariaLabel={t(lang, "settings.previewFontItalic")}
            onchange={(value) => changeFont("italic", value)}
          />
        </div>
        <div class="font-toggle-cell">
          <span class="settings-label">{t(lang, "settings.previewFontUnderline")}</span>
          <Toggle
            checked={font.underline}
            ariaLabel={t(lang, "settings.previewFontUnderline")}
            onchange={(value) => changeFont("underline", value)}
          />
        </div>
        <div class="font-toggle-cell">
          <span class="settings-label">{t(lang, "settings.previewFontStrikeout")}</span>
          <Toggle
            checked={font.strikeout}
            ariaLabel={t(lang, "settings.previewFontStrikeout")}
            onchange={(value) => changeFont("strikeout", value)}
          />
        </div>
      </div>
      <Button variant="action" onclick={resetFont}>
        {t(lang, "settings.previewFontReset")}
      </Button>
    </div>
  </div>
</section>
