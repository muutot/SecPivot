<script lang="ts">
  import { untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import { parseEntryColorDraft } from "$lib/utils/entry-quick-edit";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";

  interface Props {
    count: number;
    initialColor?: string;
    onconfirm: (color: string | null) => void;
    onclose: () => void;
  }
  let { count, initialColor = "", onconfirm, onclose }: Props = $props();
  let value = $state(untrack(() => initialColor));
  const lang = $derived($appSettings.general.language);
  const color = $derived(parseEntryColorDraft(value));
  const picker = $derived(typeof color === "string" ? color : "#000000");
  function accept(): void {
    if (color !== undefined) onconfirm(color);
  }
</script>

<ModalShell
  title={t(lang, "entryQuickEdit.colorTitle")}
  description={t(lang, "entryQuickEdit.colorDesc", { count })}
  size="small"
  scrollable
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="palette" size={18} />{/snippet}
  <div class="settings-row">
    <label class="settings-label" for="entry-color-picker"
      >{t(lang, "entryQuickEdit.colorPicker")}</label
    >
    <TextField
      id="entry-color-picker"
      ariaLabel={t(lang, "entryQuickEdit.colorPicker")}
      type="color"
      size="control"
      value={picker}
      oninput={(event) => (value = event.currentTarget.value.toUpperCase())}
    />
  </div>
  <div class="settings-row">
    <label class="settings-label" for="entry-color-hex">{t(lang, "entryQuickEdit.colorHex")}</label>
    <TextField
      id="entry-color-hex"
      ariaLabel={t(lang, "entryQuickEdit.colorHex")}
      bind:value
      maxlength={7}
      size="control"
      mono
      autofocus
      placeholder="#RRGGBB"
      invalid={color === undefined}
      onkeydown={(event) => {
        if (event.key === "Enter" && !event.isComposing) {
          event.preventDefault();
          accept();
        }
      }}
    />
  </div>
  <p class="settings-note">{t(lang, "entryQuickEdit.colorHint")}</p>
  {#if color === undefined}
    <p class="settings-note warn" role="alert">{t(lang, "entryQuickEdit.colorInvalid")}</p>
  {/if}
  {#snippet actions()}
    <Button onclick={onclose}>{t(lang, "common.cancel")}</Button>
    <Button onclick={() => (value = "")}>{t(lang, "entryQuickEdit.colorStandard")}</Button>
    <Button variant="primary" disabled={color === undefined} onclick={accept}>
      {t(lang, "entryQuickEdit.colorApply")}
    </Button>
  {/snippet}
</ModalShell>
