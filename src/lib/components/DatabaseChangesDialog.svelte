<script lang="ts">
  import { untrack } from "svelte";
  import type { DatabaseChangeDisplayRow } from "$lib/types/vault";
  import { appSettings } from "$lib/services/settings";
  import { t, type I18nKey } from "$lib/i18n";
  import { formatLocalDate, formatLocalDateTime } from "$lib/utils/date";
  import AppIcon, { type IconName } from "$lib/components/AppIcon.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Select from "$lib/components/Select.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";

  interface Props {
    rows: DatabaseChangeDisplayRow[];
    pending: boolean;
    error: string | null;
    onclose: () => void;
    onlocate: (row: DatabaseChangeDisplayRow) => void;
  }

  type ObjectFilter = "all" | DatabaseChangeDisplayRow["objectType"];
  type ActionFilter = "all" | DatabaseChangeDisplayRow["action"];

  let { rows, pending, error, onclose, onlocate }: Props = $props();
  let s = $state($appSettings);
  $effect(() => appSettings.subscribe((value) => (s = value)));
  const lang = $derived(s.general.language);
  const dateLocale = $derived(lang === "en" ? "en-US" : "zh-CN");
  const PAGE_SIZE = 100;
  let objectFilter = $state<ObjectFilter>("all");
  let actionFilter = $state<ActionFilter>("all");
  let nameFilter = $state("");
  let pageIndex = $state(0);
  let contentRef = $state<HTMLDivElement>();

  const OBJECT_LABELS: Record<DatabaseChangeDisplayRow["objectType"], I18nKey> = {
    entry: "databaseChanges.object.entry",
    group: "databaseChanges.object.group",
    database: "databaseChanges.object.database",
    icon: "databaseChanges.object.icon",
  };
  const OBJECT_ICONS: Record<DatabaseChangeDisplayRow["objectType"], IconName> = {
    entry: "key",
    group: "folder",
    database: "database",
    icon: "palette",
  };
  const ACTION_LABELS: Record<DatabaseChangeDisplayRow["action"], I18nKey> = {
    created: "databaseChanges.action.created",
    modified: "databaseChanges.action.modified",
    moved: "databaseChanges.action.moved",
    deleted: "databaseChanges.action.deleted",
    restored: "databaseChanges.action.restored",
  };

  const objectOptions = $derived([
    { value: "all" as ObjectFilter, label: t(lang, "databaseChanges.allObjects") },
    ...Object.entries(OBJECT_LABELS).map(([value, key]) => ({
      value: value as ObjectFilter,
      label: t(lang, key),
    })),
  ]);
  const actionOptions = $derived([
    { value: "all" as ActionFilter, label: t(lang, "databaseChanges.allActions") },
    ...Object.entries(ACTION_LABELS).map(([value, key]) => ({
      value: value as ActionFilter,
      label: t(lang, key),
    })),
  ]);

  function filterRows(
    source: readonly DatabaseChangeDisplayRow[],
    object: ObjectFilter,
    action: ActionFilter,
    name: string,
  ): DatabaseChangeDisplayRow[] {
    const query = name.trim().toLocaleLowerCase();
    return source.filter(
      (row) =>
        (object === "all" || row.objectType === object) &&
        (action === "all" || row.action === action) &&
        (query.length === 0 || row.name.toLocaleLowerCase().includes(query)),
    );
  }

  function changePageRows(source: readonly DatabaseChangeDisplayRow[], requested: number) {
    const count = Math.max(1, Math.ceil(source.length / PAGE_SIZE));
    const index = Number.isSafeInteger(requested) ? Math.max(0, Math.min(requested, count - 1)) : 0;
    const start = index * PAGE_SIZE;
    const end = Math.min(source.length, start + PAGE_SIZE);
    return {
      index,
      count,
      first: source.length === 0 ? 0 : start + 1,
      last: end,
      total: source.length,
      rows: source.slice(start, end),
    };
  }

  function groupRows(source: readonly DatabaseChangeDisplayRow[], locale: string) {
    const groups: { key: string; day: string; rows: DatabaseChangeDisplayRow[] }[] = [];
    for (const row of source) {
      const day = formatLocalDate(row.time, locale);
      const last = groups[groups.length - 1];
      if (last && last.day === day) last.rows.push(row);
      else groups.push({ key: row.id, day, rows: [row] });
    }
    return groups;
  }

  function timeOfDay(iso: string): string {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    return `${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}:${String(date.getSeconds()).padStart(2, "0")}`;
  }

  const filteredRows = $derived(filterRows(rows, objectFilter, actionFilter, nameFilter));
  const page = $derived(changePageRows(filteredRows, pageIndex));
  const dayGroups = $derived(groupRows(page.rows, dateLocale));

  function scrollToStart(): void {
    const region = contentRef?.closest<HTMLElement>("[data-modal-scroll-region]");
    if (region) region.scrollTop = 0;
  }

  function resetPage(): void {
    pageIndex = 0;
    scrollToStart();
  }

  $effect(() => {
    const source = rows;
    untrack(() => {
      if (source) resetPage();
    });
  });

  function changeObjectFilter(value: ObjectFilter): void {
    if (pending) return;
    objectFilter = value;
    resetPage();
  }

  function changeActionFilter(value: ActionFilter): void {
    if (pending) return;
    actionFilter = value;
    resetPage();
  }

  function changeNameFilter(value: string): void {
    if (pending) return;
    nameFilter = value;
    resetPage();
  }

  function changePage(direction: -1 | 1): void {
    if (pending || error !== null) return;
    pageIndex = Math.max(0, Math.min(page.index + direction, page.count - 1));
    scrollToStart();
  }

  function locateRow(row: DatabaseChangeDisplayRow): void {
    if (
      pending ||
      error !== null ||
      !row.locatable ||
      !rows.includes(row) ||
      !page.rows.includes(row)
    )
      return;
    onlocate(row);
  }
