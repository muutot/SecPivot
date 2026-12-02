<script lang="ts">
  import { untrack } from "svelte";
  import type { EntryIconSelection, GroupPropertiesOffer, GroupPropertiesPatch } from "$lib/types/vault";
  import {
    buildGroupPropertiesPatch,
    copyGroupPropertyIcon,
    groupPropertyIcon,
    groupSearchingChoice,
    localGroupExpiry,
    type GroupPropertiesLocalDraft,
  } from "$lib/utils/group-properties";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import RadioGroup from "$lib/components/templates/form/RadioGroup.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import EntryIconDialog from "$lib/components/EntryIconDialog.svelte";
  import { keepassGroupIconName } from "$lib/utils/keepass-icons";

  interface Props {
    offer: GroupPropertiesOffer;
    initialTab?: "general" | "autoType";
    customIcons?: Record<string, string> | null;
    iconsLoading?: boolean;
    iconsUnavailable?: number;
    iconsError?: string;
    onrequesticons?: () => void;
    busy?: boolean;
    error?: string;
    onconfirm: (patch: GroupPropertiesPatch) => Promise<void>;
    onclose: () => void;
  }
  let { offer, initialTab = "general", customIcons = null, iconsLoading = false,
    iconsUnavailable = 0, iconsError = "", onrequesticons, busy = false, error = "", onconfirm, onclose }: Props = $props();
  const original = untrack(() => offer.group);
  let tab = $state<"general" | "autoType">(untrack(() => initialTab));
  let input = $state<GroupPropertiesLocalDraft>(untrack(() => ({
    name: original.name,
    notes: original.notes ?? "",
    tags: original.tags.join(", "),
    searching: groupSearchingChoice(original.searchingSetting),
    expiryEnabled: original.expiryEnabled === true,
    expiryLocal: localGroupExpiry(original.expiry),
    autoType: groupSearchingChoice(original.autoTypeSetting),
    autoTypeSequenceMode: original.autoTypeSequence ? "override" : "inherit",
    autoTypeSequence: original.autoTypeSequence || original.autoTypeInheritedSequence,
    icon: groupPropertyIcon(original),
  })));
  type PropertyIconPicker = { selection: EntryIconSelection; useDefault: boolean };
  let iconPicker = $state.raw<PropertyIconPicker | null>(null);
  const fieldId = $props.id();
  const lang = $derived($appSettings.general.language);
  const iconUrl = $derived(input.icon.kind === "custom" ? customIcons?.[input.icon.uuid] : undefined);
  const patch = $derived.by(() => {
    try { return buildGroupPropertiesPatch(original, input); }
    catch { return null; }
  });

  async function accept(): Promise<void> {
    if (busy || iconsLoading || iconPicker || !patch) return;
    await onconfirm(buildGroupPropertiesPatch(original, input));
  }

  function openIconPicker(): void {
    if (busy || iconPicker) return;
    iconPicker = {
      selection: input.icon.kind === "default" ? { kind: "builtIn", index: 48 } : { ...input.icon },
      useDefault: input.icon.kind === "default",
    };
    onrequesticons?.();
  }

  function closeIconPicker(picker: PropertyIconPicker): void {
    if (iconPicker === picker && !busy) iconPicker = null;
  }

  function applyIconPicker(picker: PropertyIconPicker, selection: EntryIconSelection | null): void {
    if (iconPicker !== picker || busy || iconsLoading) return;
    try { input.icon = copyGroupPropertyIcon(selection ?? { kind: "default" }); }
    catch { return; }
    iconPicker = null;
  }
</script>

<ModalShell
  title={t(lang, "groupmeta.title")}
  size="large"
  scrollable
  closeOnEscape={!busy && !iconPicker}
  onclose={() => { if (!busy && !iconPicker) onclose(); }}
