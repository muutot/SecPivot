<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  const general = $derived($appSettings.general);
  const lang = $derived(general.language);
  let draft = $state("");
  const valid = $derived(/^\d{1,3}$/.test(draft) && Number(draft) <= 100);

  $effect(() => {
    draft = String(general.recentFilesMax);
  });

  function change(event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement }): void {
    draft = event.currentTarget.value;
    if (/^\d{1,3}$/.test(draft) && Number(draft) <= 100) {
      appSettings.updateGeneral("recentFilesMax", Number(draft));
    }
  }
</script>

<section class="setting-card">
  <div class="setting-heading">
    <span class="setting-icon"><AppIcon name="clock" size={17} /></span>
    <div>
      <strong>{t(lang, "settings.recentFilesMax")}</strong>
      <p>{t(lang, "settings.recentFilesMaxDesc")}</p>
    </div>
  </div>
  <div class="setting-row">
    <span class="settings-label">{t(lang, "settings.recentFilesMax")}</span>
    <div style="width: 96px; flex-shrink: 0;">
      <TextField
        numeric
        type="number"
        size="control"
        min={0}
        max={100}
        step={1}
        value={draft}
        invalid={!valid}
        ariaLabel={t(lang, "settings.recentFilesMax")}
        oninput={change}
      />
    </div>
  </div>
  {#if !valid}<p class="settings-note warn">{t(lang, "settings.recentFilesMaxInvalid")}</p>{/if}
  <div class="setting-row">
    <span class="settings-note"
      >{t(lang, "settings.recentFilesCount", { count: general.recentFiles.length })}</span
    >
    <Button
      variant="action"
      disabled={general.recentFiles.length === 0}
      onclick={() => appSettings.updateGeneral("recentFiles", [])}
    >
      {t(lang, "settings.clearRecentFiles")}
    </Button>
  </div>
</section>
