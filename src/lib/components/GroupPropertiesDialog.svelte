<script lang="ts">
  import { untrack } from "svelte";
  import type {
    EntryIconSelection,
    GroupPropertiesOffer,
    GroupPropertiesPatch,
  } from "$lib/types/vault";
  import {
    buildGroupPropertiesPatch,
    copyGroupPropertyIcon,
    groupPropertyIcon,
    groupPropertyUuidRepresentations,
    groupSearchingChoice,
    localGroupExpiry,
    type GroupPropertiesLocalDraft,
  } from "$lib/utils/group-properties";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import CustomIconPreview, { ownCustomIconUrl } from "$lib/components/CustomIconPreview.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import RadioGroup from "$lib/components/templates/form/RadioGroup.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import EntryIconDialog from "$lib/components/EntryIconDialog.svelte";
  import GroupInheritedTags from "$lib/components/GroupInheritedTags.svelte";
  import AutoTypeSequenceDialog from "$lib/components/AutoTypeSequenceDialog.svelte";
  import {
    isAutoTypeSequenceLiteral,
    type AutoTypeSequenceEdit,
  } from "$lib/utils/autotype-sequence";
  import { keepassGroupIconName } from "$lib/utils/keepass-icons";

  interface Props {
    offer: GroupPropertiesOffer;
    readOnly?: boolean;
    initialTab?: "general" | "autoType";
    customIcons?: Record<string, string> | null;
    iconsLoading?: boolean;
    iconsUnavailable?: number;
    iconsError?: string;
    onrequesticons?: () => void;
    sequences?: readonly string[];
    sequencesLoading?: boolean;
    sequencesError?: string;
    onrequestsequences?: () => void;
    busy?: boolean;
    error?: string;
    onconfirm: (patch: GroupPropertiesPatch) => Promise<void>;
    onclose: () => void;
  }
  let {
    offer,
    readOnly = false,
    initialTab = "general",
    customIcons = null,
    iconsLoading = false,
    iconsUnavailable = 0,
    iconsError = "",
    onrequesticons,
    sequences = [],
    sequencesLoading = false,
    sequencesError = "",
    onrequestsequences,
    busy = false,
    error = "",
    onconfirm,
    onclose,
  }: Props = $props();
  const original = untrack(() => offer.group);
  const uuidRepresentations = untrack(() => groupPropertyUuidRepresentations(offer.group.uuid));
  let tab = $state<"general" | "autoType" | "customData" | "inheritedTags">(
    untrack(() => initialTab),
  );
  let input = $state<GroupPropertiesLocalDraft>(
    untrack(() => ({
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
      customDataRemove: [],
    })),
  );
  type PropertyIconPicker = { selection: EntryIconSelection; useDefault: boolean };
  let iconPicker = $state.raw<PropertyIconPicker | null>(null);
  let sequenceEditor = $state.raw<AutoTypeSequenceEdit | null>(null);
  const fieldId = $props.id();
  const lang = $derived($appSettings.general.language);
  const iconUrl = $derived(
    input.icon.kind === "custom" ? ownCustomIconUrl(customIcons, input.icon.uuid) : undefined,
  );
  let dataSelection = $state.raw<string[]>([]);
  let dataFocus = $state<string | null>(null);
  let dataPage = $state(0);
  const removedDataKeys = $derived(new Set(input.customDataRemove));
  const selectedDataKeys = $derived(new Set(dataSelection));
  const dataAvailable = $derived(
    original.customData.filter((item) => !removedDataKeys.has(item.key)),
  );
  const dataPageCount = $derived(Math.max(1, Math.ceil(dataAvailable.length / 32)));
  const currentDataPage = $derived(Math.min(dataPage, dataPageCount - 1));
  const dataRows = $derived(dataAvailable.slice(currentDataPage * 32, (currentDataPage + 1) * 32));
  const chosenData = $derived(dataAvailable.filter((item) => selectedDataKeys.has(item.key)));
  const focusedData = $derived(
    dataRows.find((item) => item.key === dataFocus) ?? dataRows[0] ?? null,
  );
  const patch = $derived.by(() => {
    if (readOnly) return {};
    try {
      return buildGroupPropertiesPatch(original, input);
    } catch {
      return null;
    }
  });

  async function accept(): Promise<void> {
    if (readOnly || busy || iconsLoading || iconPicker || sequenceEditor || !patch) return;
    await onconfirm(buildGroupPropertiesPatch(original, input));
  }

  function openIconPicker(): void {
    if (readOnly || busy || iconPicker || sequenceEditor) return;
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
    if (readOnly || iconPicker !== picker || sequenceEditor || busy || iconsLoading) return;
    try {
      input.icon = copyGroupPropertyIcon(selection ?? { kind: "default" });
    } catch {
      return;
    }
    iconPicker = null;
  }

  function openSequenceEditor(): void {
    if (readOnly || busy || iconPicker || sequenceEditor) return;
    sequenceEditor = { mode: input.autoTypeSequenceMode, sequence: input.autoTypeSequence };
    onrequestsequences?.();
  }

  function closeSequenceEditor(editor: AutoTypeSequenceEdit): void {
    if (!busy && sequenceEditor === editor) sequenceEditor = null;
  }

  function applySequenceEditor(editor: AutoTypeSequenceEdit, edited: AutoTypeSequenceEdit): void {
    if (
      readOnly ||
      busy ||
      iconPicker ||
      sequenceEditor !== editor ||
      !["inherit", "override"].includes(edited.mode) ||
      (edited.mode === "override" && !isAutoTypeSequenceLiteral(edited.sequence))
    )
      return;
    input.autoTypeSequenceMode = edited.mode;
    if (isAutoTypeSequenceLiteral(edited.sequence)) input.autoTypeSequence = edited.sequence;
    sequenceEditor = null;
  }

  function toggleData(key: string): void {
    if (busy || iconPicker || sequenceEditor || !dataAvailable.some((item) => item.key === key))
      return;
    dataFocus = key;
    dataSelection = selectedDataKeys.has(key)
      ? dataSelection.filter((value) => value !== key)
      : [...dataSelection, key];
  }

  function selectDataPage(): void {
    if (busy || iconPicker || sequenceEditor) return;
    dataSelection = [...new Set([...dataSelection, ...dataRows.map((item) => item.key)])];
  }

  function removeData(): void {
    if (readOnly || busy || iconPicker || sequenceEditor || !chosenData.length) return;
    input.customDataRemove = [
      ...new Set([...input.customDataRemove, ...chosenData.map((item) => item.key)]),
    ];
    dataSelection = [];
  }

  function restoreData(): void {
    if (readOnly || busy || iconPicker || sequenceEditor) return;
    input.customDataRemove = [];
    dataSelection = [];
  }

  function moveDataFocus(event: KeyboardEvent): void {
    if (
      event.defaultPrevented ||
      event.isComposing ||
      busy ||
      iconPicker ||
      sequenceEditor ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey
    )
      return;
    const source = event.currentTarget as HTMLButtonElement;
    const rows = Array.from(
      source.parentElement?.querySelectorAll<HTMLButtonElement>(".custom-data-row") ?? [],
    );
    const index = rows.indexOf(source);
    if (index < 0) return;
    let next: number;
    switch (event.key) {
      case "ArrowDown":
        next = (index + 1) % rows.length;
        break;
      case "ArrowUp":
        next = (index + rows.length - 1) % rows.length;
        break;
      case "Home":
        next = 0;
        break;
      case "End":
        next = rows.length - 1;
        break;
      default:
        return;
    }
    event.preventDefault();
    event.stopPropagation();
    rows[next].focus();
  }

  function changeDataPage(change: number): void {
    if (busy || iconPicker || sequenceEditor) return;
    dataPage = Math.max(0, Math.min(dataPageCount - 1, currentDataPage + change));
    dataFocus = null;
  }

  $effect(() => {
    if (readOnly) {
      iconPicker = null;
      sequenceEditor = null;
    }
  });