</script>

<ModalShell
  title={t(lang, "databaseChanges.title")}
  description={t(lang, "databaseChanges.desc")}
  size="large"
  scrollable
  showClose
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="clock" size={19} />{/snippet}
  {#snippet children()}
    <div bind:this={contentRef} class="changes-content" aria-busy={pending}>
      <div class="filters">
        <div class="filter-field">
          <span>{t(lang, "databaseChanges.objectType")}</span>
          <Select
            value={objectFilter}
            options={objectOptions}
            ariaLabel={t(lang, "databaseChanges.objectType")}
            className="database-changes-select"
            disabled={pending}
            onchange={changeObjectFilter}
          />
        </div>
        <div class="filter-field">
          <span>{t(lang, "databaseChanges.action")}</span>
          <Select
            value={actionFilter}
            options={actionOptions}
            ariaLabel={t(lang, "databaseChanges.action")}
            className="database-changes-select"
            disabled={pending}
            onchange={changeActionFilter}
          />
        </div>
        <div class="filter-field name-filter">
          <span>{t(lang, "databaseChanges.nameFilter")}</span>
          <TextField
            value={nameFilter}
            size="control"
            ariaLabel={t(lang, "databaseChanges.nameFilter")}
            placeholder={t(lang, "databaseChanges.namePlaceholder")}
            autocomplete="off"
            spellcheck={false}
            disabled={pending}
            oninput={(event) => changeNameFilter(event.currentTarget.value)}
          />
        </div>
      </div>
      {#if pending}
        <p class="settings-note" role="status">{t(lang, "databaseChanges.pending")}</p>
      {:else if error !== null}
        <p class="settings-note warn" role="status">{t(lang, "databaseChanges.error")}</p>
      {:else if rows.length === 0}
        <p class="settings-note" role="status">{t(lang, "databaseChanges.empty")}</p>
      {:else if filteredRows.length === 0}
        <p class="settings-note" role="status">{t(lang, "databaseChanges.noMatches")}</p>
      {:else}
        <p class="settings-note" role="status">
          {t(lang, "databaseChanges.count", { count: filteredRows.length, total: rows.length })}
        </p>
        {#each dayGroups as group (group.key)}
          <div class="day-label">{group.day}</div>
          <ul class="change-list">
            {#each group.rows as row (row.id)}
              {@const name = row.name || t(lang, "databaseChanges.unnamed")}
              <li class="change-row">
                <time datetime={row.time} title={formatLocalDateTime(row.time, dateLocale)}>
                  {timeOfDay(row.time)}
                </time>
                <span class="object-icon" aria-hidden="true">
                  <AppIcon name={OBJECT_ICONS[row.objectType]} size={16} />
                </span>
                <span class="object-info">
                  <strong title={name}>{name}</strong>
                  <span class="object-meta">
                    <span>{t(lang, OBJECT_LABELS[row.objectType])}</span>
                    <span>{t(lang, ACTION_LABELS[row.action])}</span>
                  </span>
                </span>
                {#if row.locatable}
                  <span class="row-location">
                    <Button
                      variant="action"
                      ariaLabel={t(lang, "databaseChanges.locateObject", { name })}
                      onclick={() => locateRow(row)}
                    >
                      <AppIcon name="locate" size={12} />
                      {t(lang, "databaseChanges.locate")}
                    </Button>
                  </span>
                {/if}
                <span class="change-details">
                  {#each row.changes as change, index (index)}
                    <span class="change" title={change}>{change}</span>
                  {:else}
                    <span>{t(lang, "databaseChanges.noDetails")}</span>
                  {/each}
                </span>
              </li>
            {/each}
          </ul>
        {/each}
      {/if}
    </div>
  {/snippet}
  {#snippet actions()}
    {#if !pending && error === null && page.count > 1}
      <nav class="pagination" aria-label={t(lang, "databaseChanges.pages")}>
        <Button disabled={page.index === 0} onclick={() => changePage(-1)}>
          {t(lang, "databaseChanges.previousPage")}
        </Button>
        <span class="settings-note" role="status">
          {t(lang, "databaseChanges.pageRange", {
            first: page.first,
            last: page.last,
            total: page.total,
          })}
        </span>
        <Button disabled={page.index === page.count - 1} onclick={() => changePage(1)}>
          {t(lang, "databaseChanges.nextPage")}
        </Button>
      </nav>
    {/if}
    <Button variant="primary" onclick={onclose}>{t(lang, "common.close")}</Button>
  {/snippet}
</ModalShell>

<style>
  .changes-content {
    min-width: 0;
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    min-width: 0;
    margin-bottom: 10px;
  }

  .filter-field {
    display: flex;
    flex: 1 1 128px;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }

  .filter-field > span {
    overflow-wrap: anywhere;
  }

  .filter-field :global(.database-changes-select) {
    width: 100%;
    min-width: 0;
  }

  .name-filter {
    flex-basis: 100%;
  }

  .day-label {
    margin: 10px 0 4px;
    color: var(--text-muted);
    font-size: var(--font-size-tiny, 10px);
  }

  .change-list {
    margin: 0;
    padding: 0;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-control-radius, 6px);
    list-style: none;
  }

  .change-row + .change-row {
    border-top: 1px solid var(--border-subtle);
  }

  .change-row {
    display: grid;
    grid-template-columns: auto 16px minmax(0, 1fr) auto;
    align-items: start;
    gap: 4px 6px;
    min-width: 0;
    padding: 6px 8px;
    color: var(--text-primary);
  }

  time {
    max-width: 80px;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .object-icon {
    display: flex;
    width: 16px;
    height: 16px;
    color: var(--text-muted);
  }

  .object-info {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: 2px;
  }

  .object-info strong {
    overflow: hidden;
    color: var(--text-primary);
    font-size: var(--font-size-secondary, 11px);
    font-weight: 560;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .object-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 6px;
    min-width: 0;
    color: var(--text-muted);
    font-size: var(--font-size-tiny, 10px);
    overflow-wrap: anywhere;
  }

  .object-meta > span {
    min-width: 0;
  }

  .row-location {
    grid-column: 4;
  }

  .change-details {
    display: flex;
    grid-column: 3 / -1;
    flex-wrap: wrap;
    gap: 2px 6px;
    min-width: 0;
    color: var(--text-secondary);
    font-size: var(--font-size-tiny, 10px);
  }

  .change {
    min-width: 0;
    max-width: 100%;
    overflow-wrap: anywhere;
  }

  .pagination {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
  }

  .pagination .settings-note {
    margin: 0;
    overflow-wrap: anywhere;
  }

  @media (max-width: 480px) {
    .change-row {
      grid-template-columns: auto 16px minmax(0, 1fr);
    }

    .row-location {
      grid-column: 3;
      justify-self: end;
    }

    .change-details {
      grid-column: 1 / -1;
    }
  }
</style>
