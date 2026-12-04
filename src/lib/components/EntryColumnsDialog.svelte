<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  type Column = { id: string; label: string; visible: boolean; width: number };
  type ColumnDraft = { id: string; label: string; visible: boolean; widthText: string };
  interface Props {
    columns: readonly Column[];
    onapply: (columns: { id: string; visible: boolean; width: number }[]) => void;
    onclose: () => void;
  }

  let { columns, onapply, onclose }: Props = $props();
  const PAGE_SIZE = 100;
  // Capture once. Parent source changes never replace this local transaction.
  const captured = untrack(() => captureColumns(columns));
  let draft = $state<ColumnDraft[]>(captured ?? []);
  let query = $state("");
  let pageIndex = $state(0);
  let finished = $state(false);
  let listRef = $state<HTMLUListElement>();
  let alive = true;
  const lang = $derived($appSettings.general.language);
  const matches = $derived(filteredColumns(draft, query));
  const positions = $derived(new Map(draft.map((column, index) => [column.id, index])));
  const page = $derived(columnPage(matches, pageIndex));
  const invalidColumns = $derived(draft.filter((column) => parseWidth(column) === null));
  const canApply = $derived(captured !== null && invalidColumns.length === 0 && !finished);
  onDestroy(() => {
    alive = false;
  });

  function captureColumns(source: readonly Column[]): ColumnDraft[] | null {
    if (!Array.isArray(source)) return null;
    const ids = new Set<string>();
    const result: ColumnDraft[] = [];
    for (let index = 0; index < source.length; index += 1) {
      if (!(index in source)) return null;
      const column = source[index];
      if (
        !column ||
        typeof column.id !== "string" ||
        column.id.length === 0 ||
        ids.has(column.id) ||
        typeof column.label !== "string" ||
        typeof column.visible !== "boolean" ||
        typeof column.width !== "number" ||
        !Number.isFinite(column.width)
      )
        return null;
      ids.add(column.id);
      result.push({
        id: column.id,
        label: column.label,
        visible: column.visible,
        widthText: String(column.width),
      });
    }
    return result;
  }

  function parseWidth(column: ColumnDraft): number | null {
    if (!/^\d{1,3}$/.test(column.widthText)) return null;
    const value = Number(column.widthText);
    if (value >= 30 && value <= 400) return value;
    return column.id === "title" && value === 0 ? value : null;
  }

  function filteredColumns(source: readonly ColumnDraft[], text: string): ColumnDraft[] {
    const needle = text.trim().toLowerCase();
    return source.filter(
      (column) =>
        !needle ||
        column.id.toLowerCase().includes(needle) ||
        column.label.toLowerCase().includes(needle),
    );
  }

  function columnPage(source: readonly ColumnDraft[], requested: number) {
    const count = Math.max(1, Math.ceil(source.length / PAGE_SIZE));
    const index = Number.isSafeInteger(requested) ? Math.max(0, Math.min(requested, count - 1)) : 0;
    const start = index * PAGE_SIZE;
    const end = Math.min(source.length, start + PAGE_SIZE);
    return {
      index,
      count,
      first: source.length ? start + 1 : 0,
      last: end,
      rows: source.slice(start, end),
    };
  }

  function movedColumns(source: ColumnDraft[], id: string, direction: -1 | 1): ColumnDraft[] {
    if (direction !== -1 && direction !== 1) return source;
    const index = source.findIndex((column) => column.id === id);
    const next = index + direction;
    if (index < 0 || next < 0 || next >= source.length) return source;
    const result = [...source];
    [result[index], result[next]] = [result[next], result[index]];
    return result;
  }

  function serializeColumns(source: readonly ColumnDraft[]) {
    const ids = new Set<string>();
    const result: { id: string; visible: boolean; width: number }[] = [];
    for (const column of source) {
      const width = parseWidth(column);
      if (!column.id || ids.has(column.id) || typeof column.visible !== "boolean" || width === null)
        return null;
      ids.add(column.id);
      result.push({ id: column.id, visible: column.visible, width });
    }
    return result;
  }

  function setWidth(id: string, text: string): void {
    if (!alive || finished) return;
    const column = draft.find((row) => row.id === id);
    if (column) column.widthText = text;
  }

  function setVisibility(id: string, visible: boolean): void {
    if (!alive || finished || typeof visible !== "boolean") return;
    const column = draft.find((row) => row.id === id);
    if (column) column.visible = visible;
  }

  function updateSearch(text: string): void {
    if (!alive || finished) return;
    query = text;
    pageIndex = 0;
  }

  function changePage(direction: -1 | 1): void {
    if (!alive || finished) return;
    pageIndex = Math.max(0, Math.min(page.index + direction, page.count - 1));
    const region = listRef?.closest<HTMLElement>("[data-modal-scroll-region]");
    if (region) region.scrollTop = 0;
  }

  function moveColumn(id: string, direction: -1 | 1): void {
    if (!alive || finished) return;
    const next = movedColumns(draft, id, direction);
    if (next === draft) return;
    draft = next;
    const index = filteredColumns(draft, query).findIndex((column) => column.id === id);
    if (index >= 0) pageIndex = Math.floor(index / PAGE_SIZE);
    void focusMovedColumn(id, direction, draft);
  }

  async function focusMovedColumn(
    id: string,
    direction: -1 | 1,
    source: ColumnDraft[],
  ): Promise<void> {
    const list = listRef;
    await tick();
    if (!alive || finished || draft !== source || listRef !== list || !list?.isConnected) return;
    const row = Array.from(list.querySelectorAll<HTMLElement>("[data-column-id]")).find(
      (element) => element.dataset.columnId === id,
    );
    if (!row) return;
    let button = row.querySelector<HTMLButtonElement>(
      direction < 0 ? '[data-move="up"] button' : '[data-move="down"] button',
    );
    if (!button || button.disabled)
      button = row.querySelector<HTMLButtonElement>("button:not([disabled])");
    button?.focus({ preventScroll: true });
    const region = row.closest<HTMLElement>("[data-modal-scroll-region]");
    if (!region) return;
    const bounds = region.getBoundingClientRect();
    const rowBounds = row.getBoundingClientRect();
    // A wrapped row can exceed the short-window body. Reveal its focused
    // control with the shared 8px focus space instead of aligning the row top.
    const target = rowBounds.bottom - rowBounds.top > region.clientHeight ? button : null;
    const item = target ? target.getBoundingClientRect() : rowBounds;
    const top = target ? bounds.top + region.clientTop + 8 : bounds.top;
    const bottom = target ? bounds.top + region.clientTop + region.clientHeight - 8 : bounds.bottom;
    if (item.top < top) region.scrollTop += item.top - top;
    else if (item.bottom > bottom) region.scrollTop += item.bottom - bottom;
  }

  function applyDraft(): void {
    if (!alive || finished || captured === null) return;
    const result = serializeColumns(draft);
    if (!result) return;
    finished = true;
    onapply(result);
  }

  function cancelDraft(): void {
    if (!alive || finished) return;
    finished = true;
    onclose();
  }
