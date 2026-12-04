<script lang="ts">
  import { untrack } from "svelte";
  import type { HistoryEventChange, HistoryEventFindEvent } from "$lib/types/vault";
  import type { HistoryEventDisplayRow } from "$lib/utils/history-event-find";
  import { appSettings } from "$lib/services/settings";
  import { t, type I18nKey } from "$lib/i18n";
  import { formatLocalDate, formatLocalDateTime } from "$lib/utils/date";
  import { keepassIconName } from "$lib/utils/keepass-icons";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  interface Props {
    rows: readonly HistoryEventDisplayRow[];
    loading: boolean;
    failed: boolean;
    onclose: () => void;
    onselect: (entryId: string) => void;
  }

  let { rows, loading, failed, onclose, onselect }: Props = $props();
  let s = $state($appSettings);
  $effect(() => appSettings.subscribe((value) => (s = value)));
  const lang = $derived(s.general.language);
  const dateLocale = $derived(lang === "en" ? "en-US" : "zh-CN");
  const PAGE_SIZE = 100;
  let pageIndex = $state(0);
  let listRef = $state<HTMLDivElement>();

  const FIELD_LABELS: Record<
    Exclude<HistoryEventChange["kind"], "customField" | "attachment" | "customData">,
    I18nKey
  > = {
    title: "editor.title",
    username: "tcato.username",
    password: "tcato.password",
    url: "detail.url",
    notes: "detail.notes",
    icon: "editor.iconSection",
    qualityCheck: "editor.qualityCheck",
    expires: "detail.expires",
    foregroundColor: "history.foregroundColor",
    backgroundColor: "history.backgroundColor",
    tags: "detail.tags",
    overrideUrl: "editor.overrideUrl",
    uuid: "columns.uuid",
    autoType: "menu.autotype",
    organization: "historyEvents.organization",
  };

  function changeLabel(change: HistoryEventChange, language: typeof lang): string {
    const suffix = t(language, `timeline.${change.change}`);
    if (change.kind === "customField")
      return t(language, "timeline.fieldChange", { name: change.name ?? "", change: suffix });
    if (change.kind === "attachment")
      return t(language, "timeline.attachmentChange", { name: change.name ?? "", change: suffix });
    if (change.kind === "customData")
      return `${t(language, "history.tabCustomData")} ${change.name ?? ""}${suffix}`;
    return t(language, FIELD_LABELS[change.kind]);
  }

  function eventLabels(event: HistoryEventFindEvent, language: typeof lang): string[] {
    if (event.created) return [t(language, "historyEvents.created")];
    if (event.changes.length === 0) return [t(language, "historyEvents.unchanged")];
    return event.changes.map((change) => changeLabel(change, language));
  }

  function eventKey(row: HistoryEventDisplayRow): string {
    return `${row.event.entryId}:${row.event.ordinal}`;
  }

  function eventPage(source: readonly HistoryEventDisplayRow[], requested: number) {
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

  function groupRows(source: readonly HistoryEventDisplayRow[], locale: string) {
    const groups: { key: string; day: string; rows: HistoryEventDisplayRow[] }[] = [];
    for (const row of source) {
      const day = formatLocalDate(row.event.time, locale);
      const last = groups[groups.length - 1];
      if (last && last.day === day) last.rows.push(row);
      else groups.push({ key: eventKey(row), day, rows: [row] });
    }
    return groups;
  }

  function timeOfDay(iso: string): string {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    return `${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}:${String(date.getSeconds()).padStart(2, "0")}`;
  }

  const page = $derived(eventPage(rows, pageIndex));
  const dayGroups = $derived(groupRows(page.rows, dateLocale));

  $effect(() => {
    const source = rows;
    untrack(() => {
      pageIndex = 0;
      const region = listRef?.closest<HTMLElement>("[data-modal-scroll-region]");
      if (source.length > 0 && region) region.scrollTop = 0;
    });
  });

  function changePage(direction: -1 | 1): void {
    if (loading || failed) return;
    pageIndex = Math.max(0, Math.min(page.index + direction, page.count - 1));
    const region = listRef?.closest<HTMLElement>("[data-modal-scroll-region]");
    if (region) region.scrollTop = 0;
  }

  function selectRow(row: HistoryEventDisplayRow): void {
    if (loading || failed || !rows.includes(row)) return;
    onselect(row.event.entryId);
  }
</script>

<ModalShell
  title={t(lang, "historyEvents.title")}
  description={t(lang, "historyEvents.desc")}
  size="large"
  scrollable
  closeOnEscape
  {onclose}
>
  {#snippet children()}
    {#if loading}
      <p class="settings-note" role="status">{t(lang, "historyEvents.loading")}</p>
    {:else if failed}
      <p class="settings-note warn" role="status">{t(lang, "historyEvents.failed")}</p>
    {:else if rows.length === 0}
      <p class="settings-note" role="status">{t(lang, "historyEvents.empty")}</p>
    {:else}
      <p class="settings-note" role="status">
        {t(lang, "historyEvents.count", { count: rows.length })}
      </p>
      <div bind:this={listRef} class="events">
        {#each dayGroups as group (group.key)}
          <div class="day-label">{group.day}</div>
          <ul class="event-list">
            {#each group.rows as row (eventKey(row))}
              {@const labels = eventLabels(row.event, lang)}
              <li>
                <button
                  type="button"
                  class="event-row"
                  onclick={() => selectRow(row)}
                  title={t(lang, "hibp.locateEntry")}
                >
                  <time
                    datetime={row.event.time}
                    title={formatLocalDateTime(row.event.time, dateLocale)}
                  >
                    {timeOfDay(row.event.time)}
                  </time>
                  <span class="entry-icon" aria-hidden="true">
                    {#if row.iconUrl}
                      <img src={row.iconUrl} alt="" draggable="false" />
                    {:else}
                      <AppIcon name={keepassIconName(row.entry.icon)} size={16} />
                    {/if}
                  </span>
                  <span class="entry-info">
                    <strong title={row.entry.title}>{row.entry.title}</strong>
                    {#if row.entry.username}<span title={row.entry.username}
                        >{row.entry.username}</span
                      >{/if}
                    <span title={row.groupName}>{row.groupName}</span>
                  </span>
                  <span class="changes">
                    {#each labels as label, index (index)}
                      <span class="change" title={label}>{label}</span>
                    {/each}
                  </span>
                </button>
              </li>
            {/each}
          </ul>
        {/each}
      </div>
    {/if}
  {/snippet}
  {#snippet actions()}
    {#if !loading && !failed && page.count > 1}
      <nav class="pagination" aria-label={t(lang, "historyEvents.pages")}>
        <Button disabled={page.index === 0} onclick={() => changePage(-1)}>
          {t(lang, "historyEvents.previousPage")}
        </Button>
        <span class="settings-note" role="status">
          {t(lang, "historyEvents.pageRange", {
            first: page.first,
            last: page.last,
            total: page.total,
          })}
        </span>
        <Button disabled={page.index === page.count - 1} onclick={() => changePage(1)}>
          {t(lang, "historyEvents.nextPage")}
        </Button>
      </nav>
    {/if}
    <Button variant="primary" onclick={onclose}>{t(lang, "common.close")}</Button>
  {/snippet}
</ModalShell>

<style>
  .events {
    min-width: 0;
  }

  .day-label {
    margin: 10px 0 4px;
    color: var(--text-muted);
    font-size: var(--font-size-tiny, 10px);
  }

  .event-list {
    margin: 0;
    padding: 0;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-control-radius, 6px);
    list-style: none;
  }

  .event-list li + li {
    border-top: 1px solid var(--border-subtle);
  }

  .event-row {
    display: grid;
    grid-template-columns: auto 16px minmax(0, 1fr);
    align-items: start;
    gap: 4px 6px;
    width: 100%;
    min-width: 0;
    padding: 6px 8px;
    border: 0;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-primary);
    background: transparent;
    text-align: left;
    cursor: pointer;
  }

  .event-row:hover {
    background: var(--hover-bg);
  }

  time {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .entry-icon {
    display: flex;
    width: 16px;
    height: 16px;
  }

  .entry-icon img {
    width: 16px;
    height: 16px;
    object-fit: contain;
  }

  .entry-info {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: 2px;
    color: var(--text-muted);
    font-size: var(--font-size-tiny, 10px);
  }

  .entry-info strong,
  .entry-info > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .entry-info strong {
    color: var(--text-primary);
    font-size: var(--font-size-secondary, 11px);
    font-weight: 560;
  }

  .changes {
    display: flex;
    grid-column: 3;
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
    .changes {
      grid-column: 1 / -1;
    }
  }
</style>
