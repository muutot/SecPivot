<script lang="ts">
  import type { Snippet } from "svelte";
  import type { MenuAccessKey } from "$lib/utils/menu-access-keys";

  /** Viewport-menu item template (`.menu-item` from viewport-menu-shared).
   *  Owns the base row style; callers supply leading icons/checks via the
   *  `leading` snippet and per-variant styling stays with the caller. */
  interface Props {
    label: string;
    role?: "menuitem" | "menuitemcheckbox";
    checked?: boolean;
    destructive?: boolean;
    disabled?: boolean;
    title?: string;
    submenuId?: string;
    expanded?: boolean;
    /** Separate mnemonic metadata; literal label text is never decoded. */
    accessKey?: MenuAccessKey;
    onclick?: () => void;
    /** Leading slot (icon / check mark). */
    leading?: Snippet;
    /** Trailing slot (chevron / shortcut hint). */
    trailing?: Snippet;
    /** Optional nested content (cascade submenu). */
    children?: Snippet;
  }

  let {
    label,
    role = "menuitem",
    checked = false,
    destructive = false,
    disabled = false,
    title = undefined,
    submenuId,
    expanded,
    accessKey,
    onclick,
    leading,
    trailing,
    children,
  }: Props = $props();

  const mnemonic = $derived(
    !disabled &&
      accessKey &&
      Number.isInteger(accessKey.index) &&
      accessKey.index >= 0 &&
      accessKey.index < label.length &&
      /^[a-z0-9]$/.test(accessKey.key) &&
      label[accessKey.index].toLowerCase() === accessKey.key
      ? accessKey
      : undefined,
  );
</script>

<button
  type="button"
  class="item"
  class:checked
  class:destructive
  {role}
  aria-checked={role === "menuitemcheckbox" ? checked : undefined}
  aria-haspopup={submenuId ? "menu" : undefined}
  aria-controls={submenuId && expanded ? submenuId : undefined}
  aria-expanded={submenuId ? expanded : undefined}
  aria-keyshortcuts={mnemonic ? `Alt+${mnemonic.key}` : undefined}
  data-menu-access-key={mnemonic?.key}
  tabindex="-1"
  {disabled}
  {title}
  {onclick}
>
  {#if leading}<span class="leading">{@render leading()}</span>{/if}
  <span class="label"
    >{#if mnemonic}{label.slice(0, mnemonic.index)}<u>{label[mnemonic.index]}</u>{label.slice(
        mnemonic.index + 1,
      )}{:else}{label}{/if}</span
  >
  {#if trailing}<span class="trailing">{@render trailing()}</span>{/if}
</button>
{#if children}{@render children()}{/if}

<style>
  .item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
    text-align: left;
    cursor: pointer;
    transition: background 80ms ease;
  }

  .item:hover:not(:disabled) {
    background: var(--hover-bg);
    color: var(--text-primary);
  }

  .item:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .item.destructive {
    color: var(--danger-color);
  }

  .item.destructive:hover:not(:disabled) {
    background: color-mix(in srgb, var(--danger-color) 12%, transparent);
    color: var(--danger-color);
  }

  .leading {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    flex-shrink: 0;
  }

  .trailing {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  :global(.viewport-menu--column-config) .leading {
    width: 14px;
    color: var(--text-faint);
    opacity: 0;
  }

  :global(.viewport-menu--column-config) .item.checked .leading {
    opacity: 1;
    color: var(--selection-color);
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