</script>

<ModalShell
  title={t(lang, "colconfig.title")}
  description={t(lang, "colconfig.description")}
  size="large"
  scrollable
  closeOnEscape
  onclose={cancelDraft}
>
  {#snippet children()}
    <TextField
      size="control"
      value={query}
      ariaLabel={t(lang, "colconfig.search")}
      placeholder={t(lang, "colconfig.search")}
      spellcheck={false}
      disabled={finished}
      oninput={(event) => updateSearch(event.currentTarget.value)}
    />
    <p class="settings-note" role="status">
      {t(lang, "colconfig.count", {
        shown: page.rows.length,
        matched: matches.length,
        total: draft.length,
      })}
    </p>
    <p class="settings-note">{t(lang, "colconfig.widthHint")}</p>
    {#if captured === null || invalidColumns.length > 0}
      <p class="settings-note warn" role="status">
        {t(lang, "colconfig.invalidWidth", {
          label: invalidColumns[0]?.label ?? "",
          count: invalidColumns.length || 1,
        })}
      </p>
    {/if}
    <ul class="columns" bind:this={listRef}>
      {#each page.rows as column (column.id)}
        {@const index = positions.get(column.id)!}
        <li class="column-row" data-column-id={column.id}>
          <div class="column-info">
            <strong>{index + 1}. {column.label}</strong>
            {#if column.label !== column.id}<span>{column.id}</span>{/if}
          </div>
          <Toggle
            checked={column.visible}
            ariaLabel={column.label || column.id}
            disabled={finished}
            onchange={(visible) => setVisibility(column.id, visible)}
          />
          <div class="column-width">
            <TextField
              size="control"
              numeric
              value={column.widthText}
              ariaLabel={`${column.label} · ${t(lang, "colconfig.width")}`}
              invalid={parseWidth(column) === null}
              disabled={finished}
              oninput={(event) => setWidth(column.id, event.currentTarget.value)}
            />
          </div>
          <div class="column-move">
            <span data-move="up">
              <Button
                variant="field"
                title={t(lang, "colconfig.moveUp")}
                ariaLabel={`${column.label} · ${t(lang, "colconfig.moveUp")}`}
                disabled={finished || index === 0}
                onclick={() => moveColumn(column.id, -1)}
                ><span class="up-icon" aria-hidden="true"
                  ><AppIcon name="chevron-down" size={12} /></span
                ></Button
              >
            </span>
            <span data-move="down">
              <Button
                variant="field"
                title={t(lang, "colconfig.moveDown")}
                ariaLabel={`${column.label} · ${t(lang, "colconfig.moveDown")}`}
                disabled={finished || index === draft.length - 1}
                onclick={() => moveColumn(column.id, 1)}
                ><AppIcon name="chevron-down" size={12} /></Button
              >
            </span>
          </div>
        </li>
      {/each}
    </ul>
    {#if matches.length === 0}<p class="settings-note">{t(lang, "colconfig.empty")}</p>{/if}
  {/snippet}
  {#snippet actions()}
    {#if page.count > 1}
      <nav
        class="pagination"
        aria-label={t(lang, "colconfig.pages", { page: page.index + 1, pages: page.count })}
      >
        <Button disabled={finished || page.index === 0} onclick={() => changePage(-1)}>
          {t(lang, "colconfig.previousPage")}
        </Button>
        <span class="settings-note" role="status">
          {t(lang, "colconfig.pageRange", {
            first: page.first,
            last: page.last,
            matched: matches.length,
          })}
        </span>
        <Button disabled={finished || page.index === page.count - 1} onclick={() => changePage(1)}>
          {t(lang, "colconfig.nextPage")}
        </Button>
      </nav>
    {/if}
    <Button disabled={finished} onclick={cancelDraft}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" disabled={!canApply} onclick={applyDraft}
      >{t(lang, "common.apply")}</Button
    >
  {/snippet}
</ModalShell>

<style>
  .columns {
    margin: 8px 0 0;
    padding: 0;
    list-style: none;
  }

  .column-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 72px auto;
    align-items: center;
    gap: 6px;
    padding: 6px 0;
    border-bottom: 1px solid var(--border-subtle);
  }

  .column-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .column-info strong {
    color: var(--text-primary);
    font-size: var(--font-size-secondary, 11px);
    font-weight: 560;
  }

  .column-info span {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
  }

  .column-width {
    min-width: 0;
  }

  .column-move {
    display: flex;
    gap: 4px;
  }

  .up-icon {
    display: flex;
    transform: rotate(180deg);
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
    overflow-wrap: anywhere;
  }

  @media (max-width: 480px) {
    .column-row {
      grid-template-columns: auto minmax(0, 1fr) auto;
    }

    .column-info {
      grid-column: 1 / -1;
    }
  }
</style>
