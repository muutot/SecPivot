<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { appSettings, isTauriRuntime } from "$lib/services/settings";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import { t } from "$lib/i18n";

  interface Props {
    setting: "masterKeyExpiryRec" | "masterKeyExpiryForce";
  }
  let { setting }: Props = $props();
  const lang = $derived($appSettings.general.language);
  const required = $derived(setting === "masterKeyExpiryForce");
  const current = $derived($appSettings.security[setting]);
  const initial = untrack(() => current);
  let saved = $state(initial);
  let value = $state(initial);
  let busy = $state(false);
  let error = $state("");
  let generation = 0;
  $effect(() => {
    if (current !== saved) {
      saved = current;
      value = current;
      error = "";
      busy = false;
      generation++;
    }
  });
  onDestroy(() => {
    generation++;
  });

  async function applyRule(): Promise<void> {
    if (busy || !isTauriRuntime()) return;
    const run = ++generation;
    const rule = value;
    const key = setting;
    busy = true;
    error = "";
    try {
      const valid = await invoke<boolean>("validate_master_key_expiry_rule", { rule });
      if (run !== generation || key !== setting) return;
      if (!valid) {
        error = t(lang, "security.keyExpiryInvalid");
        return;
      }
      appSettings.updateSecurity(key, rule);
    } catch (failure) {
      if (run === generation) error = String(failure);
    } finally {
      if (run === generation) busy = false;
    }
  }
</script>

<section class="setting-card">
  <div class="setting-heading rule-heading">
    <span class="setting-icon"><AppIcon name="key" size={17} /></span>
    <div class="rule-copy">
      <strong>{t(lang, required ? "security.keyExpiryForce" : "security.keyExpiryRec")}</strong>
      <p>{t(lang, required ? "security.keyExpiryForceDesc" : "security.keyExpiryRecDesc")}</p>
    </div>
    <div class="rule-controls">
      <div class="rule-input">
        <TextField
          size="control"
          bind:value
          disabled={busy}
          ariaLabel={t(lang, required ? "security.keyExpiryForce" : "security.keyExpiryRec")}
          placeholder="P90D / 2027-01-01T00:00:00Z"
          oninput={() => (error = "")}
        />
      </div>
      <Button
        variant="field"
        disabled={busy || value === current || !isTauriRuntime()}
        {busy}
        onclick={() => void applyRule()}
      >
        {t(lang, "common.apply")}
      </Button>
    </div>
  </div>
  <p class="settings-note">{t(lang, "security.keyExpiryFormat")}</p>
  {#if error}<Feedback inline message={error} />{/if}
</section>

<style>
  .setting-heading.rule-heading {
    flex-wrap: wrap;
    gap: 8px 10px;
  }

  .rule-copy {
    flex: 1 1 200px;
    min-width: 0;
  }

  .rule-controls {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 0 1 auto;
    min-width: 0;
    max-width: 100%;
  }

  .rule-input {
    flex: 0 1 280px;
    width: 280px;
    min-width: 0;
  }

  .settings-note {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
