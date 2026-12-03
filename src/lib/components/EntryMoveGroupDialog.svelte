<script lang="ts">
  import { untrack } from "svelte";
  import type { Language } from "$lib/types/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Select from "$lib/components/Select.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  interface Props {
    groups: readonly { uuid: string; name: string; path: string }[];
    locale: Language;
    busy?: boolean;
    error?: string;
    onmove: (uuid: string) => void;
    onclose: () => void;
  }

  let { groups, locale, busy = false, error = "", onmove, onclose }: Props = $props();
  // Only admitted group metadata is captured; later publications cannot add
  // targets to this invocation or change the labels the user chose from.
  const initialGroups = untrack(() =>
    groups.map(({ uuid, name, path }) => ({ uuid, name, path })),
  );
  const fieldId = $props.id();
  let search = $state("");
  let selectedUuid = $state("");
  const admittedUuids = $derived(new Set(groups.map((group) => group.uuid)));
  const admittedGroups = $derived(initialGroups.filter((group) => admittedUuids.has(group.uuid)));
  const searchIndex = $derived(
    admittedGroups.map((group) => ({
      group,
      name: group.name.normalize("NFC").toLocaleLowerCase(locale),
      path: group.path.normalize("NFC").toLocaleLowerCase(locale),
    })),
  );
  const query = $derived(search.trim().normalize("NFC").toLocaleLowerCase(locale));
  const matches = $derived.by(() => {
    const displayed: typeof initialGroups = [];
    let count = 0;
    for (const item of searchIndex) {
      if (query && !item.name.includes(query) && !item.path.includes(query)) continue;
      count += 1;
      // Presentation only: every admitted target participates in search/counts.
      if (displayed.length < 100) displayed.push(item.group);
    }
    return { displayed, count };
  });
  const displayedGroups = $derived(matches.displayed);
  const options = $derived(
    displayedGroups.map((group) => ({ value: group.uuid, label: group.path || group.name })),
  );
  const selectedTarget = $derived(
    displayedGroups.find((group) => group.uuid === selectedUuid) ?? null,
  );

  function selectTarget(uuid: string): void {
    if (!busy && displayedGroups.some((group) => group.uuid === uuid)) selectedUuid = uuid;
  }

  function move(): void {
    if (busy || !selectedTarget || !admittedUuids.has(selectedTarget.uuid)) return;
    onmove(selectedTarget.uuid);
  }

  function close(): void {
    if (!busy) onclose();
  }
</script>

<ModalShell
  title={t(locale, "entryMoveGroup.title")}
  size="medium"
  scrollable
  closeOnEscape={!busy}
  onclose={close}
>
  {#snippet icon()}<AppIcon name="folder" size={18} />{/snippet}
  <div class="move-fields" aria-busy={busy}>
    <div class="move-field">
      <label class="settings-label" for={`${fieldId}-search`}
        >{t(locale, "entryMoveGroup.search")}</label
      >
      <TextField
        id={`${fieldId}-search`}
        ariaLabel={t(locale, "entryMoveGroup.search")}
        bind:value={search}
        size="control"
        autocomplete="off"
        spellcheck={false}
        disabled={busy}
        autofocus
      />
    </div>
    <div class="move-field">
      <label class="settings-label" for={`${fieldId}-target`}
        >{t(locale, "entryMoveGroup.target")}</label
      >
      <Select
        id={`${fieldId}-target`}
        value={selectedUuid}
        {options}
        ariaLabel={t(locale, "entryMoveGroup.target")}
        disabled={busy || options.length === 0}
        onchange={selectTarget}
      />
      {#if selectedTarget}
        <TextField
          ariaLabel={t(locale, "entryMoveGroup.target")}
          value={selectedTarget.path || selectedTarget.name}
          readonly
          multiline
          rows={2}
        />
      {/if}
    </div>
    {#if admittedGroups.length === 0}
      <p class="settings-note" role="status">{t(locale, "entryMoveGroup.noTargets")}</p>
    {:else if matches.count === 0}
      <p class="settings-note" role="status">{t(locale, "entryMoveGroup.noMatches")}</p>
    {/if}
    {#if matches.count > displayedGroups.length}
      <p class="settings-note" role="status">{t(locale, "entryMoveGroup.moreMatches")}</p>
    {/if}
    {#if error}<p class="settings-note warn" role="alert">{error}</p>{/if}
  </div>
  {#snippet actions()}
    <Button disabled={busy} onclick={close}>{t(locale, "common.cancel")}</Button>
    <Button variant="primary" {busy} disabled={busy || !selectedTarget} onclick={move}>
      {t(locale, "entryMoveGroup.move")}
    </Button>
  {/snippet}
</ModalShell>

<style>
  .move-fields {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .move-field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    min-width: 0;
  }

  .move-field > .settings-label,
  .move-fields > .settings-note {
    margin: 0;
  }
</style>
