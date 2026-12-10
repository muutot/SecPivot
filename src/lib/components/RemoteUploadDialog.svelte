<script lang="ts">
  import { untrack } from "svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import Select from "$lib/components/Select.svelte";
  import { activeRemoteProfile, appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import type { RemoteMode } from "$lib/types/vault";

  interface Props {
    /** Base name proposed for the remote object key. */
    suggestedKey: string;
    busy?: boolean;
    error?: string | null;
    /** Key that already exists remotely, waiting for an overwrite decision. */
    conflictKey?: string | null;
    whenCurrent: () => boolean;
    onsubmit: (key: string, mode: RemoteMode, overwrite: boolean) => Promise<void>;
    onclose: () => void;
  }

  let {
    suggestedKey,
    busy = false,
    error = null,
    conflictKey = null,
    whenCurrent,
    onsubmit,
    onclose,
  }: Props = $props();

  const lang = $derived($appSettings.general.language);
  const profile = $derived(activeRemoteProfile($appSettings));
  const profileLabel = $derived(profile ? profile.name : $appSettings.activeRemote);

  let key = $state(untrack(() => suggestedKey));
  let mode = $state<RemoteMode>("memory");

  const confirmed = $derived(Boolean(conflictKey) && conflictKey === key.trim());
  const canSubmit = $derived(key.trim().length > 0 && !busy);

  function submit(): void {
    if (!canSubmit || !whenCurrent()) return;
    const trimmed = key.trim();
    void onsubmit(trimmed, mode, Boolean(conflictKey) && conflictKey === trimmed);
  }
</script>

<ModalShell
  title={t(lang, "remoteUpload.title")}
  description={t(lang, "remoteUpload.description")}
  size="small"
  {onclose}
  showClose={!busy}
  closeOnEscape={!busy}
>
  <div class="upload-form">
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.profile")}</span>
      <strong class="upload-profile">
        <AppIcon name="cloud" size={14} />
        {profileLabel}
      </strong>
    </label>
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.key")}</span>
      <input
        type="text"
        bind:value={key}
        oninput={() => (conflictKey = null)}
        disabled={busy}
        spellcheck="false"
        autocomplete="off"
        placeholder={t(lang, "remoteUpload.keyPlaceholder")}
        aria-label={t(lang, "remoteUpload.key")}
      />
    </label>
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.mode")}</span>
      <Select
        value={mode}
        ariaLabel={t(lang, "remoteUpload.mode")}
        options={[
          { value: "memory" as RemoteMode, label: t(lang, "remoteUpload.modeMemory") },
          { value: "local" as RemoteMode, label: t(lang, "remoteUpload.modeLocal") },
        ]}
        onchange={(value) => (mode = value)}
        disabled={busy}
      />
    </label>
    {#if conflictKey}
      <p class="upload-warning" role="status">
        {t(lang, "remoteUpload.conflict", { key: conflictKey })}
      </p>
    {/if}
    {#if error}<Feedback message={error} inline />{/if}
  </div>
  {#snippet actions()}
    <Button variant="plain" disabled={busy} onclick={onclose}>
      {t(lang, "common.cancel")}
    </Button>
    <Button
      variant={confirmed ? "danger" : "primary"}
      {busy}
      disabled={!canSubmit}
      onclick={submit}
    >
      {confirmed ? t(lang, "remoteUpload.overwrite") : t(lang, "remoteUpload.submit")}
    </Button>
  {/snippet}
</ModalShell>

<style>
  .upload-form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .upload-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--font-size-secondary, 11px);
    color: var(--muted-text);
  }
  .upload-field input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-color);
    border-radius: 6px;
    color: var(--text-color);
    background: var(--input-bg, var(--surface-bg));
    font-size: var(--font-size-primary, 12px);
  }
  .upload-field input:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .upload-profile {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-color);
    font-size: var(--font-size-primary, 12px);
    font-weight: 500;
  }
  .upload-warning {
    margin: 0;
    padding: 7px 9px;
    border: 1px solid color-mix(in srgb, var(--warning-color, #d9a441) 40%, transparent);
    border-radius: 6px;
    color: color-mix(in srgb, var(--warning-color, #d9a441) 82%, white);
    background: color-mix(in srgb, var(--warning-color, #d9a441) 12%, var(--surface-bg));
    font-size: var(--font-size-secondary, 11px);
  }
</style>
