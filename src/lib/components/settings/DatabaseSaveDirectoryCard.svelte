<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
  import { normalizeDatabaseSaveDirectory } from "$lib/utils/database-save-path";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import { t } from "$lib/i18n";

  const current = $derived($appSettings.database.fileSaveAsDirectory);
  const lang = $derived($appSettings.general.language);
  const supported = isTauriRuntime() && !isMobile();
  let saved = $state(untrack(() => current));
  let draft = $state(untrack(() => saved));
  let busy = $state(false);
  let error = $state("");
  let generation = 0;
  $effect(() => {
    if (current !== saved) {
      saved = current;
      draft = current;
      error = "";
      busy = false;
      generation++;
    }
  });
  onDestroy(() => {
    generation++;
  });

  async function choose(): Promise<void> {
    if (!supported || busy) return;
    const run = ++generation;
    busy = true;
    error = "";
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        defaultPath: normalizeDatabaseSaveDirectory(draft) || undefined,
      });
      if (run !== generation || typeof selected !== "string") return;
      draft = selected;
    } catch {
      if (run === generation) error = t(lang, "database.saveDirectoryFailed");
    } finally {
      if (run === generation) busy = false;
    }
  }

  async function apply(): Promise<void> {
    if (!supported || busy) return;
    const value = normalizeDatabaseSaveDirectory(draft);
    if (draft !== "" && value === "") {
      error = t(lang, "database.saveDirectoryInvalid");
      return;
    }
    const run = ++generation;
    busy = true;
    error = "";
    saved = value;
    appSettings.updateDatabase("fileSaveAsDirectory", value);
    try {
      await appSettings.flush(true);
    } catch {
      if (run === generation) error = t(lang, "database.saveDirectoryFailed");
    } finally {
      if (run === generation) busy = false;
    }
  }
</script>

<section class="setting-card">
  <div class="setting-heading">
    <span class="setting-icon"><AppIcon name="folder" size={17} /></span>
    <div>
      <strong>{t(lang, "database.saveDirectory")}</strong>
      <p>{t(lang, "database.saveDirectoryDesc")}</p>
    </div>
  </div>
  <div class="directory-controls">
    <div class="directory-input">
      <TextField
        id="database-save-directory"
        ariaLabel={t(lang, "database.saveDirectory")}
        size="control"
        mono
        maxlength={4096}
        bind:value={draft}
        disabled={!supported || busy}
        placeholder={t(lang, "database.saveDirectoryDefault")}
        oninput={() => (error = "")}
      />
    </div>
    <div class="directory-actions">
      <Button variant="field" disabled={!supported || busy} onclick={() => void choose()}>
        {t(lang, "database.saveDirectoryBrowse")}
      </Button>
      <Button
        variant="field"
        disabled={!supported || busy || draft === ""}
        onclick={() => {
          draft = "";
          error = "";
        }}
      >
        {t(lang, "common.clear")}
      </Button>
      <Button
        variant="field"
        {busy}
        disabled={!supported || busy || (!error && draft === current)}
        onclick={() => void apply()}
      >
        {t(lang, "common.apply")}
      </Button>
    </div>
  </div>
  {#if error}<Feedback inline message={error} />{/if}
</section>

<style>
  .directory-controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-top: 12px;
  }

  .directory-input {
    flex: 1 1 180px;
    min-width: 0;
    max-width: 360px;
  }

  .directory-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
</style>
