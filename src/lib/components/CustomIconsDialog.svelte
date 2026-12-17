<script lang="ts">
  import { untrack } from "svelte";
  import { appSettings, isMobile } from "$lib/services/settings";
  import type { CustomIconCatalog, CustomIconCatalogRow } from "$lib/types/vault";
  import { buildEntryCustomIconChoices } from "$lib/utils/entry-quick-edit";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";

  interface Props {
    catalog: CustomIconCatalog | null;
    customIcons: Record<string, string> | null;
    loading: boolean;
    busy: boolean;
    readOnly: boolean;
    error: string;
    unavailable?: number;
    selectUuid?: string | null;
    onreload: () => void;
    onrename: (source: CustomIconCatalog, uuid: string, name: string) => void;
    ondelete: (source: CustomIconCatalog, uuids: string[]) => void;
    onimport: (source: CustomIconCatalog) => void;
    onexport: (source: CustomIconCatalog, uuids: string[]) => void;
    onclose: () => void;
  }
  let {
    catalog,
    customIcons,
    loading,
    busy,
    readOnly,
    error,
    unavailable = 0,
    selectUuid = null,
    onreload,
    onrename,
    ondelete,
    onimport,
    onexport,
    onclose,
  }: Props = $props();
  const lang = $derived($appSettings.general.language);
  let query = $state("");
  let selected = $state.raw<string[]>([]);
  let focusedUuid = $state.raw<string | null>(null);
  let rename = $state.raw<{ source: CustomIconCatalog; uuid: string } | null>(null);
  let deletion = $state.raw<{ source: CustomIconCatalog; uuids: string[] } | null>(null);
  let name = $state("");
  let observed: CustomIconCatalog | null = null;
  let appliedSelection: string | null = null;
  $effect(() => {
    const source = catalog;
    const requested = selectUuid;
    if (source === observed && (!requested || requested === appliedSelection)) return;
    observed = source;
    untrack(() => {
      const ids = new Set(source?.icons.map((row) => row.uuid) ?? []);
      if (requested && requested !== appliedSelection && ids.has(requested)) {
        selected = [requested];
        appliedSelection = requested;
        query = "";
        focusedUuid = requested;
      } else selected = selected.filter((uuid) => ids.has(uuid));
      rename = null;
      deletion = null;
    });
  });
  const previews = $derived.by(() => {
    const icons = buildEntryCustomIconChoices(customIcons);
    return new Map((icons ?? []).map((icon) => [icon.uuid.toLowerCase(), icon.url]));
  });
  const orderedIcons = $derived.by(() => {
    const collator = new Intl.Collator(lang, { numeric: true, sensitivity: "base" });
    return [...(catalog?.icons ?? [])].sort((left, right) => {
      const a = left.name ?? "",
        b = right.name ?? "";
      return (
        (!a && b ? -1 : a && !b ? 1 : collator.compare(a, b)) || left.uuid.localeCompare(right.uuid)
      );
    });
  });
  const rows = $derived.by(() => {
    const needle = query.toLocaleLowerCase(lang);
    return orderedIcons.filter(
      (row) =>
        !needle ||
        (row.name ?? "").toLocaleLowerCase(lang).includes(needle) ||
        row.uuid.toLowerCase().includes(needle),
    );
  });
  const focusedRow = $derived(rows.find((row) => row.uuid === focusedUuid) ?? rows[0] ?? null);
  const chosen = $derived(orderedIcons.filter((row) => selected.includes(row.uuid)));
  const deleting = $derived(
    deletion?.source === catalog
      ? (catalog?.icons.filter((row) => deletion?.uuids.includes(row.uuid)) ?? [])
      : [],
  );
  const references = $derived(
    deleting.reduce(
      (sum, row) => ({
        current: sum.current + row.currentReferences,
        history: sum.history + row.historicalReferences,
        groups: sum.groups + row.groupReferences,
      }),
      { current: 0, history: 0, groups: 0 },
    ),
  );
  const canSelect = $derived(!!catalog && !busy && !loading);
  const canEdit = $derived(canSelect && !readOnly);
  const canExport = $derived(
    canSelect && chosen.length > 0 && (!isMobile() || chosen.length === 1),
  );
  const validName = $derived(
    !name.includes("\0") && new TextEncoder().encode(name).byteLength <= 4096,
  );
  const hasAlerts = $derived(
    loading || busy || !!error || (!loading && unavailable > 0) || readOnly,
  );

  function rowTitle(row: CustomIconCatalogRow): string {
    return [
      row.name || t(lang, "customIcons.unnamed"),
      row.uuid,
      row.lastModificationTime ?? "",
      t(lang, "customIcons.references", {
        current: row.currentReferences,
        history: row.historicalReferences,
        groups: row.groupReferences,
      }),
    ]
      .filter(Boolean)
      .join("\n");
  }

  function toggle(uuid: string): void {
    if (!canSelect) return;
    focusedUuid = uuid;
    selected = selected.includes(uuid)
      ? selected.filter((value) => value !== uuid)
      : [...selected, uuid];
  }
  function beginRename(): void {
    if (!canEdit || !catalog || chosen.length !== 1) return;
    rename = { source: catalog, uuid: chosen[0].uuid };
    name = chosen[0].name ?? "";
  }
  function beginImport(): void {
    if (canEdit && catalog && catalog.icons.length < 512) onimport(catalog);
  }
  function beginExport(): void {
    if (canExport && catalog)
      onexport(
        catalog,
        chosen.map((row) => row.uuid),
      );
  }
  function submitRename(): void {
    const draft = rename;
    if (canEdit && validName && draft && draft.source === catalog)
      onrename(draft.source, draft.uuid, name);
  }
  function beginDelete(): void {
    if (canEdit && catalog && chosen.length)
      deletion = { source: catalog, uuids: chosen.map((row) => row.uuid) };
  }
  function submitDelete(): void {
    const draft = deletion;
    if (canEdit && draft && draft.source === catalog && deleting.length === draft.uuids.length)
      ondelete(draft.source, [...draft.uuids]);
  }
  function close(): void {
    if (busy) return;
    if (rename || deletion) {
      rename = null;
      deletion = null;
    } else onclose();
  }
  function moveFocus(event: KeyboardEvent): void {
    if (
      event.defaultPrevented ||
      event.isComposing ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey
    )
      return;
    const source = event.currentTarget as HTMLElement;
    const grid = source.closest<HTMLElement>(".icon-grid");
    if (!grid) return;
    const buttons = Array.from(grid.querySelectorAll<HTMLButtonElement>(".icon-tile"));
    const index = buttons.indexOf(source as HTMLButtonElement);
    if (index < 0 || buttons.length === 0) return;
    const columns = Math.max(
      1,
      getComputedStyle(grid).gridTemplateColumns.split(/\s+/).filter(Boolean).length,
    );
    let next: number;
    switch (event.key) {
      case "ArrowRight":
        next = (index + 1) % buttons.length;
        break;
      case "ArrowLeft":
        next = (index + buttons.length - 1) % buttons.length;
        break;
      case "ArrowDown":
        next = Math.min(index + columns, buttons.length - 1);
        break;
      case "ArrowUp":
        next = Math.max(index - columns, 0);
        break;
      case "Home":
        next = 0;
        break;
      case "End":
        next = buttons.length - 1;
        break;
      default:
        return;
    }
    const target = buttons[next];
    if (!target) return;
    event.preventDefault();
    focusedUuid = rows[next]?.uuid ?? null;
    target.focus();
  }
