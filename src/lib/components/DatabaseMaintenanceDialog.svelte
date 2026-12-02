<script lang="ts">
  import type { DatabaseMaintenanceKind } from "$lib/types/vault";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";

  interface Props {
    kind: DatabaseMaintenanceKind;
    phase: "confirm" | "result";
    count: number;
    busy: boolean;
    ready: boolean;
    error: string;
    historyDays?: number;
    onconfirm: (historyDays?: number) => void;
    onclose: () => void;
  }
  let {
    kind,
    phase,
    count,
    busy,
    ready,
    error,
    historyDays = 365,
    onconfirm,
    onclose,
  }: Props = $props();
  const lang = $derived($appSettings.general.language);
  let hideNextResults = $state(false);
  let daysDraft = $state("365");
  $effect(() => {
    daysDraft = String(historyDays);
  });
  const daysValid = $derived(/^\d{1,4}$/.test(daysDraft) && Number(daysDraft) <= 3650);
  function run(): void {
    if (busy || !ready || phase !== "confirm") return;
    if (kind === "oldHistory") {
      if (!daysValid) return;
      onconfirm(Number(daysDraft));
    } else onconfirm();
  }
  const kindKey = $derived(
    kind === "duplicateEntries"
      ? "maintenance.duplicateEntries"
      : kind === "emptyGroups"
        ? "maintenance.emptyGroups"
        : kind === "oldHistory"
          ? "maintenance.oldHistory"
          : kind === "repairTags"
            ? "maintenance.repairTags"
            : "maintenance.unusedIcons",
  );
  const confirmKey = $derived(
    kind === "duplicateEntries"
      ? "maintenance.duplicateEntriesConfirm"
      : kind === "emptyGroups"
        ? "maintenance.emptyGroupsConfirm"
        : kind === "oldHistory"
          ? "maintenance.oldHistoryConfirm"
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
    ? t(
        lang,
        kind === "repairTags"
          ? "maintenance.repairedTags"
          : kind === "oldHistory"
            ? "maintenance.oldHistoryRemoved"
            : "maintenance.deleted",
        { count, days: historyDays },
      )
    : t(lang, confirmKey)}
  size="small"
  scrollable
  prompt={phase === "confirm"}
  tone={phase === "confirm" ? "danger" : "default"}
  closeOnEscape={!busy || !ready}
  onclose={close}
>
  {#snippet icon()}<AppIcon name="database" size={17} />{/snippet}
  {#if kind === "oldHistory" && phase === "confirm"}
    <div class="setting-row">
      <span class="settings-label">{t(lang, "maintenance.historyDays")}</span>
      <TextField
        numeric
        type="number"
        size="control"
        min={0}
        max={3650}
        step={1}
        bind:value={daysDraft}
        invalid={!daysValid}
        disabled={busy || !ready}
        ariaLabel={t(lang, "maintenance.historyDays")}
      />
    </div>
    <p class="settings-note" class:warn={!daysValid}>
      {t(lang, daysValid ? "maintenance.historyDaysNote" : "maintenance.historyDaysInvalid")}
    </p>
  {/if}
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
      <Button
        variant="warning"
        disabled={busy || !ready || (kind === "oldHistory" && !daysValid)}
        onclick={run}>{t(lang, "maintenance.run")}</Button
      >
    {/if}
  {/snippet}
</ModalShell>
