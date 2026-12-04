<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import type { DisplayFont, FontSizeUnit } from "$lib/types/settings";
  import { DEFAULT_DISPLAY_FONT, normalizeDisplayFont } from "$lib/utils/display-font";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import FontFamilySettings from "$lib/components/settings/FontFamilySettings.svelte";
  import FontSizeSettings from "$lib/components/settings/FontSizeSettings.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  let { kind }: { kind: "standardFont" | "passwordFont" } = $props();
  const lang = $derived($appSettings.general.language);
  const font = $derived($appSettings.general[kind]);
  let fontReset = $state(0);
  const title = $derived(
    t(lang, kind === "standardFont" ? "settings.standardFont" : "settings.passwordFont"),
  );
  function change<K extends keyof DisplayFont>(key: K, value: DisplayFont[K]): void {
    appSettings.updateGeneral(kind, normalizeDisplayFont({ ...font, [key]: value }));
  }

  function changeFamily(family: DisplayFont["family"], customFamily: string): void {
    appSettings.updateGeneral(kind, normalizeDisplayFont({ ...font, family, customFamily }));
  }

  function changeSize(size: number, sizeUnit: FontSizeUnit): void {
    appSettings.updateGeneral(kind, normalizeDisplayFont({ ...font, size, sizeUnit }));
  }

  function resetFont(): void {
    fontReset += 1;
    appSettings.updateGeneral(kind, { ...DEFAULT_DISPLAY_FONT });
  }
</script>

<section class="setting-card" aria-label={title}>
  <div class="setting-heading">
    <span class="setting-icon"><AppIcon name="keyboard" size={17} /></span>
    <div>
      <strong>{title}</strong>
      <p>
        {t(
          lang,
          kind === "standardFont" ? "settings.standardFontDesc" : "settings.passwordFontDesc",
        )}
      </p>
    </div>
  </div>
  <div class="setting-row">
    <span class="settings-label">{t(lang, "settings.useCustomFont")}</span>
    <Toggle
      checked={font.enabled}
      ariaLabel={`${title}: ${t(lang, "settings.useCustomFont")}`}
      onchange={(value) => change("enabled", value)}
    />
  </div>
  {#if font.enabled}
    {#key kind}
      {#key fontReset}
        <FontFamilySettings
          family={font.family}
          customFamily={font.customFamily}
          label={t(lang, "settings.previewFontFamily")}
          defaultLabel={t(lang, "settings.fontFamilyDefault")}
          ariaLabel={`${title}: ${t(lang, "settings.previewFontFamily")}`}
          onchange={changeFamily}
        />
        <FontSizeSettings
          size={font.size}
          sizeUnit={font.sizeUnit}
          maxPixels={20}
          label={t(lang, "settings.previewFontSize")}
          ariaLabel={`${title}: ${t(lang, "settings.previewFontSize")}`}
          onchange={changeSize}
        />
      {/key}
    {/key}
    <div class="setting-row">
      <span class="settings-label">{t(lang, "settings.previewFontBold")}</span>
      <Toggle
        checked={font.bold}
        ariaLabel={`${title}: ${t(lang, "settings.previewFontBold")}`}
        onchange={(value) => change("bold", value)}
      />
    </div>
    <div class="setting-row">
      <span class="settings-label">{t(lang, "settings.previewFontItalic")}</span>
      <Toggle
        checked={font.italic}
        ariaLabel={`${title}: ${t(lang, "settings.previewFontItalic")}`}
        onchange={(value) => change("italic", value)}
      />
    </div>
    <div class="setting-row">
      <span class="settings-label">{t(lang, "settings.previewFontUnderline")}</span>
      <Toggle
        checked={font.underline}
        ariaLabel={`${title}: ${t(lang, "settings.previewFontUnderline")}`}
        onchange={(value) => change("underline", value)}
      />
    </div>
    <div class="setting-row">
      <span class="settings-label">{t(lang, "settings.previewFontStrikeout")}</span>
      <Toggle
        checked={font.strikeout}
        ariaLabel={`${title}: ${t(lang, "settings.previewFontStrikeout")}`}
        onchange={(value) => change("strikeout", value)}
      />
    </div>
    <div class="setting-row">
      <span
        class:password-font={kind === "passwordFont"}
        style:font-size={kind === "standardFont" ? "var(--font-size-base)" : undefined}
        aria-label={`${title}: ${t(lang, "settings.fontSample")}`}>AaBbCc 012345 !@#$</span
      >
    </div>
  {/if}
  <div class="setting-row">
    <Button variant="action" onclick={resetFont}>
      {t(lang, "settings.previewFontReset")}
    </Button>
  </div>
</section>
