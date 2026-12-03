<script lang="ts">
  import { untrack } from "svelte";
  import type { GroupInheritedTagSource } from "$lib/types/vault";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import Select from "$lib/components/Select.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  interface Props {
    sources: readonly GroupInheritedTagSource[];
    disabled?: boolean;
  }
  let { sources, disabled = false }: Props = $props();
  const original = untrack(() => sources);
  const fieldId = $props.id();
  const lang = $derived($appSettings.general.language);
  let sourceUuid = $state<string | null>(null);
  let tagIndex = $state(0);
  const activeSource = $derived(
    original.find((source) => source.uuid === sourceUuid) ?? original[0] ?? null,
  );
  const sourceOptions = $derived(
    original.map((source, index) => ({
      value: source.uuid,
      label: `${index + 1}. ${preview(source.name, t(lang, "groupmeta.inheritedUnnamed"))}`,
    })),
  );
  const tagOptions = $derived(
    activeSource?.tags.map((tag, index) => ({
      value: index,
      label: `${index + 1}. ${preview(tag, t(lang, "groupmeta.inheritedEmpty"))}`,
    })) ?? [],
  );

  function preview(value: string, empty: string): string {
    return value === "" ? empty : value.length > 96 ? `${value.slice(0, 96)}…` : value;
  }

  function selectSource(uuid: string): void {
    if (disabled || !original.some((source) => source.uuid === uuid)) return;
    sourceUuid = uuid;
    tagIndex = 0;
  }

  function selectTag(source: GroupInheritedTagSource, index: number): void {
    if (
      disabled ||
      source !== activeSource ||
      !Number.isSafeInteger(index) ||
      index < 0 ||
      index >= source.tags.length
    )
      return;
    tagIndex = index;
  }
</script>

{#if activeSource}
  {@const source = activeSource}
  <div class="inherited-tags">
    <p class="settings-note">{t(lang, "groupmeta.inheritedHint")}</p>
    <div class="inherited-field">
      <label class="settings-label" for={`${fieldId}-source`}
        >{t(lang, "groupmeta.inheritedSource")}</label
      >
      <Select
        id={`${fieldId}-source`}
        value={source.uuid}
        options={sourceOptions}
        {disabled}
        onchange={selectSource}
      />
      <TextField
        value={source.name}
        readonly
        {disabled}
        multiline
        rows={1}
        ariaLabel={t(lang, "groupmeta.inheritedSourceName")}
      />
      <TextField
        value={source.uuid}
        readonly
        {disabled}
        mono
        size="control"
        ariaLabel={t(lang, "groupmeta.inheritedSourceUuid")}
      />
    </div>
    <div class="inherited-field">
      <label class="settings-label" for={`${fieldId}-tag`}
        >{t(lang, "groupmeta.inheritedTag")}</label
      >
      <Select
        id={`${fieldId}-tag`}
        value={tagIndex}
        options={tagOptions}
        {disabled}
        onchange={(index) => selectTag(source, index)}
      />
      <TextField
        value={source.tags[tagIndex]}
        readonly
        {disabled}
        multiline
        rows={3}
        ariaLabel={t(lang, "groupmeta.inheritedTagValue")}
      />
      {#if source.tags[tagIndex] === ""}<p class="settings-note">
          {t(lang, "groupmeta.inheritedEmpty")}
        </p>{/if}
    </div>
    <div class="inherited-actions">
      <Button
        variant="action"
        disabled={disabled || tagIndex === 0}
        onclick={() => selectTag(source, tagIndex - 1)}
      >
        {t(lang, "groupmeta.dataPrevious")}
      </Button>
      <span class="settings-note" role="status"
        >{t(lang, "groupmeta.inheritedPosition", {
          index: tagIndex + 1,
          count: source.tags.length,
        })}</span
      >
      <Button
        variant="action"
        disabled={disabled || tagIndex === source.tags.length - 1}
        onclick={() => selectTag(source, tagIndex + 1)}>{t(lang, "groupmeta.dataNext")}</Button
      >
    </div>
  </div>
{/if}

<style>
  .inherited-tags {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    min-width: 0;
  }

  .inherited-field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    min-width: 0;
  }

  .inherited-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .settings-label,
  .settings-note {
    margin: 0;
  }
</style>
