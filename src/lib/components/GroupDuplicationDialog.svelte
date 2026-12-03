<script lang="ts">
  import type { EntryDuplicationSettings } from "$lib/types/settings";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import EntryDuplicationOptions from "$lib/components/EntryDuplicationOptions.svelte";

  interface Props {
    name: string;
    count: number;
    onconfirm: (options: EntryDuplicationSettings) => void;
    onclose: () => void;
  }
  let { name, count, onconfirm, onclose }: Props = $props();
  // Each opening owns an independent draft; Cancel does not change preferences.
  let options = $state({ ...$appSettings.database.duplication });
  const lang = $derived($appSettings.general.language);
</script>

<ModalShell
  title={t(lang, "groupDuplication.title", { name })}
  description={t(lang, "groupDuplication.desc", { count })}
  size="small"
  scrollable
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="copy" size={20} />{/snippet}
  <EntryDuplicationOptions value={options} onchange={(value) => (options = value)} />
  {#snippet actions()}
    <Button onclick={onclose}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" onclick={() => onconfirm({ ...options })}>
      {t(lang, "groupDuplication.confirm")}
    </Button>
  {/snippet}
</ModalShell>
