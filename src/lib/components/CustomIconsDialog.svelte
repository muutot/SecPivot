<script lang="ts">
  import { untrack } from "svelte";
  import { appSettings, isMobile } from "$lib/services/settings";
  import type { CustomIconCatalog } from "$lib/types/vault";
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

  function toggle(uuid: string): void {
    if (!canSelect) return;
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
    const buttons = Array.from(
      source.parentElement?.querySelectorAll<HTMLButtonElement>(".icon-row") ?? [],
    );
    const index = buttons.indexOf(source as HTMLButtonElement);
    let next: number;
    switch (event.key) {
      case "ArrowDown":
        next = (index + 1) % buttons.length;
        break;
      case "ArrowUp":
        next = (index + buttons.length - 1) % buttons.length;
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
    event.preventDefault();
    buttons[next]?.focus();
  }
</script>

<ModalShell
  title={t(
    lang,
    deletion ? "customIcons.deleteTitle" : rename ? "customIcons.rename" : "customIcons.title",
  )}
  description={t(lang, "customIcons.description")}
  size="medium"
  scrollable
  tone={deletion ? "danger" : "default"}
  closeOnEscape={!busy}
  onclose={close}
>
  {#snippet icon()}<AppIcon name="grid" size={18} />{/snippet}
  {#if loading}<p class="settings-note" role="status">{t(lang, "customIcons.loading")}</p>{/if}
  {#if busy}<p class="settings-note" role="status">{t(lang, "customIcons.processing")}</p>{/if}
  {#if error}<Feedback message={error} inline />{/if}
  {#if !loading && unavailable > 0}
    <p class="settings-note warn">
      {t(lang, "customIcons.previewUnavailable", { count: unavailable })}
    </p>
  {/if}
  {#if readOnly}<p class="settings-note warn">{t(lang, "customIcons.readOnly")}</p>{/if}
  {#if deletion}
    <p class="settings-label">
      {t(lang, "customIcons.deleteQuestion", { count: deleting.length })}
    </p>
    <p class="settings-note">{t(lang, "customIcons.deleteReferences", references)}</p>
    <p class="settings-note warn">{t(lang, "customIcons.deleteHint")}</p>
    <ul class="confirm-list">
      {#each deleting as row (row.uuid)}<li>{row.name || row.uuid}</li>{/each}
    </ul>
  {:else if rename}
    <div class="settings-row icon-field-row">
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
    <div class="settings-row icon-field-row">
      <label class="settings-label" for="custom-icon-search">{t(lang, "customIcons.find")}</label>
      <TextField
        id="custom-icon-search"
        ariaLabel={t(lang, "customIcons.find")}
        bind:value={query}
        maxlength={4096}
        disabled={busy || loading}
        size="control"
      />
    </div>
    <div class="icon-actions">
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
      <span class="settings-note">{t(lang, "customIcons.selected", { count: chosen.length })}</span>
    </div>
    <div class="icon-list" role="group" aria-label={t(lang, "customIcons.title")}>
      {#each rows as row (row.uuid)}
        {@const url = previews.get(row.uuid.toLowerCase())}
        <button
          class="icon-row"
          class:selected={selected.includes(row.uuid)}
          type="button"
          role="checkbox"
          aria-checked={selected.includes(row.uuid)}
          disabled={!canSelect}
          aria-label={t(lang, "customIcons.rowLabel", {
            name: row.name || row.uuid,
            current: row.currentReferences,
            history: row.historicalReferences,
            groups: row.groupReferences,
          })}
          title={`${row.uuid}\n${row.lastModificationTime ?? ""}`}
          onclick={() => toggle(row.uuid)}
          onkeydown={moveFocus}
        >
          <AppIcon name={selected.includes(row.uuid) ? "check" : "plus"} size={14} />
          {#if url}<img src={url} alt="" draggable="false" />{:else}<AppIcon
              name="grid"
              size={16}
            />{/if}
          <span class="icon-info"
            ><strong>{row.name || t(lang, "customIcons.unnamed")}</strong>
            <span class="icon-id">{row.uuid}</span>
            <span
              >{t(lang, "customIcons.references", {
                current: row.currentReferences,
                history: row.historicalReferences,
                groups: row.groupReferences,
              })}</span
            >
          </span>
        </button>
      {/each}
    </div>
    {#if catalog && !loading && !rows.length}<p class="settings-note">
        {t(lang, "customIcons.empty")}
      </p>{/if}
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
      <div class="icon-actions">
        <Button disabled={busy} onclick={close}>{t(lang, "common.close")}</Button>
        <Button disabled={busy || loading} onclick={onreload}
          >{t(lang, "customIcons.refresh")}</Button
        >
        <Button disabled={!canEdit || !catalog || catalog.icons.length >= 512} onclick={beginImport}
          >{t(lang, "customIcons.import")}</Button
        >
        <Button disabled={!canExport} onclick={beginExport}>{t(lang, "customIcons.export")}</Button>
        <Button disabled={!canEdit || chosen.length !== 1} onclick={beginRename}
          >{t(lang, "customIcons.rename")}</Button
        >
        <Button variant="danger" disabled={!canEdit || !chosen.length} onclick={beginDelete}
          >{t(lang, "common.delete")}</Button
        >
      </div>
    {/if}
  {/snippet}
</ModalShell>

<style>
  .icon-field-row {
    grid-template-columns: max-content minmax(0, 1fr);
    align-items: center;
  }
  .icon-field-row > .settings-label {
    margin: 0;
  }
  .icon-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 6px 0;
  }
  .icon-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .icon-row {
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
  .icon-row:hover:not(:disabled) {
    color: var(--text-primary);
    background: var(--hover-bg);
  }
  .icon-row.selected {
    border-color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 12%, var(--input-bg));
  }
  .icon-row:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .icon-row img {
    width: 16px;
    height: 16px;
    object-fit: contain;
    flex-shrink: 0;
  }
  .icon-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .icon-info strong {
    color: var(--text-primary);
    font-weight: 500;
  }
  .icon-id {
    font-family: var(--font-mono);
  }
  .confirm-list {
    padding-left: 18px;
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }
</style>
