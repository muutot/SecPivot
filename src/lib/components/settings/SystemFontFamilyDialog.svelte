<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import { loadSystemFontFamilies } from "$lib/services/system-font-families";
  import { isLocalFontFamilyName, localFontFamilyCss } from "$lib/utils/local-font-family";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";

  interface Props {
    initialValue: string;
    onselect: (name: string) => void;
    onclose: () => void;
  }

  let { initialValue, onselect, onclose }: Props = $props();
  const PAGE_SIZE = 48;
  const initialName = untrack(() => initialValue);
  const sourceSelect = untrack(() => onselect);
  const sourceClose = untrack(() => onclose);
  const listId = $props.id();
  const lang = $derived($appSettings.general.language);
  let catalog = $state.raw<readonly string[]>([]);
  let phase = $state<"loading" | "ready" | "unsupported" | "error">("loading");
  let query = $state("");
  let pageIndex = $state(0);
  let selected = $state("");
  let finished = $state(false);
  let listRef = $state<HTMLDivElement>();
  let disposed = false;
  let loadGeneration = 0;
  const matches = $derived(filteredNames(catalog, query));
  const page = $derived(fontPage(matches, pageIndex));
  const selectedIndex = $derived(page.rows.indexOf(selected));
  const canChoose = $derived(
    isCurrentDialog() && phase === "ready" && selectedIndex >= 0 && isLocalFontFamilyName(selected),
  );

  onMount(() => {
    void loadCatalog();
  });
  onDestroy(() => {
    disposed = true;
    loadGeneration += 1;
  });

  async function loadCatalog(): Promise<void> {
    if (!isCurrentDialog()) return;
    const generation = ++loadGeneration;
    phase = "loading";
    catalog = [];
    selected = "";
    pageIndex = 0;
    try {
      const names = await loadSystemFontFamilies();
      if (!isCurrentDialog() || loadGeneration !== generation) return;
      if (names === null) {
        phase = "unsupported";
        return;
      }
      catalog = [...names];
      query = "";
      const index = catalog.indexOf(initialName);
      if (index >= 0 && isLocalFontFamilyName(initialName)) {
        selected = initialName;
        pageIndex = Math.floor(index / PAGE_SIZE);
      }
      phase = "ready";
    } catch {
      if (!isCurrentDialog() || loadGeneration !== generation) return;
      phase = "error";
    }
  }

  function isCurrentDialog(): boolean {
    return (
      !disposed &&
      !finished &&
      initialValue === initialName &&
      onselect === sourceSelect &&
      onclose === sourceClose
    );
  }

  function filteredNames(source: readonly string[], text: string): string[] {
    const needle = text.trim().toLowerCase();
    return source.filter((name) => !needle || name.toLowerCase().includes(needle));
  }

  function fontPage(source: readonly string[], requested: number) {
    const count = Math.max(1, Math.ceil(source.length / PAGE_SIZE));
    const index = Number.isSafeInteger(requested) ? Math.max(0, Math.min(requested, count - 1)) : 0;
    const start = index * PAGE_SIZE;
    return { index, count, rows: source.slice(start, start + PAGE_SIZE) };
  }

  function updateSearch(text: string): void {
    if (!isCurrentDialog() || phase !== "ready" || text === query) return;
    query = text;
    pageIndex = 0;
    selected = "";
  }

  function changePage(direction: -1 | 1): void {
    if (!isCurrentDialog() || phase !== "ready" || (direction !== -1 && direction !== 1)) return;
    const next = Math.max(0, Math.min(page.index + direction, page.count - 1));
    if (next === page.index) return;
    pageIndex = next;
    selected = "";
    const region = listRef?.closest<HTMLElement>("[data-modal-scroll-region]");
    if (region) region.scrollTop = 0;
  }

  function selectFont(name: string): void {
    if (
      !isCurrentDialog() ||
      phase !== "ready" ||
      !page.rows.includes(name) ||
      !isLocalFontFamilyName(name)
    ) {
      return;
    }
    selected = name;
    listRef?.focus({ preventScroll: true });
  }

  function handleListKeydown(event: KeyboardEvent): void {
    if (
      !isCurrentDialog() ||
      phase !== "ready" ||
      event.defaultPrevented ||
      event.isComposing ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey
    ) {
      return;
    }
    const rows = page.rows;
    if (!rows.length) return;
    let index = selectedIndex;
    if (event.key === "ArrowDown") index = Math.min(index + 1, rows.length - 1);
    else if (event.key === "ArrowUp") index = index < 0 ? rows.length - 1 : Math.max(0, index - 1);
    else if (event.key === "Home") index = 0;
    else if (event.key === "End") index = rows.length - 1;
    else if (event.key === "PageDown" || event.key === "PageUp") {
      event.preventDefault();
      changePage(event.key === "PageDown" ? 1 : -1);
      return;
    } else if (event.key === "Enter") {
      event.preventDefault();
      chooseSelection();
      return;
    } else return;
    event.preventDefault();
    selectFont(rows[index]);
    const row = listRef?.querySelector<HTMLElement>(`[data-font-index="${index}"]`);
    const region = row?.closest<HTMLElement>("[data-modal-scroll-region]");
    if (!row || !region) return;
    const bounds = region.getBoundingClientRect();
    const item = row.getBoundingClientRect();
    if (item.top < bounds.top + 8) region.scrollTop += item.top - bounds.top - 8;
    else if (item.bottom > bounds.bottom - 8) region.scrollTop += item.bottom - bounds.bottom + 8;
  }

  function chooseSelection(): void {
    if (!isCurrentDialog() || !canChoose) return;
    finished = true;
    loadGeneration += 1;
    sourceSelect(selected);
  }

  function cancelSelection(): void {
    if (!isCurrentDialog()) return;
    finished = true;
    loadGeneration += 1;
    sourceClose();
  }
