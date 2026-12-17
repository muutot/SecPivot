<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import type { FontSizeUnit } from "$lib/types/settings";
  import { convertFontSizeUnit, isValidFontSize, parsePointFontSize } from "$lib/utils/font-size";
  import { t } from "$lib/i18n";
  import Select from "$lib/components/Select.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  interface Props {
    size: number;
    sizeUnit: FontSizeUnit;
    maxPixels: number;
    label: string;
    ariaLabel?: string;
    onchange: (size: number, unit: FontSizeUnit) => void;
  }

  let { size, sizeUnit, maxPixels, label, ariaLabel, onchange }: Props = $props();
  const lang = $derived($appSettings.general.language);
  const unitOptions = $derived<{ value: FontSizeUnit; label: string }[]>([
    { value: "px", label: t(lang, "settings.fontSizePixelUnit") },
    { value: "pt", label: t(lang, "settings.fontSizePointUnit") },
  ]);
  const pixelOptions = $derived([
    { value: 0, label: t(lang, "settings.previewFontDefault") },
    ...Array.from({ length: maxPixels - 7 }, (_, index) => ({
      value: index + 8,
      label: `${index + 8}px`,
    })),
  ]);
  const inputId = $props.id();
  let draft = $state(untrack(() => (sizeUnit === "pt" ? String(size) : "")));
  let touched = $state(false);
  const pointValue = $derived(parsePointFontSize(draft, maxPixels));
  const valid = $derived(pointValue !== undefined && isValidFontSize(pointValue, "pt", maxPixels));
  const invalid = $derived(touched && !valid);
  let disposed = false;
  let draftSource: { size: number; sizeUnit: FontSizeUnit; maxPixels: number } | undefined;

  $effect(() => {
    const current = { size, sizeUnit, maxPixels };
    if (
      draftSource &&
      Object.is(draftSource.size, current.size) &&
      draftSource.sizeUnit === current.sizeUnit &&
      Object.is(draftSource.maxPixels, current.maxPixels)
    ) {
      return;
    }
    draftSource = current;
    draft =
      current.sizeUnit === "pt" && isValidFontSize(current.size, "pt", current.maxPixels)
        ? String(current.size)
        : "";
    touched = false;
  });

  onDestroy(() => {
    disposed = true;
  });

  function chooseUnit(next: FontSizeUnit): void {
    if (disposed) return;
    const converted = convertFontSizeUnit(size, sizeUnit, next, maxPixels);
    if (!isValidFontSize(converted, next, maxPixels)) return;
    draft = next === "pt" ? String(converted) : "";
    touched = false;
    onchange(converted, next);
  }

  function choosePixels(next: number): void {
    if (disposed || sizeUnit !== "px" || !isValidFontSize(next, "px", maxPixels)) return;
    onchange(next, "px");
  }

  function inputPoints(
    event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement },
  ): void {
    if (disposed || sizeUnit !== "pt") return;
    draft = event.currentTarget.value;
    touched = true;
  }

  function applyPoints(): void {
    if (disposed || sizeUnit !== "pt") return;
    const value = parsePointFontSize(draft, maxPixels);
    if (value === undefined || !isValidFontSize(value, "pt", maxPixels)) {
      touched = true;
      return;
    }
    draft = String(value);
    touched = false;
    onchange(value, "pt");
  }
</script>

<div class="setting-row font-field font-field--unit">
  <span class="settings-label">{t(lang, "settings.fontSizeUnit")}</span>
  <Select
    value={sizeUnit}
    options={unitOptions}
    ariaLabel={`${ariaLabel ?? label}: ${t(lang, "settings.fontSizeUnit")}`}
    onchange={chooseUnit}
  />
</div>
{#if sizeUnit === "px"}
  <div class="setting-row font-field font-field--size">
    <span class="settings-label">{label}</span>
    <Select
      value={size}
      options={pixelOptions}
      ariaLabel={ariaLabel ?? label}
      onchange={choosePixels}
    />
  </div>
{:else}
  <div class="font-detail font-detail--point">
    <label class="settings-label" for={inputId}>{label}</label>
    <TextField
      id={inputId}
      value={draft}
      type="number"
      numeric
      size="control"
      min={0}
      max={maxPixels * 0.75}
      step={0.25}
      maxlength={32}
      autocomplete="off"
      {invalid}
      ariaLabel={ariaLabel ?? label}
      oninput={inputPoints}
    />
    <p class="settings-note">{t(lang, "settings.fontSizeFollowsUi")}</p>
    {#if invalid}
      <p class="settings-note warn" role="status">
        {t(lang, "settings.fontSizePointInvalid", { max: maxPixels * 0.75 })}
      </p>
    {/if}
    <div class="setting-row font-point-actions">
      <Button variant="action" disabled={!valid} onclick={applyPoints}>
        {t(lang, "common.apply")}
      </Button>
    </div>
  </div>
{/if}
