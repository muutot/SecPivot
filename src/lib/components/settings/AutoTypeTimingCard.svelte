<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { appSettings, isTauriRuntime, isMobile } from "$lib/services/settings";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import { t } from "$lib/i18n";
  const lang = $derived($appSettings.general.language);
  const current = $derived($appSettings.integration.autoTypeInterKeyDelay);
  const supported = isTauriRuntime() && !isMobile();
  let saved = $state(untrack(() => current));
  let draft = $state(untrack(() => String(saved)));
  let busy = $state(false);
  let error = $state("");
  let generation = 0;
  $effect(() => {
    if (current !== saved) {
      saved = current;
      draft = String(current);
      error = "";
      generation++;
      busy = false;
    }
  });
  onDestroy(() => {
    generation++;
  });
  async function apply(): Promise<void> {
    if (!supported || busy) return;
    const raw = String(draft).trim();
    const value = Number(raw);
    if (!/^-?\d+$/.test(raw) || !Number.isInteger(value) || value < -1 || value > 2147483647) {
      error = t(lang, "autoType.delayInvalid");
      return;
    }
    const run = ++generation;
    busy = true;
    error = "";
    saved = value;
    draft = String(value);
    appSettings.updateIntegration("autoTypeInterKeyDelay", value);
    try {
      await appSettings.flush(true);
    } catch {
      if (run === generation) error = t(lang, "error.settingsPersistFailed");
    } finally {
      if (run === generation) busy = false;
    }
  }
</script>

<section class="setting-card">
  <label class="settings-label" for="autotype-inter-key-delay"
    >{t(lang, "autoType.interKeyDelay")}</label
  >
  <p class="settings-note">{t(lang, "autoType.interKeyDelayDesc")}</p>
  <TextField
    id="autotype-inter-key-delay"
    type="number"
    size="control"
    numeric
    min={-1}
    max={2147483647}
    step={1}
    bind:value={draft}
    disabled={!supported || busy}
    invalid={Boolean(error)}
    oninput={() => (error = "")}
    onkeydown={(event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        void apply();
      }
    }}
  />
  <p class="settings-note">{t(lang, "autoType.delaySyntax")}</p>
  <div class="setting-row">
    <Button
      variant="action"
      disabled={!supported || busy || String(draft) === "-1"}
      onclick={() => {
        draft = "-1";
        error = "";
      }}>{t(lang, "autoType.defaultDelay")}</Button
    >
    <Button
      variant="action"
      {busy}
      disabled={!supported || busy || (!error && Number(draft) === current)}
      onclick={() => void apply()}>{t(lang, "common.apply")}</Button
    >
  </div>
  {#if error}<Feedback inline message={error} />{/if}
</section>
