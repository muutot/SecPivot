<script lang="ts">
  import { untrack } from "svelte";
  import type { GroupPropertiesOffer, GroupPropertiesPatch } from "$lib/types/vault";
  import {
    buildGroupPropertiesPatch,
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

  interface Props {
    offer: GroupPropertiesOffer;
    busy?: boolean;
    error?: string;
    onconfirm: (patch: GroupPropertiesPatch) => Promise<void>;
    onclose: () => void;
  }
  let { offer, busy = false, error = "", onconfirm, onclose }: Props = $props();
  const original = untrack(() => offer.group);
  let input = $state<GroupPropertiesLocalDraft>(untrack(() => ({
    name: original.name,
    notes: original.notes ?? "",
    tags: original.tags.join(", "),
    searching: groupSearchingChoice(original.searchingSetting),
    expiryEnabled: original.expiryEnabled === true,
    expiryLocal: localGroupExpiry(original.expiry),
  })));
  const fieldId = $props.id();
  const lang = $derived($appSettings.general.language);
  const patch = $derived.by(() => {
    try { return buildGroupPropertiesPatch(original, input); }
    catch { return null; }
  });

  async function accept(): Promise<void> {
    if (busy || !patch) return;
    await onconfirm(buildGroupPropertiesPatch(original, input));
  }
</script>

<ModalShell
  title={t(lang, "groupmeta.title")}
  size="medium"
  scrollable
  closeOnEscape={!busy}
  onclose={() => { if (!busy) onclose(); }}
>
  {#snippet icon()}<AppIcon name="sliders" size={18} />{/snippet}
  <div class="settings-row">
    <label class="settings-label" for={`${fieldId}-name`}>{t(lang, "groupmeta.name")}</label>
    <TextField id={`${fieldId}-name`} bind:value={input.name} disabled={busy} maxlength={4096} size="control" autofocus />
  </div>
  <div class="settings-row">
    <label class="settings-label" for={`${fieldId}-notes`}>{t(lang, "groupmeta.notes")}</label>
    <TextField id={`${fieldId}-notes`} bind:value={input.notes} disabled={busy} multiline rows={3} maxlength={1_048_576} />
  </div>
  <div class="settings-row">
    <label class="settings-label" for={`${fieldId}-tags`}>{t(lang, "groupmeta.tags")}</label>
    <TextField id={`${fieldId}-tags`} bind:value={input.tags} disabled={busy} maxlength={1_048_576} size="control" />
  </div>
  <div class="settings-row">
    <span class="settings-label">{t(lang, "groupmeta.search")}</span>
    <RadioGroup
      bind:value={input.searching}
      disabled={busy}
      size="compact"
      ariaLabel={t(lang, "groupmeta.search")}
      options={[
        { value: "inherit", label: t(lang, "groupautotype.inherit") },
        { value: "enabled", label: t(lang, "groupautotype.enable") },
        { value: "disabled", label: t(lang, "groupautotype.disable") },
      ]}
    />
  </div>
  <p class="settings-note">{t(lang, "groupmeta.hint")}</p>
  <div class="settings-row">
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
  <div class="settings-row">
    <label class="settings-label" for={`${fieldId}-expiry`}>{t(lang, "groupmeta.expiryDate")}</label>
    <TextField id={`${fieldId}-expiry`} type="datetime-local" step={1}
      bind:value={input.expiryLocal} disabled={busy || !input.expiryEnabled} size="control" />
  </div>
  <p class="settings-note">{t(lang, "groupmeta.expiryHint")}</p>
  <div class="settings-row">
    <label class="settings-label" for={`${fieldId}-uuid`}>{t(lang, "groupmeta.uuid")}</label>
    <TextField id={`${fieldId}-uuid`} value={original.uuid} readonly mono size="control" />
  </div>
  {#if !patch}<p class="settings-note warn" role="alert">{t(lang, "groupmeta.invalid")}</p>{/if}
  {#if error}<p class="settings-note warn" role="alert">{error}</p>{/if}
  {#snippet actions()}
    <Button onclick={onclose} disabled={busy}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" busy={busy} disabled={busy || !patch} onclick={() => void accept()}>
      {busy ? t(lang, "groupautotype.saving") : t(lang, "common.save")}
    </Button>
  {/snippet}
</ModalShell>
