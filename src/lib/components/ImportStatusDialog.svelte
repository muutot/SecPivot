<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import type { ImportStatusPhase } from "$lib/services/io";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import { t } from "$lib/i18n";

  let { phase }: { phase: ImportStatusPhase } = $props();
  const lang = $derived($appSettings.general.language);
</script>

<ModalShell
  size="small"
  scrollable
  title={t(lang, "io.importStatusTitle")}
  description={t(lang, "io.importStatusDescription")}
>
  {#snippet icon()}<AppIcon name="file" size={19} />{/snippet}
  <p class="settings-note" role="status" aria-live="polite" aria-atomic="true">
    {t(lang, `io.importPhase.${phase}`)}
  </p>
</ModalShell>
