<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import DataEditorSettings from "$lib/components/settings/DataEditorSettings.svelte";
  let { onclose }: { onclose: () => void } = $props();
  const lang = $derived($appSettings.general.language);
</script>

<ModalShell
  title={t(lang, "attachment.textOptions")}
  description={t(lang, "settings.previewFontDesc")}
  size="small"
  scrollable
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="file" size={17} />{/snippet}
  <DataEditorSettings />
  {#snippet actions()}<Button onclick={onclose}>{t(lang, "common.close")}</Button>{/snippet}
</ModalShell>
