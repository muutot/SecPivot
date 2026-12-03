<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { get } from "svelte/store";
  import { open } from "@tauri-apps/plugin-dialog";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Select from "$lib/components/Select.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import MasterPasswordFields from "$lib/components/MasterPasswordFields.svelte";
  import { appSettings } from "$lib/services/settings";
  import { passwordRepeatMatches } from "$lib/utils/password-repeat";
  import { t } from "$lib/i18n";
  import type { XmlExportScope } from "$lib/types/vault";

  interface Props {
    groupUuid: string | null;
    initialScope?: "all" | "group";
    selectedUuids: readonly string[];
    busy?: boolean;
    whenCurrent: () => boolean;
    onconfirm: (
      scope: XmlExportScope,
      key: { password: string; keyfile: string | null } | null,
    ) => Promise<void>;
    onclose: () => void;
  }
  let {
    groupUuid,
    selectedUuids,
    initialScope = "all",
    busy = false,
    whenCurrent,
    onconfirm,
    onclose,
  }: Props = $props();
  let scope = $state<"all" | "group" | "entries">(
    untrack(() => (initialScope === "group" && groupUuid ? "group" : "all")),
  );
  let password = $state("");
  let confirmPassword = $state("");
  let showPassword = $state(false);
  let keyfile = $state<string | null>(null);
  let picking = $state(false);
  let submitting = $state(false);
  let error = $state("");
  let alive = true;
  let pickerGeneration = 0;
  const lang = $derived($appSettings.general.language);
  const blocked = $derived(busy || picking || submitting);
  const options = $derived([
    { value: "all" as const, label: t(lang, "exportScope.all") },
    ...(groupUuid ? [{ value: "group" as const, label: t(lang, "exportScope.group") }] : []),
    ...(selectedUuids.length > 0 && selectedUuids.length <= 4096
      ? [
          {
            value: "entries" as const,
            label: t(lang, "exportScope.entries", { count: selectedUuids.length }),
          },
        ]
      : []),
  ]);

  function clearKey(): void {
    pickerGeneration++;
    password = "";
    confirmPassword = "";
    showPassword = false;
    keyfile = null;
    error = "";
  }
  $effect(() => {
    if (!$appSettings.database.exportMasterKeySpec) clearKey();
  });
  onDestroy(() => {
    alive = false;
    clearKey();
  });

  async function pickKeyfile(): Promise<void> {
    if (blocked || !whenCurrent() || !get(appSettings).database.exportMasterKeySpec) return;
    const generation = ++pickerGeneration;
    picking = true;
    try {
      const selected = await open({ multiple: false, directory: false });
      if (
        alive &&
        generation === pickerGeneration &&
        whenCurrent() &&
        get(appSettings).database.exportMasterKeySpec &&
        typeof selected === "string"
      ) {
        keyfile = selected;
        error = "";
      }
    } catch {
      if (alive && generation === pickerGeneration && whenCurrent())
        error = t(lang, "kdbxExport.keyfileFailed");
    } finally {
      if (alive) picking = false;
    }
  }

  async function confirm(): Promise<void> {
    if (blocked || !whenCurrent()) return;
    const settings = get(appSettings);
    const ownKey = settings.database.exportMasterKeySpec;
    if (
      ownKey &&
      !passwordRepeatMatches(
        password,
        confirmPassword,
        showPassword,
        settings.security.repeatPasswordOnlyWhenHidden,
      )
    ) {
      error = t(lang, "security.mismatch");
      return;
    }
    if (ownKey && password.length === 0 && !keyfile) {
      error = t(lang, "security.needKey");
      return;
    }
    const selection: XmlExportScope | null =
      scope === "all"
        ? { kind: "all" }
        : scope === "group" && groupUuid
          ? { kind: "group", uuid: groupUuid }
          : scope === "entries" && selectedUuids.length > 0 && selectedUuids.length <= 4096
            ? { kind: "entries", uuids: [...selectedUuids] }
            : null;
    if (!selection) return;
    let submittedPassword = ownKey ? password : "";
    const submittedKeyfile = ownKey ? keyfile : null;
    clearKey();
    submitting = true;
    try {
      await onconfirm(
        selection,
        ownKey ? { password: submittedPassword, keyfile: submittedKeyfile } : null,
      );
    } finally {
      submittedPassword = "";
      if (alive) submitting = false;
    }
  }
</script>

<ModalShell
  title={t(lang, "menu.exportKdbx")}
  description={t(lang, "kdbxExport.description")}
  size="medium"
  scrollable
  closeOnEscape={!blocked}
  {onclose}
>
  <div class="export-options">
    <label
      ><span>{t(lang, "exportScope.label")}</span><Select
        value={scope}
        {options}
        ariaLabel={t(lang, "exportScope.label")}
        disabled={blocked}
        onchange={(value) => (scope = value)}
      /></label
    >
    <SettingToggleCard
      icon="folder"
      label={t(lang, "database.exportParentGroups")}
      description={t(lang, "database.exportParentGroupsDesc")}
      checked={$appSettings.database.exportParentGroups}
      disabled={blocked || scope === "all"}
      onchange={(checked) => appSettings.updateDatabase("exportParentGroups", checked)}
    />
    <SettingToggleCard
      icon="key"
      label={t(lang, "database.exportMasterKeySpec")}
      description={t(lang, "database.exportMasterKeySpecDesc")}
      checked={$appSettings.database.exportMasterKeySpec}
      disabled={blocked}
      onchange={(checked) => {
        clearKey();
        appSettings.updateDatabase("exportMasterKeySpec", checked);
      }}
    />
    {#if $appSettings.database.exportMasterKeySpec}
      <div>
        <MasterPasswordFields
          repeat
          size="control"
          busy={blocked}
          bind:password
          bind:confirm={confirmPassword}
          bind:showPassword
          passwordLabel={t(lang, "kdbxExport.password")}
          confirmLabel={t(lang, "security.confirmPasswordLabel")}
        />
        <div class="keyfile-row">
          <span class="keyfile-name">{keyfile ?? t(lang, "security.noKeyfile")}</span>
          <Button variant="field" disabled={blocked} onclick={() => void pickKeyfile()}
            >{t(lang, "vault.pickKeyfileTitle")}</Button
          >
          {#if keyfile}<Button variant="field" disabled={blocked} onclick={() => (keyfile = null)}
              >{t(lang, "common.clear")}</Button
            >{/if}
        </div>
      </div>
    {/if}
    {#if selectedUuids.length > 4096}<Feedback
        inline
        message={t(lang, "exportScope.selectionLimit")}
      />{/if}
    {#if error}<Feedback inline message={error} />{/if}
  </div>
  {#snippet actions()}
    <Button disabled={blocked} onclick={onclose}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" disabled={blocked} onclick={() => void confirm()}
      >{t(lang, "page.export")}</Button
    >
  {/snippet}
</ModalShell>

<style>
  .export-options {
    display: grid;
    gap: 8px;
    min-width: 0;
  }
  label {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  span {
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }
  .keyfile-row {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
    flex-wrap: wrap;
  }
  .keyfile-name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
