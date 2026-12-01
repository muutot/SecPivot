<script lang="ts">
  import type { DatabaseMaintenanceKind } from "$lib/types/vault";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";

  interface Props {
    kind: DatabaseMaintenanceKind;
    phase: "confirm" | "result";
    count: number;
    busy: boolean;
    ready: boolean;
    error: string;
    onconfirm: () => void;
    onclose: () => void;
  }
  let { kind, phase, count, busy, ready, error, onconfirm, onclose }: Props = $props();
  const lang = $derived($appSettings.general.language);
  let hideNextResults = $state(false);
  const kindKey = $derived(
    kind === "duplicateEntries"
      ? "maintenance.duplicateEntries"
      : kind === "emptyGroups"
        ? "maintenance.emptyGroups"
        : kind === "repairTags"
          ? "maintenance.repairTags"
          : "maintenance.unusedIcons",
  );
  const confirmKey = $derived(
    kind === "duplicateEntries"
      ? "maintenance.duplicateEntriesConfirm"
      : kind === "emptyGroups"
        ? "maintenance.emptyGroupsConfirm"
        : kind === "repairTags"
          ? "maintenance.repairTagsConfirm"
          : "maintenance.unusedIconsConfirm",
  );
  function close(): void {
    if (busy && ready) return;
    if (phase === "result" && hideNextResults) {
      appSettings.updateGeneral("showDbMaintenanceResultsDialog", false);
    }
    onclose();
  }
</script>

<ModalShell
  title={phase === "result" ? t(lang, "maintenance.resultTitle") : t(lang, kindKey)}
  description={phase === "result"
    ? t(lang, kind === "repairTags" ? "maintenance.repairedTags" : "maintenance.deleted", { count })
    : t(lang, confirmKey)}
  size="small"
  scrollable
  prompt={phase === "confirm"}
  tone={phase === "confirm" ? "danger" : "default"}
  closeOnEscape={!busy || !ready}
  onclose={close}
>
  {#snippet icon()}<AppIcon name="database" size={17} />{/snippet}
  {#if error}<Feedback inline message={error} />{/if}
  {#if busy}<p role="status" aria-live="polite">
      {t(lang, ready ? "maintenance.working" : "maintenance.preparing")}
    </p>{/if}
  {#if phase === "result"}
    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "maintenance.hideNextResults")}
      description={t(lang, "maintenance.hideNextResultsDesc")}
      checked={hideNextResults}
      onchange={(value) => (hideNextResults = value)}
    />
  {/if}
  {#snippet actions()}
    <Button disabled={busy && ready} onclick={close}
      >{t(lang, phase === "result" ? "common.close" : "common.cancel")}</Button
    >
    {#if phase === "confirm"}
      <Button variant="warning" disabled={busy || !ready} onclick={onconfirm}
        >{t(lang, "maintenance.run")}</Button
      >
    {/if}
  {/snippet}
</ModalShell>
