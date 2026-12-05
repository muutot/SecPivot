<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Select from "$lib/components/Select.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";

  interface Props {
    onconfirm: (decodeXmlEntities: boolean) => void;
    onclose: () => void;
  }

  let { onconfirm, onclose }: Props = $props();
  let format = $state<"literal" | "legacy">("literal");
  const lang = $derived($appSettings.general.language);
  const options = $derived([
    { value: "literal" as const, label: t(lang, "io.lastpassCsvPreserve") },
    { value: "legacy" as const, label: t(lang, "io.lastpassCsvDecode") },
  ]);
</script>

<ModalShell
  title={t(lang, "io.lastpassCsvSettingsTitle")}
  description={t(lang, "io.lastpassCsvSettingsHint")}
  size="small"
  scrollable
  showClose
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="file" size={19} />{/snippet}
  <div class="source-format">
    <div class="source-format-field">
      <span>{t(lang, "io.lastpassCsvCharacters")}</span>
      <Select
        value={format}
        {options}
        className="lastpass-csv-select"
        ariaLabel={t(lang, "io.lastpassCsvCharacters")}
        onchange={(value) => (format = value)}
      />
    </div>
    <p>{t(lang, "io.lastpassCsvDecodeHint")}</p>
  </div>
  {#snippet actions()}
    <Button onclick={onclose}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" onclick={() => onconfirm(format === "legacy")}
      >{t(lang, "io.lastpassCsvConfirmImport")}</Button
    >
  {/snippet}
</ModalShell>

<style>
  .source-format {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }

  .source-format-field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .source-format-field :global(.lastpass-csv-select) {
    width: 100%;
    min-width: 0;
  }

  span,
  p {
    font-size: var(--font-size-secondary, 11px);
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
    color: var(--text-muted);
    line-height: 1.5;
  }
</style>
