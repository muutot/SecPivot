<script lang="ts">
  import type { VaultGroup } from "$lib/types/vault";
  import { buildEntryCounts } from "$lib/utils/tree";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import { keepassGroupIconName } from "$lib/utils/keepass-icons";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";

  interface Props {
    groups: VaultGroup[];
    value: string;
    /** Database-owned image URLs from the same source as groups. */
    customIcons?: Readonly<Record<string, string>>;
    onchange: (uuid: string) => void;
  }

  let { groups, value, onchange, customIcons = {} }: Props = $props();

  let open = $state(false);
  /** The group currently being browsed (the one whose children are listed). */
  let browseUuid = $state<string | null>(null);
  let pickerEl = $state<HTMLDivElement>();

  const root = $derived(groups[0] ?? null);

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);
  const counts = $derived(root ? buildEntryCounts(root) : new Map<string, number>());

  /** Path from root to the browsed/committed group (top-down). */
  const chain = $derived.by(() => {
    const path: VaultGroup[] = [];
    if (!root) return path;
    const targetUuid = browseUuid ?? value;
    const walked = new Set<string>();
    function walk(group: VaultGroup, target: string): boolean {
      if (walked.has(group.uuid)) return false;
      walked.add(group.uuid);
      if (group.uuid === target) {
        path.unshift(group);
        return true;
      }
      for (const child of group.children) {
        if (walk(child, target)) {
          path.unshift(group);
          return true;
        }
      }
      return false;
    }
    walk(root, targetUuid);
    if (path.length === 0 && root) path.push(root);
    return path;
  });

  const current = $derived(chain[chain.length - 1] ?? null);

  /** Commit group as the picker value. Passing explicitly keeps the prop-decoupled. */
  function commit(uuid: string): void {
    onchange(uuid);
    open = false;
    browseUuid = null;
  }

  function close(): void {
    open = false;
    browseUuid = null;
  }

  function handleKeydown(e: KeyboardEvent): void {
    if (!open || e.defaultPrevented || !pickerEl?.contains(e.target as Node)) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
      pickerEl.querySelector<HTMLButtonElement>(".picker-trigger")?.focus({ preventScroll: true });
    } else if (e.key === "Enter") {
      e.stopPropagation();
      // Native button activation owns browsing, breadcrumb navigation and confirmation.
      if ((e.target as HTMLElement).closest("button")) return;
      e.preventDefault();
      if (current) commit(current.uuid);
    }
  }

  function handleClickOutside(e: MouseEvent): void {
    if (open && pickerEl && !pickerEl.contains(e.target as Node)) {
      close();
    }
  }

  function toggle(): void {
    if (open) {
      close();
    } else {
      browseUuid = null;
      open = true;
    }
  }

  function customIconOf(group: VaultGroup): string | undefined {
    const id = group.customIcon;
    if (!id || !Object.hasOwn(customIcons, id)) return undefined;
    const image = customIcons[id];
    return typeof image === "string" && image.length > 0 ? image : undefined;
  }

  function iconOf(group: VaultGroup) {
    return keepassGroupIconName(group.icon);
  }
</script>

<svelte:window onclick={handleClickOutside} />

