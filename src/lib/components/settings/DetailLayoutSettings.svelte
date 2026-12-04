<script lang="ts">
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import RadioGroup from "$lib/components/templates/form/RadioGroup.svelte";

  interface Props {
    position: "right" | "bottom";
    onchange: (position: "right" | "bottom") => void;
  }

  let { position, onchange }: Props = $props();
  const lang = $derived($appSettings.general.language);
</script>

<section class="setting-card">
  <div class="setting-heading">
    <span class="setting-icon"><AppIcon name="sliders" size={17} /></span>
    <div><strong>{t(lang, "general.detailPanePosition")}</strong></div>
  </div>
  <RadioGroup
    value={position}
    ariaLabel={t(lang, "general.detailPanePosition")}
    options={[
      { value: "right", label: t(lang, "general.detailPaneRight") },
      { value: "bottom", label: t(lang, "general.detailPaneBottom") },
    ]}
    {onchange}
  />
</section>