</script>

<ModalShell
  title={t(lang, "groupmeta.title")}
  size="large"
  scrollable
  closeOnEscape={!busy && !iconPicker && !sequenceEditor}
  onclose={() => {
    if (!busy && !iconPicker && !sequenceEditor) onclose();
  }}
>
  {#snippet icon()}<AppIcon name="sliders" size={18} />{/snippet}
  <div class="properties-body" inert={!!iconPicker || !!sequenceEditor}>
    {#if readOnly}<p class="settings-note">{t(lang, "groupmeta.readOnly")}</p>{/if}
    <RadioGroup
      bind:value={tab}
      disabled={busy}
      size="compact"
      ariaLabel={t(lang, "groupmeta.section")}
      options={[
        { value: "general", label: t(lang, "groupmeta.general") },
        { value: "autoType", label: t(lang, "groupautotype.title") },
        { value: "customData", label: t(lang, "groupmeta.customData") },
        ...(original.inheritedTags.length
          ? [{ value: "inheritedTags" as const, label: t(lang, "groupmeta.inheritedTags") }]
          : []),
      ]}
    />
    {#if tab === "general"}
      <div class="property-field property-field--inline">
        <label class="settings-label" for={`${fieldId}-name`}>{t(lang, "groupmeta.name")}</label>
        <TextField
          id={`${fieldId}-name`}
          bind:value={input.name}
          readonly={readOnly}
          disabled={busy}
          maxlength={4096}
          size="control"
          autofocus
        />
      </div>
      <div class="property-field property-field--inline">
        <span class="settings-label">{t(lang, "groupmeta.icon")}</span>
        <div class="property-value">
          <Button
            variant="action"
            disabled={readOnly || busy || !!iconPicker}
            onclick={openIconPicker}
          >
            <CustomIconPreview
              imageUrl={iconUrl}
              fallback={keepassGroupIconName(input.icon.kind === "builtIn" ? input.icon.index : 48)}
              size={16}
            />
            {t(lang, readOnly ? "groupmeta.icon" : "groupnode.changeIcon")}
          </Button>
          <p class="settings-note">
            {input.icon.kind === "default"
              ? t(lang, "page.resetGroupIcon")
              : input.icon.kind === "builtIn"
                ? t(lang, "page.builtinIcon", { i: input.icon.index })
                : t(lang, "entryQuickEdit.iconCustomValue", { uuid: input.icon.uuid })}
          </p>
          {#if !readOnly}<p class="settings-note">{t(lang, "groupmeta.iconHint")}</p>{/if}
          {#if iconsLoading && !iconPicker}<p class="settings-note" role="status">
              {t(lang, "customIcons.loading")}
            </p>{/if}
          {#if readOnly && iconsError}<p class="settings-note warn" role="status">
              {iconsError}
            </p>{/if}
        </div>
      </div>
      <div class="property-field">
        <label class="settings-label" for={`${fieldId}-notes`}>{t(lang, "groupmeta.notes")}</label>
        <TextField
          id={`${fieldId}-notes`}
          bind:value={input.notes}
          readonly={readOnly}
          disabled={busy}
          multiline
          rows={3}
          maxlength={1_048_576}
        />
      </div>
      <div class="property-field">
        <label class="settings-label" for={`${fieldId}-tags`}>{t(lang, "groupmeta.tags")}</label>
        <TextField
          id={`${fieldId}-tags`}
          bind:value={input.tags}
          readonly={readOnly}
          disabled={busy}
          maxlength={1_048_576}
          size="control"
        />
        {#if original.inheritedTags.length}
          <div class="property-actions">
            <Button
              variant="action"
              disabled={busy || !!iconPicker}
              onclick={() => {
                if (!busy && !iconPicker) tab = "inheritedTags";
              }}
            >
              {t(lang, "groupmeta.inheritedLink", { count: original.inheritedTags.length })}
            </Button>
          </div>
        {/if}
      </div>
      <div class="property-field">
        <span class="settings-label">{t(lang, "groupmeta.search")}</span>
        <RadioGroup
          bind:value={input.searching}
          disabled={readOnly || busy}
          size="compact"
          ariaLabel={t(lang, "groupmeta.search")}
          options={[
            {
              value: "inherit",
              label: t(lang, "groupmeta.inheritState", {
                state: t(
                  lang,
                  original.searchingInherited ? "groupautotype.enable" : "groupautotype.disable",
                ),
              }),
            },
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
          onchange={(choice) => {
            if (!readOnly && !busy) input.expiryEnabled = choice === "at";
          }}
          disabled={readOnly || busy}
          size="compact"
          ariaLabel={t(lang, "groupmeta.expiry")}
          options={[
            { value: "never", label: t(lang, "groupmeta.never") },
            { value: "at", label: t(lang, "groupmeta.expiresOn") },
          ]}
        />
      </div>
      <div class="property-field">
        <label class="settings-label" for={`${fieldId}-expiry`}
          >{t(lang, "groupmeta.expiryDate")}</label
        >
        <TextField
          id={`${fieldId}-expiry`}
          type="datetime-local"
          step={1}
          bind:value={input.expiryLocal}
          readonly={readOnly}
          disabled={busy || !input.expiryEnabled}
          size="control"
        />
        <p class="settings-note">{t(lang, "groupmeta.expiryHint")}</p>
      </div>
    {:else if tab === "autoType"}
      <div class="property-field">
        <span class="settings-label">{t(lang, "groupautotype.status")}</span>
        <RadioGroup
          bind:value={input.autoType}
          disabled={readOnly || busy}
          size="compact"
          ariaLabel={t(lang, "groupautotype.status")}
          options={[
            {
              value: "inherit",
              label: t(lang, "groupmeta.inheritState", {
                state: t(
                  lang,
                  original.autoTypeInherited ? "groupautotype.enable" : "groupautotype.disable",
                ),
              }),
            },
            { value: "enabled", label: t(lang, "groupautotype.enable") },
            { value: "disabled", label: t(lang, "groupautotype.disable") },
          ]}
        />
      </div>
      <div class="property-field">
        <span class="settings-label">{t(lang, "groupmeta.sequenceMode")}</span>
        <RadioGroup
          bind:value={input.autoTypeSequenceMode}
          disabled={readOnly || busy}
          size="compact"
          ariaLabel={t(lang, "groupmeta.sequenceMode")}
          options={[
            { value: "inherit", label: t(lang, "groupautotype.inherit") },
            { value: "override", label: t(lang, "groupmeta.sequenceOverride") },
          ]}
        />
      </div>
      <div class="property-field">
        <label class="settings-label" for={`${fieldId}-sequence`}
          >{t(lang, "editor.defaultSequence")}</label
        >
        {#if input.autoTypeSequenceMode === "inherit"}
          <TextField
            id={`${fieldId}-sequence`}
            value={original.autoTypeInheritedSequence}
            readonly
            disabled={busy}
            multiline
            rows={2}
            mono
            placeholder={"{USERNAME}{TAB}{PASSWORD}{ENTER}"}
          />
        {:else}
          <TextField
            id={`${fieldId}-sequence`}
            bind:value={input.autoTypeSequence}
            readonly={readOnly}
            disabled={busy}
            multiline
            rows={2}
            mono
            maxlength={65_536}
            placeholder={"{USERNAME}{TAB}{PASSWORD}{ENTER}"}
          />
        {/if}
        <p class="settings-note">{t(lang, "groupmeta.sequenceHint")}</p>
        {#if !readOnly}
          <div class="property-actions">
            <Button
              variant="action"
              disabled={busy || !!iconPicker || !!sequenceEditor}
              onclick={openSequenceEditor}
            >
              <AppIcon name="edit" size={14} />{t(lang, "sequenceEditor.title")}
            </Button>
          </div>
        {/if}
      </div>
    {:else if tab === "customData"}
      {#if !readOnly}<p class="settings-note">{t(lang, "groupmeta.dataHint")}</p>{/if}
      <div class="property-actions">
        <Button
          variant="action"
          disabled={busy || !!iconPicker || !dataRows.length}
          onclick={selectDataPage}
        >
          {t(lang, "groupmeta.dataSelectPage")}
        </Button>
        <Button
          variant="action"
          disabled={busy || !!iconPicker || !dataSelection.length}
          onclick={() => {
            if (!busy && !iconPicker) dataSelection = [];
          }}>{t(lang, "groupmeta.dataDeselect")}</Button
        >
        <Button
          variant="action"
          disabled={readOnly || busy || !!iconPicker || !chosenData.length}
          onclick={removeData}
        >
          {t(lang, "groupmeta.dataRemove")}
        </Button>
        <Button
          variant="action"
          disabled={readOnly || busy || !!iconPicker || !input.customDataRemove.length}
          onclick={restoreData}
        >
          {t(lang, "groupmeta.dataRestore")}
        </Button>
      </div>
      <p class="settings-note" role="status">
        {t(lang, "groupmeta.dataStatus", {
          selected: chosenData.length,
          removed: input.customDataRemove.length,
        })}
      </p>
      <div class="custom-data-list" role="group" aria-label={t(lang, "groupmeta.customData")}>
        {#each dataRows as item (item.key)}
          <button
            class="custom-data-row"
            class:selected={selectedDataKeys.has(item.key)}
            type="button"
            role="checkbox"
            aria-checked={selectedDataKeys.has(item.key)}
            disabled={busy || !!iconPicker}
            tabindex={item === focusedData ? 0 : -1}
            aria-label={item.key || t(lang, "groupmeta.dataEmptyKey")}
            onclick={() => toggleData(item.key)}
            onfocus={() => {
              if (!busy && !iconPicker) dataFocus = item.key;
            }}
            onkeydown={moveDataFocus}
          >
            <AppIcon name={selectedDataKeys.has(item.key) ? "check" : "plus"} size={14} />
            <span class="custom-data-info">
              <strong>{item.key || t(lang, "groupmeta.dataEmptyKey")}</strong>
              <span
                >{item.binary !== undefined
                  ? t(lang, "groupmeta.dataBinary", {
                      bytes:
                        (item.binary.length / 4) * 3 -
                        (item.binary.endsWith("==") ? 2 : item.binary.endsWith("=") ? 1 : 0),
                    })
                  : item.value === undefined
                    ? t(lang, "groupmeta.dataAbsent")
                    : item.value === ""
                      ? t(lang, "groupmeta.dataEmptyValue")
                      : item.value.length > 96
                        ? `${item.value.slice(0, 96)}…`
                        : item.value}</span
              >
            </span>
          </button>
        {/each}
      </div>
      {#if !dataRows.length}<p class="settings-note">{t(lang, "groupmeta.dataEmpty")}</p>{/if}
      {#if dataPageCount > 1}
        <div class="property-actions">
          <Button
            variant="action"
            disabled={busy || !!iconPicker || currentDataPage === 0}
            onclick={() => changeDataPage(-1)}
          >
            {t(lang, "groupmeta.dataPrevious")}
          </Button>
          <span class="settings-note"
            >{t(lang, "groupmeta.dataPage", {
              page: currentDataPage + 1,
              total: dataPageCount,
            })}</span
          >
          <Button
            variant="action"
            disabled={busy || !!iconPicker || currentDataPage === dataPageCount - 1}
            onclick={() => changeDataPage(1)}
          >
            {t(lang, "groupmeta.dataNext")}
          </Button>
        </div>
      {/if}
      {#if focusedData}
        <div class="property-field">
          <label class="settings-label" for={`${fieldId}-data-key`}
            >{t(lang, "groupmeta.dataKey")}</label
          >
          <TextField
            id={`${fieldId}-data-key`}
            value={focusedData.key}
            readonly
            disabled={busy}
            multiline
            rows={1}
            mono
          />
        </div>
        <div class="property-field">
          <label class="settings-label" for={`${fieldId}-data-value`}
            >{t(lang, "groupmeta.dataValue")}</label
          >
          <TextField
            id={`${fieldId}-data-value`}
            value={focusedData.binary ?? focusedData.value ?? ""}
            readonly
            disabled={busy}
            multiline
            rows={3}
            mono
          />
          {#if focusedData.binary !== undefined}<p class="settings-note">
              {t(lang, "groupmeta.dataBase64")}
            </p>
          {:else if focusedData.value === undefined}<p class="settings-note">
              {t(lang, "groupmeta.dataAbsent")}
            </p>
          {:else if focusedData.value === ""}<p class="settings-note">
              {t(lang, "groupmeta.dataEmptyValue")}
            </p>{/if}
        </div>
        <div class="property-field property-field--inline">
          <label class="settings-label" for={`${fieldId}-data-modified`}
            >{t(lang, "groupmeta.dataModified")}</label
          >
          <TextField
            id={`${fieldId}-data-modified`}
            value={focusedData.modified ?? "—"}
            readonly
            disabled={busy}
            mono
            size="control"
          />
        </div>
      {/if}
    {:else}
      <GroupInheritedTags sources={original.inheritedTags} disabled={busy || !!iconPicker} />
    {/if}
    <div class="property-field property-field--inline">
      <label class="settings-label" for={`${fieldId}-uuid`}>{t(lang, "groupmeta.uuid")}</label>
      <TextField id={`${fieldId}-uuid`} value={original.uuid} readonly mono size="control" />
    </div>
    <div class="property-field">
      <label class="settings-label" for={`${fieldId}-uuid-encoded`}
        >{t(lang, "groupmeta.uuidEncoded")}</label
      >
      <TextField
        id={`${fieldId}-uuid-encoded`}
        value={`${uuidRepresentations.hex}\n${uuidRepresentations.base64}`}
        readonly
        mono
        multiline
        rows={2}
      />
    </div>
    {#if !patch}<p class="settings-note warn" role="alert">{t(lang, "groupmeta.invalid")}</p>{/if}
    {#if error}<p class="settings-note warn" role="alert">{error}</p>{/if}
  </div>
  {#snippet actions()}
    <Button onclick={onclose} disabled={busy || !!iconPicker || !!sequenceEditor}
      >{t(lang, readOnly ? "common.close" : "common.cancel")}</Button
    >
    {#if !readOnly}
      <Button
        variant="primary"
        {busy}
        disabled={busy || iconsLoading || !!iconPicker || !!sequenceEditor || !patch}
        onclick={() => void accept()}
      >
        {busy ? t(lang, "groupautotype.saving") : t(lang, "common.save")}
      </Button>
    {/if}
  {/snippet}
</ModalShell>

{#if iconPicker}
  {@const picker = iconPicker}
  {#key picker}
    <EntryIconDialog
      count={1}
      initialSelection={picker.selection}
      initialDefault={picker.useDefault}
      {customIcons}
      {busy}
      loading={iconsLoading}
      unavailable={iconsUnavailable}
      error={iconsError}
      title={t(lang, "page.setGroupIcon")}
      description={t(lang, "groupmeta.iconHint")}
      onclose={() => closeIconPicker(picker)}
      onreset={() => applyIconPicker(picker, null)}
      onconfirm={(selection) => applyIconPicker(picker, selection)}
    />
  {/key}
{/if}

{#if sequenceEditor}
  {@const editor = sequenceEditor}
  {#key editor}
    <AutoTypeSequenceDialog
      initialMode={editor.mode}
      initialSequence={editor.sequence}
      inheritedSequence={original.autoTypeInheritedSequence || "{USERNAME}{TAB}{PASSWORD}{ENTER}"}
      suggestions={sequences}
      loading={sequencesLoading}
      error={sequencesError}
      {busy}
      onclose={() => closeSequenceEditor(editor)}
      onapply={(edited) => applySequenceEditor(editor, edited)}
    />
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

  .property-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .custom-data-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .custom-data-row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding: 6px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    text-align: left;
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }
  .custom-data-row:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--hover-bg);
  }
  .custom-data-row.selected {
    border-color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 12%, var(--input-bg));
  }
  .custom-data-row:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .custom-data-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .custom-data-info strong {
    color: var(--text-primary);
    font-weight: 500;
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