<div class="group-picker" bind:this={pickerEl}>
  <button
    type="button"
    class="picker-trigger"
    aria-haspopup="listbox"
    aria-expanded={open}
    onclick={toggle}
    onkeydown={handleKeydown}
  >
    <span class="trigger-value" title={chain.map((g) => g.name).join(" / ")}>
      {chain.map((g) => g.name).join(" / ") || "—"}
    </span>
    <AppIcon name="chevron-down" size={13} />
  </button>

  {#if open && current}
    <div
      class="picker-panel"
      role="listbox"
      aria-label={t(lang, "grouppicker.label")}
      tabindex="-1"
      onkeydown={handleKeydown}
    >
      <!-- Breadcrumb: click to browse upward; the last crumb is the browsed group. -->
      <div class="crumb-current">
        {#each chain as crumb, i (crumb.uuid)}
          {#if i > 0}
            <span class="crumb-sep">/</span>
          {/if}
          {#if i < chain.length - 1}
            <button
              type="button"
              class="crumb-link"
              onclick={(e) => {
                e.stopPropagation();
                browseUuid = crumb.uuid;
              }}
            >
              {crumb.name}
            </button>
          {:else}
            {@const image = customIconOf(current)}
            <span class="crumb-label">
              {#if image}
                <img
                  class="picker-icon-img"
                  src={image}
                  width="13"
                  height="13"
                  alt=""
                  draggable="false"
                />
              {:else}
                <AppIcon name={iconOf(current)} size={13} />
              {/if}
              <span class="crumb-name">{crumb.name}</span>
            </span>
          {/if}
        {/each}
        <span class="crumb-count">{counts.get(current.uuid) ?? 0}</span>
      </div>

      <div class="crumb-divider"></div>

      <!-- Child groups: a click only browses into the children, never commits. -->
      {#if current.children.length === 0}
        <div class="picker-empty">{t(lang, "grouppicker.empty")}</div>
      {:else}
        {#each current.children as child (child.uuid)}
          {@const image = customIconOf(child)}
          <button
            type="button"
            class="picker-row"
            role="option"
            aria-selected={child.uuid === value}
            onclick={(e) => {
              if (e.detail > 1) {
                commit(child.uuid);
              } else {
                e.stopPropagation();
                browseUuid = child.uuid;
              }
            }}
          >
            {#if image}
              <img
                class="picker-icon-img"
                src={image}
                width="14"
                height="14"
                alt=""
                draggable="false"
              />
            {:else}
              <AppIcon name={iconOf(child)} size={14} />
            {/if}
            <span class="row-name">{child.name}</span>
            <span class="row-count">{counts.get(child.uuid) ?? 0}</span>
            {#if child.children.length > 0}
              <AppIcon name="chevron-right" size={11} />
            {/if}
          </button>
        {/each}
      {/if}

      <div class="crumb-divider"></div>

      <!-- Explicit commit: whole row acts as the confirm target // anything else stays browse-only. -->
      <button type="button" class="picker-confirm" onclick={() => commit(current.uuid)}>
        <AppIcon name="check" size={13} />
        <span>{t(lang, "common.confirm")}</span>
      </button>
    </div>
  {/if}
</div>

<style>
  .group-picker {
    position: relative;
  }

  .picker-icon-img {
    flex-shrink: 0;
    object-fit: contain;
  }

  .picker-trigger {
    display: flex;
    align-items: center;
    gap: 8px;
    justify-content: space-between;
    width: 100%;
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-primary);
    background: var(--input-bg);
    font-size: 12px;
    cursor: pointer;
    transition:
      border-color 100ms ease,
      background 100ms ease;
  }

  .picker-trigger:hover,
  .picker-trigger:focus-visible {
    border-color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 10%, var(--input-bg));
    outline: none;
  }

  .trigger-value {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .picker-panel {
    position: absolute;
    z-index: 30;
    top: calc(100% + 4px);
    left: 0;
    right: 0;
    max-height: 250px;
    padding: 4px;
    overflow-y: auto;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--surface-bg);
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .crumb-current {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    width: 100%;
    padding: 6px 10px;
    color: var(--text-primary);
  }

  .crumb-current .crumb-link {
    border: 0;
    padding: 0;
    background: none;
    color: var(--text-secondary);
    font-size: inherit;
    cursor: pointer;
  }

  .crumb-current .crumb-link:hover {
    color: var(--text-primary);
  }

  .crumb-label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    overflow: hidden;
  }

  .crumb-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 160px;
  }

  .crumb-sep {
    color: var(--text-faint);
  }

  .crumb-count,
  .row-count {
    flex: 0 0 auto;
    color: var(--text-faint);
    font-size: 10px;
  }

  .crumb-divider {
    height: 1px;
    margin: 4px 6px;
    background: var(--border-color);
  }

  .picker-row,
  .picker-confirm {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 10px;
    border: 1px solid transparent;
    border-radius: 4px;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
    text-align: left;
    background: transparent;
    cursor: pointer;
  }

  .picker-row:hover {
    background: var(--hover-bg);
    color: var(--text-primary);
  }

  .row-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .picker-confirm {
    border-color: color-mix(in srgb, var(--selection-color) 40%, transparent);
    color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .picker-confirm:hover {
    color: var(--text-primary);
    background: color-mix(in srgb, var(--selection-color) 22%, var(--hover-bg));
  }

  .picker-empty {
    padding: 12px;
    color: var(--text-faint);
    font-size: 11px;
    text-align: center;
  }
</style>