>
  {#snippet icon()}<AppIcon name="sliders" size={18} />{/snippet}
  <div class="properties-body">
  <RadioGroup bind:value={tab} disabled={busy} size="compact"
    ariaLabel={t(lang, "groupmeta.section")}
    options={[
      { value: "general", label: t(lang, "groupmeta.general") },
      { value: "autoType", label: t(lang, "groupautotype.title") },
    ]} />
  {#if tab === "general"}
  <div class="property-field property-field--inline">
    <label class="settings-label" for={`${fieldId}-name`}>{t(lang, "groupmeta.name")}</label>
    <TextField id={`${fieldId}-name`} bind:value={input.name} disabled={busy} maxlength={4096} size="control" autofocus />
  </div>
  <div class="property-field property-field--inline">
    <span class="settings-label">{t(lang, "groupmeta.icon")}</span>
    <div class="property-value">
    <Button variant="action" disabled={busy || !!iconPicker} onclick={openIconPicker}>
      {#if iconUrl}
        <img src={iconUrl} alt="" width="16" height="16" draggable="false" />
      {:else}
        <AppIcon name={keepassGroupIconName(input.icon.kind === "builtIn" ? input.icon.index : 48)} size={16} />
      {/if}
      {t(lang, "groupnode.changeIcon")}
    </Button>
  <p class="settings-note">{input.icon.kind === "default" ? t(lang, "page.resetGroupIcon")
    : input.icon.kind === "builtIn" ? t(lang, "page.builtinIcon", { i: input.icon.index })
    : t(lang, "entryQuickEdit.iconCustomValue", { uuid: input.icon.uuid })}</p>
  <p class="settings-note">{t(lang, "groupmeta.iconHint")}</p>
  {#if iconsLoading && !iconPicker}<p class="settings-note" role="status">{t(lang, "customIcons.loading")}</p>{/if}
    </div>
  </div>
  <div class="property-field">
    <label class="settings-label" for={`${fieldId}-notes`}>{t(lang, "groupmeta.notes")}</label>
    <TextField id={`${fieldId}-notes`} bind:value={input.notes} disabled={busy} multiline rows={3} maxlength={1_048_576} />
  </div>
  <div class="property-field">
    <label class="settings-label" for={`${fieldId}-tags`}>{t(lang, "groupmeta.tags")}</label>
    <TextField id={`${fieldId}-tags`} bind:value={input.tags} disabled={busy} maxlength={1_048_576} size="control" />
  </div>
  <div class="property-field">
    <span class="settings-label">{t(lang, "groupmeta.search")}</span>
    <RadioGroup
      bind:value={input.searching}
      disabled={busy}
      size="compact"
      ariaLabel={t(lang, "groupmeta.search")}
      options={[
        { value: "inherit", label: t(lang, "groupmeta.inheritState", {
          state: t(lang, original.searchingInherited ? "groupautotype.enable" : "groupautotype.disable"),
        }) },
        { value: "enabled", label: t(lang, "groupautotype.enable") },
        { value: "disabled", label: t(lang, "groupautotype.disable") },
      ]}
    />
  <p class="settings-note">{t(lang, "groupmeta.hint")}</p>
  </div>
  <div class="property-field property-field--inline">
    <span class="settings-label">{t(lang, "groupmeta.expiry")}</span>
    <RadioGroup
      value={input.expiryEnabled ? "at" : "never"}
      onchange={(choice) => (input.expiryEnabled = choice === "at")}
      disabled={busy}
      size="compact"
      ariaLabel={t(lang, "groupmeta.expiry")}
      options={[
        { value: "never", label: t(lang, "groupmeta.never") },
        { value: "at", label: t(lang, "groupmeta.expiresOn") },
      ]}
    />
  </div>
  <div class="property-field">
    <label class="settings-label" for={`${fieldId}-expiry`}>{t(lang, "groupmeta.expiryDate")}</label>
    <TextField id={`${fieldId}-expiry`} type="datetime-local" step={1}
      bind:value={input.expiryLocal} disabled={busy || !input.expiryEnabled} size="control" />
  <p class="settings-note">{t(lang, "groupmeta.expiryHint")}</p>
  </div>
  {:else}
    <div class="property-field">
      <span class="settings-label">{t(lang, "groupautotype.status")}</span>
      <RadioGroup bind:value={input.autoType} disabled={busy} size="compact"
        ariaLabel={t(lang, "groupautotype.status")}
        options={[
          { value: "inherit", label: t(lang, "groupmeta.inheritState", {
            state: t(lang, original.autoTypeInherited ? "groupautotype.enable" : "groupautotype.disable"),
          }) },
          { value: "enabled", label: t(lang, "groupautotype.enable") },
          { value: "disabled", label: t(lang, "groupautotype.disable") },
        ]} />
    </div>
    <div class="property-field">
      <span class="settings-label">{t(lang, "groupmeta.sequenceMode")}</span>
      <RadioGroup bind:value={input.autoTypeSequenceMode} disabled={busy} size="compact"
        ariaLabel={t(lang, "groupmeta.sequenceMode")}
        options={[
          { value: "inherit", label: t(lang, "groupautotype.inherit") },
          { value: "override", label: t(lang, "groupmeta.sequenceOverride") },
        ]} />
    </div>
    <div class="property-field">
      <label class="settings-label" for={`${fieldId}-sequence`}>{t(lang, "editor.defaultSequence")}</label>
      {#if input.autoTypeSequenceMode === "inherit"}
        <TextField id={`${fieldId}-sequence`} value={original.autoTypeInheritedSequence} readonly
          disabled={busy} multiline rows={2} mono placeholder={"{USERNAME}{TAB}{PASSWORD}{ENTER}"} />
      {:else}
        <TextField id={`${fieldId}-sequence`} bind:value={input.autoTypeSequence} disabled={busy}
          multiline rows={2} mono maxlength={65_536} placeholder={"{USERNAME}{TAB}{PASSWORD}{ENTER}"} />
      {/if}
    <p class="settings-note">{t(lang, "groupmeta.sequenceHint")}</p>
    </div>
  {/if}
  <div class="property-field property-field--inline">
    <label class="settings-label" for={`${fieldId}-uuid`}>{t(lang, "groupmeta.uuid")}</label>
    <TextField id={`${fieldId}-uuid`} value={original.uuid} readonly mono size="control" />
  </div>
  {#if !patch}<p class="settings-note warn" role="alert">{t(lang, "groupmeta.invalid")}</p>{/if}
  {#if error}<p class="settings-note warn" role="alert">{error}</p>{/if}
  </div>
  {#snippet actions()}
    <Button onclick={onclose} disabled={busy || !!iconPicker}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" busy={busy} disabled={busy || iconsLoading || !!iconPicker || !patch} onclick={() => void accept()}>
      {busy ? t(lang, "groupautotype.saving") : t(lang, "common.save")}
    </Button>
  {/snippet}
</ModalShell>

{#if iconPicker}
  {@const picker = iconPicker}
  {#key picker}
    <EntryIconDialog count={1} initialSelection={picker.selection} initialDefault={picker.useDefault}
      {customIcons} busy={busy} loading={iconsLoading} unavailable={iconsUnavailable} error={iconsError}
      title={t(lang, "page.setGroupIcon")} description={t(lang, "groupmeta.iconHint")}
      onclose={() => closeIconPicker(picker)}
      onreset={() => applyIconPicker(picker, null)}
      onconfirm={(selection) => applyIconPicker(picker, selection)} />
  {/key}
{/if}

<style>
  .properties-body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .property-field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    min-width: 0;
  }

  .property-field--inline {
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    align-items: start;
  }

  .property-field--inline > .settings-label {
    padding-top: 6px;
  }

  .property-value {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    min-width: 0;
    justify-items: start;
  }

  .property-field > .settings-label,
  .property-field > .settings-note,
  .property-value > .settings-note,
  .properties-body > .settings-note {
    margin: 0;
  }

  @media (max-width: 480px) {
    .property-field--inline {
      grid-template-columns: minmax(0, 1fr);
    }

    .property-field--inline > .settings-label {
      padding-top: 0;
    }
  }
</style>