</script>

<ModalShell
  title={t(lang, "settings.systemFontTitle")}
  size="large"
  scrollable
  showClose
  closeOnEscape
  onclose={cancelSelection}
>
  <TextField
    size="control"
    value={query}
    ariaLabel={t(lang, "settings.systemFontSearch")}
    placeholder={t(lang, "settings.systemFontSearch")}
    spellcheck={false}
    autocomplete="off"
    maxlength={128}
    disabled={finished || phase !== "ready"}
    oninput={(event) => updateSearch(event.currentTarget.value)}
  />
  {#if phase === "loading"}
    <p class="settings-note" role="status">{t(lang, "settings.systemFontLoading")}</p>
  {:else if phase === "unsupported"}
    <p class="settings-note" role="status">{t(lang, "settings.systemFontUnsupported")}</p>
  {:else if phase === "error"}
    <Feedback inline message={t(lang, "settings.systemFontLoadFailed")} />
    <div class="retry-row">
      <Button variant="action" disabled={finished} onclick={loadCatalog}>
        {t(lang, "common.retry")}
      </Button>
    </div>
  {:else}
    <p class="settings-note" role="status">
      {t(lang, "settings.systemFontCount", { count: matches.length })}
    </p>
    {#if catalog.length === 0}
      <p class="settings-note">{t(lang, "settings.systemFontEmpty")}</p>
    {:else if matches.length === 0}
      <p class="settings-note">{t(lang, "settings.systemFontNoMatches")}</p>
    {:else}
      <div
        class="font-list"
        role="listbox"
        aria-label={t(lang, "settings.systemFontTitle")}
        aria-activedescendant={selectedIndex >= 0 ? `${listId}-${selectedIndex}` : undefined}
        tabindex="0"
        bind:this={listRef}
        onkeydown={handleListKeydown}
      >
        {#each page.rows as name, index (name)}
          <button
            type="button"
            id={`${listId}-${index}`}
            class="font-option"
            class:selected={name === selected}
            role="option"
            aria-selected={name === selected}
            tabindex="-1"
            data-font-index={index}
            disabled={finished}
            onclick={() => selectFont(name)}
          >{name}</button>
        {/each}
      </div>
    {/if}
    {#if selected}
      <p class="settings-note selected-name">
        {t(lang, "settings.systemFontSelected", { name: selected })}
      </p>
    {/if}
  {/if}
  {#snippet actions()}
    {#if canChoose}
      <div class="font-preview">
        <span class="settings-note">{t(lang, "settings.systemFontPreview")}</span>
        <span class="font-sample" style:font-family={localFontFamilyCss(selected)}>
          {t(lang, "settings.systemFontSample")}
        </span>
      </div>
    {/if}
    {#if phase === "ready" && page.count > 1}
      <nav class="pagination" aria-label={t(lang, "settings.systemFontTitle")}>
        <Button disabled={finished || page.index === 0} onclick={() => changePage(-1)}>
          {t(lang, "common.previous")}
        </Button>
        <span class="settings-note" role="status">
          {t(lang, "settings.systemFontPage", { page: page.index + 1, pages: page.count })}
        </span>
        <Button disabled={finished || page.index === page.count - 1} onclick={() => changePage(1)}>
          {t(lang, "common.next")}
        </Button>
      </nav>
    {/if}
    <Button disabled={finished} onclick={cancelSelection}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" disabled={!canChoose} onclick={chooseSelection}>
      {t(lang, "common.choose")}
    </Button>
  {/snippet}
</ModalShell>

<style>
  .font-list {
    display: grid;
    gap: 2px;
    margin-top: 8px;
    min-width: 0;
  }

  .font-option {
    width: 100%;
    min-height: 30px;
    padding: 5px 8px;
    border: 1px solid transparent;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-primary);
    background: transparent;
    text-align: left;
    font-size: var(--settings-control-size, var(--font-size-secondary, 11px));
    line-height: 1.35;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .font-option:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .font-option.selected {
    border-color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 18%, var(--card-bg));
  }

  .font-preview {
    display: grid;
    flex: 1 1 100%;
    gap: 4px;
    min-width: 0;
    padding: 6px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--card-bg);
    text-align: left;
  }

  .font-preview .settings-note {
    margin: 0;
  }

  .font-sample {
    min-width: 0;
    color: var(--text-primary);
    font-size: var(--font-size-base, 14px);
    line-height: 1.4;
    overflow-wrap: anywhere;
  }

  .pagination {
    display: flex;
    align-items: center;
    flex: 1 1 100%;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
  }

  .pagination .settings-note {
    margin: 0;
  }

  .selected-name {
    overflow-wrap: anywhere;
  }

  .retry-row {
    margin-top: 8px;
  }
</style>