</script>

<ModalShell
  title={t(
    lang,
    deletion ? "customIcons.deleteTitle" : rename ? "customIcons.rename" : "customIcons.title",
  )}
  description={deletion || rename ? undefined : t(lang, "customIcons.description")}
  size="large"
  scrollable
  showClose={!busy}
  tone={deletion ? "danger" : "default"}
  closeOnEscape={!busy}
  onclose={close}
>
  {#snippet icon()}<AppIcon name="grid" size={18} />{/snippet}
  {#if hasAlerts}
    <div class="icon-alerts">
      {#if loading}<p class="settings-note" role="status">{t(lang, "customIcons.loading")}</p>{/if}
      {#if busy}<p class="settings-note" role="status">{t(lang, "customIcons.processing")}</p>{/if}
      {#if error}<Feedback message={error} inline />{/if}
      {#if !loading && unavailable > 0}
        <p class="settings-note warn">
          {t(lang, "customIcons.previewUnavailable", { count: unavailable })}
        </p>
      {/if}
      {#if readOnly}<p class="settings-note warn">{t(lang, "customIcons.readOnly")}</p>{/if}
    </div>
  {/if}
  {#if deletion}
    <p class="settings-label confirm-lead">
      {t(lang, "customIcons.deleteQuestion", { count: deleting.length })}
    </p>
    <p class="settings-note">{t(lang, "customIcons.deleteReferences", references)}</p>
    <p class="settings-note warn">{t(lang, "customIcons.deleteHint")}</p>
    <ul class="confirm-list">
      {#each deleting as row (row.uuid)}<li>{row.name || row.uuid}</li>{/each}
    </ul>
  {:else if rename}
    <div class="icon-form">
      <label class="settings-label" for="custom-icon-name">{t(lang, "customIcons.name")}</label>
      <TextField
        id="custom-icon-name"
        ariaLabel={t(lang, "customIcons.name")}
        bind:value={name}
        disabled={!canEdit}
        maxlength={4096}
        invalid={!validName}
        size="control"
        autofocus
        onkeydown={(event) => {
          if (event.key === "Enter" && !event.isComposing) {
            event.preventDefault();
            submitRename();
          }
        }}
      />
    </div>
    <p class="settings-note">{t(lang, "customIcons.renameHint")}</p>
    {#if !validName}<p class="settings-note warn" role="alert">
        {t(lang, "customIcons.nameInvalid")}
      </p>{/if}
  {:else}
    <TextField
      id="custom-icon-search"
      ariaLabel={t(lang, "customIcons.find")}
      placeholder={t(lang, "customIcons.find")}
      bind:value={query}
      maxlength={4096}
      spellcheck={false}
      autocomplete="off"
      disabled={busy || loading}
      size="control"
      oninput={() => {
        focusedUuid = null;
      }}
    />
    <div class="icon-toolbar">
      <div class="icon-toolbar__group">
        <Button
          variant="action"
          disabled={!canSelect || !rows.length}
          onclick={() => {
            if (canSelect) selected = [...new Set([...selected, ...rows.map((row) => row.uuid)])];
          }}
        >
          {t(lang, "customIcons.selectVisible")}
        </Button>
        <Button
          variant="action"
          disabled={!canSelect || !selected.length}
          onclick={() => {
            if (canSelect) selected = [];
          }}
        >
          {t(lang, "customIcons.clearSelection")}
        </Button>
        <span class="icon-count" role="status"
          >{t(lang, "customIcons.selected", { count: chosen.length })}</span
        >
      </div>
      <div class="icon-toolbar__group">
        <Button variant="action" disabled={busy || loading} onclick={onreload}
          >{t(lang, "customIcons.refresh")}</Button
        >
        <Button
          variant="action"
          disabled={!canEdit || !catalog || catalog.icons.length >= 512}
          onclick={beginImport}>{t(lang, "customIcons.import")}</Button
        >
      </div>
    </div>
    {#if rows.length}
      <div class="icon-grid" role="group" aria-label={t(lang, "customIcons.title")}>
        {#each rows as row (row.uuid)}
          {@const url = previews.get(row.uuid.toLowerCase())}
          {@const isSelected = selected.includes(row.uuid)}
          {@const totalReferences =
            row.currentReferences + row.historicalReferences + row.groupReferences}
          <button
            class="icon-tile"
            class:selected={isSelected}
            type="button"
            role="checkbox"
            aria-checked={isSelected}
            disabled={!canSelect}
            tabindex={row === focusedRow ? 0 : -1}
            aria-label={t(lang, "customIcons.rowLabel", {
              name: row.name || row.uuid,
              current: row.currentReferences,
              history: row.historicalReferences,
              groups: row.groupReferences,
            })}
            title={rowTitle(row)}
            onfocus={() => {
              if (canSelect) focusedUuid = row.uuid;
            }}
            onclick={() => toggle(row.uuid)}
            onkeydown={moveFocus}
          >
            <span class="icon-preview" aria-hidden="true">
              {#if url}<img src={url} alt="" draggable="false" />{:else}<AppIcon
                  name="grid"
                  size={22}
                />{/if}
            </span>
            <span class="icon-check" aria-hidden="true"><AppIcon name="check" size={11} /></span>
            <span class="icon-name">{row.name || t(lang, "customIcons.unnamed")}</span>
            <span class="icon-refs"
              >{t(lang, "customIcons.referenceSummary", { count: totalReferences })}</span
            >
          </button>
        {/each}
      </div>
    {:else if catalog && !loading}
      <p class="settings-note icon-empty" role="status">{t(lang, "customIcons.empty")}</p>
    {/if}
    <p class="settings-note">{t(lang, "customIcons.fileHint")}</p>
    {#if isMobile() && chosen.length > 1}<p class="settings-note">
        {t(lang, "customIcons.mobileExport")}
      </p>{/if}
  {/if}
  {#snippet actions()}
    {#if deletion}
      <Button disabled={busy} onclick={close}>{t(lang, "common.cancel")}</Button>
      <Button
        variant="danger"
        disabled={!canEdit || !deleting.length}
        {busy}
        onclick={submitDelete}
      >
        {t(lang, "common.delete")}
      </Button>
    {:else if rename}
      <Button disabled={busy} onclick={close}>{t(lang, "common.cancel")}</Button>
      <Button variant="primary" disabled={!canEdit || !validName} {busy} onclick={submitRename}
        >{t(lang, "common.save")}</Button
      >
    {:else}
      <div class="icon-footer">
        <div class="icon-footer__selection">
          <Button variant="plain" disabled={!canExport} onclick={beginExport}
            >{t(lang, "customIcons.export")}</Button
          >
          <Button variant="plain" disabled={!canEdit || chosen.length !== 1} onclick={beginRename}
            >{t(lang, "customIcons.rename")}</Button
          >
          <Button variant="danger" disabled={!canEdit || !chosen.length} onclick={beginDelete}
            >{t(lang, "common.delete")}</Button
          >
        </div>
        <Button variant="plain" disabled={busy} onclick={close}>{t(lang, "common.close")}</Button>
      </div>
    {/if}
  {/snippet}
</ModalShell>

<style>
  .icon-alerts {
    display: grid;
    gap: 6px;
    margin-bottom: 8px;
  }
  .icon-alerts .settings-note,
  .icon-alerts :global(.feedback.inline) {
    margin: 0;
  }
  .confirm-lead {
    margin: 0;
  }
  .confirm-list {
    max-height: 180px;
    margin: 8px 0 0;
    padding-left: 18px;
    overflow: auto;
    color: var(--text-secondary);
    overflow-wrap: anywhere;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }
  .icon-form .settings-label {
    margin: 0 0 5px;
  }
  .icon-toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 8px;
    margin-top: 8px;
  }
  .icon-toolbar__group {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .icon-count {
    color: var(--text-faint);
    font-size: var(--settings-note-size, var(--font-size-tiny, 10px));
    font-variant-numeric: tabular-nums;
    line-height: 1.4;
    white-space: nowrap;
  }
  .icon-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 72px), 1fr));
    align-content: start;
    gap: 6px;
    max-height: min(440px, 52vh);
    margin: 8px -4px 0;
    padding: 4px;
    overflow-y: auto;
    scroll-padding-block: 4px;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
    min-width: 0;
  }
  .icon-tile {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-width: 0;
    padding: 9px 5px 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }
  .icon-tile:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--hover-bg);
  }
  .icon-tile.selected {
    border-color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 12%, var(--input-bg));
  }
  .icon-tile:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .icon-preview {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    flex: 0 0 auto;
    color: var(--text-faint);
  }
  .icon-tile.selected .icon-preview {
    color: var(--selection-color);
  }
  .icon-preview img {
    width: 32px;
    height: 32px;
    object-fit: contain;
  }
  .icon-check {
    position: absolute;
    top: 4px;
    right: 4px;
    display: none;
    align-items: center;
    justify-content: center;
    width: 16px;
    height: 16px;
    border: 1px solid var(--selection-color);
    border-radius: 50%;
    color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 14%, var(--card-bg));
  }
  .icon-tile.selected .icon-check {
    display: inline-flex;
  }
  .icon-name {
    display: -webkit-box;
    width: 100%;
    overflow: hidden;
    color: var(--text-primary);
    font-size: var(--font-size-secondary, 11px);
    font-weight: 500;
    line-height: 1.3;
    text-align: center;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    line-clamp: 2;
    -webkit-line-clamp: 2;
  }
  .icon-refs {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
    line-height: 1.2;
  }
  .icon-empty {
    margin-top: 10px;
    padding: 16px 12px;
    border: 1px dashed var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    text-align: center;
  }
  .icon-footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    width: 100%;
  }
  .icon-footer__selection {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    min-width: 0;
    margin-right: auto;
  }
  @media (max-width: 520px), (max-height: 760px) {
    .icon-grid {
      max-height: none;
      margin: 8px 0 0;
      padding: 0;
      overflow: visible;
    }
  }
  @media (max-width: 520px) {
    .icon-toolbar {
      justify-content: flex-start;
    }
    .icon-toolbar__group {
      display: contents;
    }
  }
  @media (max-width: 340px) {
    .icon-footer,
    .icon-footer__selection {
      gap: 6px;
    }
  }
</style>
