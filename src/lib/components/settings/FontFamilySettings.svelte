<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import { getSystemFontFamiliesSupport } from "$lib/services/system-font-families";
  import type { DataEditorFont } from "$lib/types/settings";
  import { isLocalFontFamilyName, normalizeLocalFontFamily } from "$lib/utils/local-font-family";
  import { t } from "$lib/i18n";
  import Select from "$lib/components/Select.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import SystemFontFamilyDialog from "$lib/components/settings/SystemFontFamilyDialog.svelte";

  interface Props {
    family: DataEditorFont["family"];
    customFamily: string;
    label: string;
    defaultLabel: string;
    ariaLabel?: string;
    onchange: (family: DataEditorFont["family"], customFamily: string) => void;
  }

  let { family, customFamily, label, defaultLabel, ariaLabel, onchange }: Props = $props();
  const lang = $derived($appSettings.general.language);
  const options = $derived<{ value: DataEditorFont["family"]; label: string }[]>([
    { value: "default", label: defaultLabel },
    { value: "mono", label: t(lang, "settings.previewFontMono") },
    { value: "sans", label: t(lang, "settings.previewFontSans") },
    { value: "serif", label: t(lang, "settings.previewFontSerif") },
    { value: "custom", label: t(lang, "settings.fontFamilyCustom") },
  ]);
  const inputId = $props.id();
  let draft = $state(untrack(() => (family === "custom" ? customFamily : "")));
  let touched = $state(false);
  let syncedFamily = untrack(() => family);
  let syncedCustomFamily = untrack(() => customFamily);
  const valid = $derived(isLocalFontFamilyName(draft));
  const invalid = $derived(touched && !valid);
  let disposed = false;
  const canUseSystemFonts = getSystemFontFamiliesSupport();
  let systemDialog = $state<{
    initialValue: string;
    onselect: (name: string) => void;
    onclose: () => void;
  } | null>(null);
  let systemDialogOwner: object | undefined;

  $effect(() => {
    const nextFamily = family;
    const nextCustomFamily = customFamily;
    untrack(() => {
      if (nextFamily === syncedFamily && nextCustomFamily === syncedCustomFamily) return;
      retireSystemDialog();
      syncedFamily = nextFamily;
      syncedCustomFamily = nextCustomFamily;
      draft = nextFamily === "custom" ? nextCustomFamily : "";
      touched = false;
    });
  });

  onDestroy(() => {
    disposed = true;
    retireSystemDialog();
  });

  function retireSystemDialog(): void {
    systemDialogOwner = undefined;
    systemDialog = null;
  }

  function openSystemDialog(): void {
    if (disposed || family !== "custom" || !canUseSystemFonts) return;
    retireSystemDialog();
    const owner = {};
    const sourceFamily = family;
    const sourceName = customFamily;
    systemDialogOwner = owner;
    systemDialog = {
      initialValue: draft,
      onselect: (name) => {
        if (
          disposed ||
          systemDialogOwner !== owner ||
          family !== sourceFamily ||
          customFamily !== sourceName
        ) {
          return;
        }
        const value = normalizeLocalFontFamily(name);
        if (value === undefined || !isLocalFontFamilyName(value)) return;
        draft = value;
        touched = true;
        retireSystemDialog();
      },
      onclose: () => {
        if (disposed || systemDialogOwner !== owner) return;
        retireSystemDialog();
      },
    };
  }

  function chooseFamily(next: DataEditorFont["family"]): void {
    if (disposed) return;
    retireSystemDialog();
    draft = next === "custom" ? customFamily : "";
    touched = false;
    onchange(next, customFamily);
  }

  function inputFamily(
    event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement },
  ): void {
    if (disposed || family !== "custom") return;
    draft = event.currentTarget.value;
    touched = true;
  }

  function applyFamily(): void {
    if (disposed || family !== "custom") return;
    const name = normalizeLocalFontFamily(draft);
    if (name === undefined || !isLocalFontFamilyName(name)) {
      touched = true;
      return;
    }
    draft = name;
    touched = false;
    onchange("custom", name);
  }
</script>

<div class="setting-row font-field font-field--family">
  <span class="settings-label">{label}</span>
  <Select value={family} ariaLabel={ariaLabel ?? label} {options} onchange={chooseFamily} />
</div>
{#if family === "custom"}
  <div class="font-detail font-detail--custom">
    <label class="settings-label" for={inputId}>{t(lang, "settings.fontFamilyName")}</label>
    <TextField
      id={inputId}
      value={draft}
      size="control"
      maxlength={128}
      spellcheck={false}
      autocomplete="off"
      {invalid}
      ariaLabel={`${ariaLabel ?? label}: ${t(lang, "settings.fontFamilyName")}`}
      oninput={inputFamily}
    />
    <div class="setting-row font-actions">
      <Button variant="action" disabled={!valid} onclick={applyFamily}>
        {t(lang, "common.apply")}
      </Button>
      {#if canUseSystemFonts}
        <Button variant="action" onclick={openSystemDialog}>
          {t(lang, "settings.systemFontChoose")}
        </Button>
      {/if}
    </div>
    <p class="settings-note">{t(lang, "settings.fontFamilyLocalHint")}</p>
    {#if invalid}
      <p class="settings-note warn" role="status">{t(lang, "settings.fontFamilyInvalid")}</p>
    {/if}
    {#if systemDialog}
      {#key systemDialog?.onselect}
        <SystemFontFamilyDialog
          initialValue={systemDialog?.initialValue ?? ""}
          onselect={systemDialog?.onselect ?? retireSystemDialog}
          onclose={systemDialog?.onclose ?? retireSystemDialog}
        />
      {/key}
    {/if}
  </div>
{/if}

<style>
  .font-actions {
    flex-wrap: wrap;
  }
</style>
