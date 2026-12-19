<script lang="ts">
  import { tick, untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import type { EntryIconSelection } from "$lib/types/vault";
  import { buildEntryCustomIconChoices, sameEntryIcon } from "$lib/utils/entry-quick-edit";
  import { KEEPASS_ICON_CHOICES, keepassIconName } from "$lib/utils/keepass-icons";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  interface Props {
    count: number;
    initialSelection: EntryIconSelection;
    customIcons: Record<string, string> | null;
    onconfirm: (selection: EntryIconSelection) => void;
    onclose: () => void;
    onmanage?: (selection: EntryIconSelection | null) => void;
    onreset?: () => void;
    initialDefault?: boolean;
    title?: string;
    description?: string;
    busy?: boolean;
    loading?: boolean;
    unavailable?: number;
    error?: string;
  }
  let {
    count,
    initialSelection,
    customIcons,
    onconfirm,
    onclose,
    onmanage,
    onreset,
    initialDefault = false,
    title,
    description,
    busy = false,
    loading = false,
    unavailable = 0,
    error = "",
  }: Props = $props();
  let selection = $state.raw<EntryIconSelection | null>(untrack(() => ({ ...initialSelection })));
  let useDefault = $state(untrack(() => initialDefault));
  const lang = $derived($appSettings.general.language);
  const custom = $derived(buildEntryCustomIconChoices(customIcons));
  const builtinOptions = KEEPASS_ICON_CHOICES.map((index) => ({
    kind: "builtIn" as const,
    index,
  }));
  const customOptions = $derived(
    (custom ?? []).map((icon) => ({ kind: "custom" as const, uuid: icon.uuid })),
  );
  const valid = $derived.by(() => {
    const chosen = selection;
    if (!chosen) return false;
    return chosen.kind === "builtIn"
      ? Number.isInteger(chosen.index) && chosen.index >= 0 && chosen.index <= 68
      : !loading && !!custom?.some((icon) => icon.uuid.toLowerCase() === chosen.uuid.toLowerCase());
  });
  const builtinTabStop = $derived(
    Math.max(
      0,
      builtinOptions.findIndex((choice) => sameEntryIcon(selection, choice)),
    ),
  );
  const customTabStop = $derived(
    Math.max(
      0,
      customOptions.findIndex((choice) => sameEntryIcon(selection, choice)),
    ),
  );
  let focusRequest = 0;
  function pick(next: EntryIconSelection): void {
    if (busy) return;
    focusRequest++;
    useDefault = false;
    selection = { ...next };
  }
  function chooseDefault(): void {
    if (busy || !onreset) return;
    pick({ kind: "builtIn", index: 48 });
    useDefault = true;
  }
  function accept(): void {
    if (loading) return;
    if (!busy && useDefault && onreset) {
      onreset();
      return;
    }
    if (!busy && selection && valid) onconfirm({ ...selection });
  }
  function handleGridKeydown(
    event: KeyboardEvent,
    index: number,
    choices: readonly EntryIconSelection[],
  ): void {
    if (
      busy ||
      event.defaultPrevented ||
      event.isComposing ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      !choices.length
    )
      return;
    const source = event.currentTarget as HTMLElement;
    const group = source.closest<HTMLElement>("[role=radiogroup]");
    if (!group) return;
    const columns = Math.max(1, getComputedStyle(group).gridTemplateColumns.split(/\s+/).length);
    let next: number;
    switch (event.key) {
      case "ArrowRight":
        next = (index + 1) % choices.length;
        break;
      case "ArrowLeft":
        next = (index + choices.length - 1) % choices.length;
        break;
      case "ArrowDown":
        next = (index + columns) % choices.length;
        break;
      case "ArrowUp":
        next = (index + choices.length - (columns % choices.length)) % choices.length;
        break;
      case "Home":
        next = 0;
        break;
      case "End":
        next = choices.length - 1;
        break;
      default:
        return;
    }
    const choice = choices[next];
    event.preventDefault();
    pick(choice);
    const request = focusRequest;
    const targetKey = choice.kind === "builtIn" ? choice.index : next;
    void tick().then(() => {
      if (
        busy ||
        request !== focusRequest ||
        !group.isConnected ||
        document.activeElement !== source
      )
        return;
      const target = group.querySelector<HTMLElement>(`[data-icon-index="${targetKey}"]`);
      if (!target || target.matches(":disabled")) return;
      target.focus({ preventScroll: true });
      if (document.activeElement !== target) return;
      // Reveal only within this modal, preserving the underlying editor/viewport scroll.
      const scroller = target.closest<HTMLElement>("[data-modal-scroll-region]");
      if (!scroller) return;
      const targetRect = target.getBoundingClientRect();
      const scrollerRect = scroller.getBoundingClientRect();
      const padding = 8;
      const top = scrollerRect.top + scroller.clientTop + padding;
      const bottom = scrollerRect.top + scroller.clientTop + scroller.clientHeight - padding;
      if (targetRect.top < top) scroller.scrollTop -= top - targetRect.top;
      else if (targetRect.bottom > bottom) scroller.scrollTop += targetRect.bottom - bottom;
    });
  }
</script>

<ModalShell
  title={title ?? t(lang, "entryQuickEdit.iconTitle")}
  description={description ?? t(lang, "entryQuickEdit.iconDesc", { count })}
  size="medium"
  scrollable
  closeOnEscape={!busy}
  onclose={() => {
    if (!busy) onclose();
  }}
>
  {#snippet icon()}<AppIcon name="grid" size={18} />{/snippet}
  <p class="settings-label">{t(lang, "entryQuickEdit.iconBuiltin")}</p>
  <div class="icon-grid" role="radiogroup" aria-label={t(lang, "entryQuickEdit.iconBuiltin")}>
    {#each builtinOptions as choice, index (choice.index)}
      <button
        class="icon-option"
        class:selected={sameEntryIcon(selection, choice)}
        type="button"
        role="radio"
        disabled={busy}
        aria-checked={sameEntryIcon(selection, choice)}
        aria-label={t(lang, "editor.builtinIcon", { index: choice.index })}
        title={t(lang, "editor.builtinIcon", { index: choice.index })}
        tabindex={builtinTabStop === index ? 0 : -1}
        data-icon-index={choice.index}
        onclick={() => pick(choice)}
        onkeydown={(event) => handleGridKeydown(event, index, builtinOptions)}
      >
        <span class="icon-symbol"><AppIcon name={keepassIconName(choice.index)} size={16} /></span
        ><span class="icon-number">{choice.index}</span>
      </button>
    {/each}
  </div>
  <p class="settings-label">{t(lang, "entryQuickEdit.iconCustom")}</p>
  {#if loading}
    <p class="settings-note" role="status">{t(lang, "customIcons.loading")}</p>
  {:else if custom?.length}
    <div
      class="icon-grid icon-grid--custom"
      role="radiogroup"
      aria-label={t(lang, "entryQuickEdit.iconCustom")}
    >
      {#each custom as icon, index (icon.uuid)}
        {@const choice = customOptions[index]}
        <button
          class="icon-option"
          class:selected={sameEntryIcon(selection, choice)}
          type="button"
          role="radio"
          disabled={busy}
          aria-checked={sameEntryIcon(selection, choice)}
          title={icon.uuid}
          aria-label={t(lang, "entryQuickEdit.iconCustomValue", { uuid: icon.uuid })}
          tabindex={customTabStop === index ? 0 : -1}
          data-icon-index={index}
          onclick={() => pick(choice)}
          onkeydown={(event) => handleGridKeydown(event, index, customOptions)}
        >
          <img class="icon-image" src={icon.url} alt="" draggable="false" /><span
            class="icon-number">{index + 1}</span
          >
        </button>
      {/each}
    </div>
  {:else}
    <p class="settings-note" class:warn={custom === null || unavailable > 0}>
      {t(
        lang,
        custom === null || unavailable > 0
          ? "entryQuickEdit.iconsUnavailable"
          : "entryQuickEdit.iconsEmpty",
      )}
    </p>
  {/if}
  {#if !loading && unavailable > 0}
    <p class="settings-note warn">
      {t(lang, "customIcons.previewUnavailable", { count: unavailable })}
    </p>
  {/if}
  {#if error}<p class="settings-note warn" role="alert">{error}</p>{/if}
  <p class="settings-note">{t(lang, "entryQuickEdit.iconHint")}</p>
  {#if !valid}
    <p class="settings-note warn" role="alert">{t(lang, "entryQuickEdit.iconInvalid")}</p>
  {/if}
  {#snippet actions()}
    <Button disabled={busy} onclick={onclose}>{t(lang, "common.cancel")}</Button>
    {#if onreset}<Button disabled={busy} onclick={chooseDefault}
        >{t(lang, "page.resetGroupIcon")}</Button
      >{/if}
    {#if onmanage}<Button
        disabled={busy || loading}
        onclick={() => {
          if (!busy && !loading)
            onmanage?.(useDefault ? null : selection ? { ...selection } : null);
        }}>{t(lang, "customIcons.manage")}</Button
      >{/if}
    <Button variant="primary" disabled={busy || loading || !valid} onclick={accept}
      >{t(lang, "entryQuickEdit.iconApply")}</Button
    >
  {/snippet}
</ModalShell>

<style>
  .icon-grid {
    display: grid;
    /* 30px reserves the existing 16px icon, 4px gap, 8px padding and 2px border. */
    grid-template-columns: repeat(auto-fill, minmax(min(100%, max(44px, calc(30px + 2ch))), 1fr));
    gap: 4px;
    min-width: 0;
    font-size: var(--font-size-secondary, 11px);
    font-variant-numeric: tabular-nums;
  }
  .icon-grid--custom {
    grid-template-columns: repeat(auto-fill, minmax(min(100%, max(44px, calc(30px + 3ch))), 1fr));
  }
  .icon-option {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 30px;
    min-width: 0;
    padding: 0 4px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    cursor: pointer;
    font-size: var(--font-size-secondary, 11px);
  }
  .icon-option:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }
  .icon-option.selected {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }
  .icon-symbol {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: 0 0 16px;
    width: 16px;
    height: 16px;
  }
  .icon-number {
    flex: 0 0 auto;
    white-space: nowrap;
  }
  .icon-image {
    flex: 0 0 16px;
    width: 16px;
    height: 16px;
    object-fit: contain;
  }
</style>
