<script lang="ts">
  import AppIcon from "$lib/components/AppIcon.svelte";
  import { keepassIconName } from "$lib/utils/keepass-icons";

  interface Props {
    index?: number;
    imageUrl?: string;
    size?: 12 | 16;
  }

  let { index, imageUrl, size = 12 }: Props = $props();
  let failedImageUrl = $state<string | undefined>();
  let imageElement = $state<HTMLImageElement | undefined>();
  const previewUrl = $derived(imageUrl && imageUrl !== failedImageUrl ? imageUrl : undefined);

  function rejectImage(event: Event, source: string): void {
    if (imageUrl !== source || event.currentTarget !== imageElement) return;
    failedImageUrl = source;
  }
</script>

<span class="history-icon" class:large={size === 16} aria-hidden="true">
  {#if previewUrl}
    {@const source = previewUrl}
    {#key source}
      <img
        bind:this={imageElement}
        src={source}
        width={size}
        height={size}
        alt=""
        draggable="false"
        onerror={(event) => rejectImage(event, source)}
      />
    {/key}
  {:else}
    <AppIcon name={keepassIconName(index)} size={size} />
  {/if}
</span>

<style>
  .history-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: 0 0 12px;
    width: 12px;
    height: 12px;
  }

  .history-icon img {
    display: block;
    width: 100%;
    height: 100%;
    flex-shrink: 0;
    object-fit: contain;
  }

  .history-icon.large {
    flex-basis: 16px;
    width: 16px;
    height: 16px;
  }
</style>
