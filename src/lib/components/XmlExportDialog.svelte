<script lang="ts">
  import { untrack } from "svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Select from "$lib/components/Select.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import type { XmlExportScope } from "$lib/types/vault";

  interface Props {
    groupUuid: string | null;
    initialScope?: "all" | "group";
    selectedUuids: readonly string[];
    busy?: boolean;
    onconfirm: (scope: XmlExportScope) => void;
    onclose: () => void;
  }
  let {
    groupUuid,
    selectedUuids,
    initialScope = "all",
    busy = false,
    onconfirm,
    onclose,
  }: Props = $props();
  let scope = $state<"all" | "group" | "entries">(
    untrack(() => (initialScope === "group" && groupUuid ? "group" : "all")),
  );
  const lang = $derived($appSettings.general.language);
  const options = $derived([
    { value: "all" as const, label: t(lang, "exportScope.all") },
    ...(groupUuid ? [{ value: "group" as const, label: t(lang, "exportScope.group") }] : []),
    ...(selectedUuids.length > 0 && selectedUuids.length <= 4096
      ? [
          {
            value: "entries" as const,
            label: t(lang, "exportScope.entries", { count: selectedUuids.length }),
          },
        ]
      : []),
  ]);
  function confirm(): void {
    if (busy) return;
    if (scope === "group" && groupUuid) onconfirm({ kind: "group", uuid: groupUuid });
    else if (scope === "entries" && selectedUuids.length > 0 && selectedUuids.length <= 4096)
      onconfirm({ kind: "entries", uuids: [...selectedUuids] });
    else if (scope === "all") onconfirm({ kind: "all" });
  }
</script>

<ModalShell
  title={t(lang, "menu.exportXml")}
  description={t(lang, "page.exportXmlConfirm")}
  size="medium"
  scrollable
  closeOnEscape={!busy}
  {onclose}
>
  <div class="export-options">
    <label>
      <span>{t(lang, "exportScope.label")}</span>
      <Select
        value={scope}
        {options}
        ariaLabel={t(lang, "exportScope.label")}
        disabled={busy}
        onchange={(value) => (scope = value)}
      />
    </label>
    <SettingToggleCard
      icon="folder"
      label={t(lang, "database.exportParentGroups")}
      description={t(lang, "database.exportParentGroupsDesc")}
      checked={$appSettings.database.exportParentGroups}
      disabled={busy || scope === "all"}
      onchange={(checked) => appSettings.updateDatabase("exportParentGroups", checked)}
    />
    {#if selectedUuids.length > 4096}
      <Feedback inline message={t(lang, "exportScope.selectionLimit")} />
    {/if}
  </div>
  {#snippet actions()}
    <Button disabled={busy} onclick={onclose}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" disabled={busy} onclick={confirm}>{t(lang, "page.export")}</Button>
  {/snippet}
</ModalShell>

<style>
  .export-options {
    display: grid;
    gap: 8px;
    min-width: 0;
  }
  label {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  span {
    font-size: var(--font-size-secondary, 11px);
    color: var(--text-secondary);
  }
</style>
