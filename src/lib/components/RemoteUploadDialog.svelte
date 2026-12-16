<script lang="ts">
  import { untrack } from "svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import Select from "$lib/components/Select.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import {
    activeRemoteProfile,
    appSettings,
    findRemoteProfile,
    remoteProfilePath,
  } from "$lib/services/settings";
  import { vault } from "$lib/services/vault";
  import { t } from "$lib/i18n";
  import type { RemoteProfilePath } from "$lib/types/settings";
  import type { RemoteMode } from "$lib/types/vault";

  interface Props {
    /** Profile selected when the dialog opens, if the page has one. */
    initialProfile?: RemoteProfilePath | null;
    /** Base name proposed for the remote object key. */
    suggestedKey: string;
    busy?: boolean;
    error?: string | null;
    /** Key that already exists remotely, waiting for an overwrite decision. */
    conflictKey?: string | null;
    whenCurrent: () => boolean;
    onsubmit: (
      profile: RemoteProfilePath,
      key: string,
      mode: RemoteMode,
      overwrite: boolean,
    ) => Promise<void>;
    onclose: () => void;
  }

  let {
    initialProfile = null,
    suggestedKey,
    busy = false,
    error = null,
    conflictKey = null,
    whenCurrent,
    onsubmit,
    onclose,
  }: Props = $props();

  const lang = $derived($appSettings.general.language);
  const profiles = $derived($appSettings.remoteProfiles);
  const activeProfile = $derived(activeRemoteProfile($appSettings));
  const profileOptions = $derived(
    profiles.map((profile) => ({
      value: remoteProfilePath(profile),
      label: `${profile.settings.kind}: ${profile.name}`,
    })),
  );

  const initialProfilePath = untrack(() =>
    findRemoteProfile(profiles, initialProfile ?? $appSettings.activeRemote)
      ? (initialProfile ?? $appSettings.activeRemote)
      : remoteProfilePath(activeProfile),
  );
  let profilePath = $state<RemoteProfilePath>(initialProfilePath);
  let directory = $state(
    untrack(() => findRemoteProfile(profiles, initialProfilePath)?.settings.prefix ?? ""),
  );
  let key = $state(untrack(() => suggestedKey));
  let mode = $state<RemoteMode>("memory");
  let directoryOptions = $state<string[]>([]);
  let directoryError = $state<string | null>(null);
  let loadingDirectories = $state(true);
  let directoryRequest = 0;

  /** Compose and normalize the exact object key sent to the backend. Dot
   *  segments and control characters are rejected so both transports address
   *  one unambiguous key. */
  function remoteKeyFor(prefix: string, fileName: string): string {
    const segments = `${prefix}/${fileName}`.trim().split("/");
    const parts: string[] = [];
    for (const segment of segments) {
      const part = segment.trim();
      if (!part) continue;
      if (part === "." || part === ".." || /[\u0000-\u001f\u007f\\]/.test(part)) return "";
      parts.push(part);
    }
    return parts.join("/");
  }

  const remoteKey = $derived(remoteKeyFor(directory, key));
  const confirmed = $derived(Boolean(conflictKey) && conflictKey === remoteKey);
  const canSubmit = $derived(remoteKey.length > 0 && !busy && !loadingDirectories);

  $effect(() => {
    const currentProfile = profilePath;
    const request = ++directoryRequest;
    directoryOptions = [];
    directoryError = null;
    loadingDirectories = true;
    void (async () => {
      try {
        const objects = await vault.listRemoteObjects(currentProfile);
        if (request !== directoryRequest || !whenCurrent() || profilePath !== currentProfile)
          return;
        const parents = new Set<string>();
        for (const object of objects) {
          const separator = object.key.lastIndexOf("/");
          if (separator <= 0) continue;
          parents.add(object.key.slice(0, separator));
        }
        directoryOptions = [...parents].sort();
      } catch (cause) {
        if (request !== directoryRequest || !whenCurrent() || profilePath !== currentProfile)
          return;
        directoryError = cause instanceof Error ? cause.message : String(cause);
      } finally {
        if (request === directoryRequest && whenCurrent()) loadingDirectories = false;
      }
    })();
  });

  function submit(): void {
    if (!canSubmit || !whenCurrent()) return;
    if (!findRemoteProfile(profiles, profilePath)) return;
    const overwrite = Boolean(conflictKey) && conflictKey === remoteKey;
    void onsubmit(profilePath, remoteKey, mode, overwrite);
  }

  function selectProfile(path: RemoteProfilePath): void {
    if (path === profilePath) return;
    profilePath = path;
    directory = findRemoteProfile(profiles, path)?.settings.prefix ?? "";
    conflictKey = null;
  }

  function selectDirectory(path: string): void {
    directory = path;
    conflictKey = null;
  }
</script>

<ModalShell
  title={t(lang, "remoteUpload.title")}
  description={t(lang, "remoteUpload.description")}
  size="small"
  scrollable
  {onclose}
  showClose={!busy}
  closeOnEscape={!busy}
>
  <div class="upload-form">
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.profile")}</span>
      <Select
        className="upload-select"
        value={profilePath}
        ariaLabel={t(lang, "remoteUpload.profile")}
        options={profileOptions}
        onchange={selectProfile}
        disabled={busy}
      />
    </label>
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.directory")}</span>
      <Select
        className="upload-select"
        value={directory}
        ariaLabel={t(lang, "remoteUpload.directory")}
        options={[
          { value: "", label: t(lang, "remoteUpload.directoryRoot") },
          ...directoryOptions.map((path) => ({ value: path, label: path })),
        ]}
        onchange={selectDirectory}
        disabled={busy || loadingDirectories}
      />
      {#if loadingDirectories}
        <span class="upload-hint">{t(lang, "remoteUpload.directoryLoading")}</span>
      {:else if directoryError}
        <Feedback message={directoryError} inline />
      {:else if directoryOptions.length === 0}
        <span class="upload-hint">{t(lang, "remoteUpload.directoryEmpty")}</span>
      {/if}
    </label>
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.key")}</span>
      <TextField
        size="control"
        value={key}
        spellcheck={false}
        autocomplete="off"
        placeholder={t(lang, "remoteUpload.keyPlaceholder")}
        ariaLabel={t(lang, "remoteUpload.key")}
        disabled={busy}
        oninput={(event) => {
          key = event.currentTarget.value;
          conflictKey = null;
        }}
      />
    </label>
    <p class="upload-preview">
      <span>{t(lang, "remoteUpload.fullKey")}</span>
      <code>{remoteKey || "—"}</code>
    </p>
    <label class="upload-field">
      <span>{t(lang, "remoteUpload.mode")}</span>
      <Select
        className="upload-select"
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
    min-width: 0;
  }
  .upload-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    font-size: var(--font-size-secondary, 11px);
    color: var(--text-secondary);
  }
  .upload-field :global(.upload-select) {
    width: 100%;
    min-width: 0;
  }
  .upload-hint {
    color: var(--text-faint);
    font-size: var(--font-size-secondary, 11px);
  }
  .upload-preview {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }
  .upload-preview code {
    overflow-wrap: anywhere;
    color: var(--text-primary);
    font-size: var(--font-size-secondary, 11px);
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
