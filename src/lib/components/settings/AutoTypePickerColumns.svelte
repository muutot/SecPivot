<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import {
    AUTOTYPE_PICKER_COLUMNS,
    normalizeAutoTypeCtxFlags,
  } from "$lib/utils/autotype-picker-columns";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import { t } from "$lib/i18n";

  const flags = $derived($appSettings.general.autoTypeCtxFlags);
  const lang = $derived($appSettings.general.language);
  function change(bit: number, checked: boolean): void {
    appSettings.updateGeneral(
      "autoTypeCtxFlags",
      normalizeAutoTypeCtxFlags(checked ? flags | bit : flags & ~bit),
    );
  }
</script>

<section class="setting-card">
  <div class="setting-heading">
    <span class="setting-icon"><AppIcon name="keyboard" size={17} /></span>
    <div>
      <strong>{t(lang, "autoType.pickerColumns")}</strong>
      <p>{t(lang, "autoType.pickerColumnsDesc")}</p>
    </div>
  </div>
  {#each AUTOTYPE_PICKER_COLUMNS as column (column.bit)}
    <div class="setting-row">
      <span class="settings-label">{t(lang, column.label)}</span>
      <Toggle
        checked={(flags & column.bit) !== 0}
        ariaLabel={t(lang, column.label)}
        onchange={(checked) => change(column.bit, checked)}
      />
    </div>
  {/each}
</section>
