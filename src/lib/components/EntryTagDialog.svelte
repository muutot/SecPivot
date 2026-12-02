<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import { parseNewEntryTags } from "$lib/utils/entry-tag-menu";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";

  interface Props {
    count: number;
    onconfirm: (tags: string[]) => void;
    onclose: () => void;
  }
  let { count, onconfirm, onclose }: Props = $props();
  let value = $state("");
  const lang = $derived($appSettings.general.language);
  const tags = $derived(parseNewEntryTags(value));
  function accept(): void {
    if (tags) onconfirm([...tags]);
  }
</script>

<ModalShell
  title={t(lang, "entryTags.title")}
  description={t(lang, "entryTags.desc", { count })}
  size="small"
  scrollable
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="filter" size={18} />{/snippet}
  <div class="settings-row">
    <label class="settings-label" for="entry-new-tags">{t(lang, "entryTags.name")}</label>
    <TextField
      id="entry-new-tags"
      ariaLabel={t(lang, "entryTags.name")}
      bind:value
      maxlength={4096}
      autofocus
      invalid={!!value && tags === null}
      onkeydown={(event) => {
        if (event.key === "Enter" && !event.isComposing) {
          event.preventDefault();
          accept();
        }
      }}
    />
  </div>
  {#if value && tags === null}
    <p class="settings-note warn" role="alert">{t(lang, "entryTags.invalid")}</p>
  {/if}
  {#snippet actions()}
    <Button onclick={onclose}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" disabled={tags === null} onclick={accept}>
      {t(lang, "entryTags.confirm")}
    </Button>
  {/snippet}
</ModalShell>
