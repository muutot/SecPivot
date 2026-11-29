<script lang="ts">
  import type { EntryDuplicationSettings } from "$lib/types/settings";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";

  interface Props {
    value: EntryDuplicationSettings;
    disabled?: boolean;
    onchange: (value: EntryDuplicationSettings) => void;
  }
  let { value, disabled = false, onchange }: Props = $props();
  const lang = $derived($appSettings.general.language);
  const keys = ["extendTitle", "createFieldReferences", "copyHistory"] as const;
</script>

<div class="duplication-options">
  {#each keys as key}
    <div class="option-row">
      <div class="option-text">
        <strong>{t(lang, `duplication.${key}`)}</strong>
        <p>{t(lang, `duplication.${key}Desc`)}</p>
      </div>
      <Toggle
        checked={value[key]}
        {disabled}
        ariaLabel={t(lang, `duplication.${key}`)}
        onchange={(checked) => onchange({ ...value, [key]: checked })}
      />
    </div>
  {/each}
</div>

<style>
  .duplication-options {
    min-width: 0;
  }
  .option-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 0;
    border-bottom: 1px solid var(--border-subtle);
  }
  .option-row:last-child {
    border-bottom: 0;
  }
  .option-text {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    font-size: var(--font-size-secondary, 11px);
  }
  strong {
    color: var(--text-secondary);
    font-weight: 500;
  }
  p {
    margin: 4px 0 0;
    color: var(--text-muted);
    line-height: 1.5;
  }
</style>
