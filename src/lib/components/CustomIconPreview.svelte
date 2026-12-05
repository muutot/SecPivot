<script module lang="ts">
  /** Read only a nonempty own image value from the current icon directory. */
  export function ownCustomIconUrl(
    directory: Record<string, string> | null | undefined,
    uuid: string | null | undefined,
  ): string | undefined {
    if (!directory || !uuid || !Object.prototype.hasOwnProperty.call(directory, uuid))
      return undefined;
    const value = directory[uuid];
    return typeof value === "string" && value.length > 0 ? value : undefined;
  }
</script>

<script lang="ts">
  import AppIcon, { type IconName } from "$lib/components/AppIcon.svelte";

  interface Props {
    imageUrl?: string;
    fallback: IconName;
    size?: number;
    imageRadius?: number;
  }

  let { imageUrl, fallback, size = 16, imageRadius = 0 }: Props = $props();
  let failedImageUrl = $state<string | undefined>();
  let imageElement = $state<HTMLImageElement | undefined>();
  const previewUrl = $derived(
    typeof imageUrl === "string" && imageUrl.length > 0 && imageUrl !== failedImageUrl
      ? imageUrl
      : undefined,
  );

  function rejectImage(event: Event, source: string): void {
    if (imageUrl !== source || event.currentTarget !== imageElement) return;
    failedImageUrl = source;
  }
</script>

<span
  class="custom-icon-preview"
  style:width={`${size}px`}
  style:height={`${size}px`}
  aria-hidden="true"
>
  {#if previewUrl}
    {@const source = previewUrl}
    {#key source}
      <img
        bind:this={imageElement}
        src={source}
        width={size}
        height={size}
        style:border-radius={`${imageRadius}px`}
        alt=""
        draggable="false"
        onerror={(event) => rejectImage(event, source)}
      />
    {/key}
  {:else}
    <AppIcon name={fallback} {size} />
  {/if}
</span>

<style>
  .custom-icon-preview {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .custom-icon-preview img {
    display: block;
    width: 100%;
    height: 100%;
    flex-shrink: 0;
    object-fit: contain;
  }
</style>
