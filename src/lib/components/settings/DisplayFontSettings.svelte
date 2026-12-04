<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import type { DisplayFont } from "$lib/types/settings";
  import { DEFAULT_DISPLAY_FONT, normalizeDisplayFont } from "$lib/utils/display-font";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Select from "$lib/components/Select.svelte";
  import FontFamilySettings from "$lib/components/settings/FontFamilySettings.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  let { kind }: { kind: "standardFont" | "passwordFont" } = $props();
  const lang = $derived($appSettings.general.language);
  const font = $derived($appSettings.general[kind]);
  let fontReset = $state(0);
  const title = $derived(
    t(lang, kind === "standardFont" ? "settings.standardFont" : "settings.passwordFont"),
  );
  const sizeOptions = $derived([
    { value: 0, label: t(lang, "settings.previewFontDefault") },
    ...Array.from({ length: 13 }, (_, index) => ({ value: index + 8, label: `${index + 8}px` })),
  ]);
  function change<K extends keyof DisplayFont>(key: K, value: DisplayFont[K]): void {
    appSettings.updateGeneral(kind, normalizeDisplayFont({ ...font, [key]: value }));
  }

  function changeFamily(family: DisplayFont["family"], customFamily: string): void {
    appSettings.updateGeneral(kind, normalizeDisplayFont({ ...font, family, customFamily }));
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
      {/key}
    {/key}
    <div class="setting-row">
      <span class="settings-label">{t(lang, "settings.previewFontSize")}</span>
      <Select
        value={font.size}
        options={sizeOptions}
        ariaLabel={`${title}: ${t(lang, "settings.previewFontSize")}`}
        onchange={(value) => change("size", value)}
      />
    </div>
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
