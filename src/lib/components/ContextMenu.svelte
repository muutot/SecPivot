<script lang="ts">
  import { liquidGlass } from "$lib/utils/liquid-glass";
  import { tick, untrack } from "svelte";
  import type { IconName } from "$lib/components/AppIcon.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import ViewportMenuShell from "$lib/components/ViewportMenuShell.svelte";
  import MenuItem from "$lib/components/templates/menu/MenuItem.svelte";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import { focusMenuItem, menuItems } from "$lib/utils/menu-keyboard";
  import { assignMenuAccessKeys } from "$lib/utils/menu-access-keys";

  export interface ContextMenuItem {
    id: string;
    label: string;
    icon: IconName;
    destructive?: boolean;
    disabled?: boolean;
    /** Defined for a checkable menu item, including its unchecked state. */
    checked?: boolean;
    /** Noninteractive separator before this row, omitted for the first row. */
    separatorBefore?: boolean;
    /** Cascade child list; a parent item toggles its submenu instead of
     *  dispatching an action. */
    children?: ContextMenuItem[];
  }

  interface Props {
    x: number;
    y: number;
    items: ContextMenuItem[];
    onclose: () => void;
    onaction: (id: string) => void;
  }

  let { x, y, items, onclose, onaction }: Props = $props();

  /** One expanded index path; sibling branches cannot remain open. */
  let openSubmenu = $state.raw<number[]>([]);
  const menuId = $props.id();
  const maxDepth = 8;

  function levelAccessKeys(list: ContextMenuItem[], depth: number) {
    return assignMenuAccessKeys(
      list.map((item) => ({
        label: item.label,
        disabled: item.disabled || (depth >= maxDepth && Boolean(item.children?.length)),
      })),
    );
  }

  $effect.pre(() => {
    // Retire old paths and return owned focus before source rows leave the DOM.
    items;
    untrack(() => {
      const sourceItems = items;
      const retiredPath: number[] = [];
      let submenu = document.activeElement?.closest<HTMLElement>(".submenu");
      if (submenu?.id.startsWith(`${menuId}-`)) {
        let ancestor = submenu.parentElement?.closest<HTMLElement>(".submenu");
        while (ancestor) {
          submenu = ancestor;
          ancestor = submenu.parentElement?.closest<HTMLElement>(".submenu");
        }
        const owner = submenu.parentElement?.querySelector<HTMLButtonElement>(
          'button[role^="menuitem"]',
        );
        const root = submenu.closest<HTMLElement>(".viewport-menu");
        const survives = (row: HTMLButtonElement): boolean => {
          const id = row.parentElement?.dataset.submenuOwner;
          return !row.disabled && items.some((item) => item.id === id && !item.disabled);
        };
        const next =
          owner && survives(owner) ? owner : root && (menuItems(root).find(survives) ?? root);
        if (next) {
          focusMenuItem(next);
          if (root && document.activeElement === next) {
            void tick().then(() => {
              // Keyed row movement can drop the transferred focus to BODY.
              // Restore only this still-current transfer, never external focus.
              if (
                items !== sourceItems ||
                openSubmenu !== retiredPath ||
                !root.isConnected ||
                !next.isConnected ||
                !root.contains(next) ||
                document.activeElement !== document.body ||
                (next instanceof HTMLButtonElement && !survives(next))
              )
                return;
              focusMenuItem(next);
            });
          }
        }
      }
      openSubmenu = retiredPath;
    });
  });

  function expanded(path: number[]): boolean {
    return (
      path.length <= openSubmenu.length &&
      path.every((index, depth) => openSubmenu[depth] === index)
    );
  }

  function toggle(item: ContextMenuItem, path: number[]): void {
    if (itemAt(path) !== item || item.disabled) return;
    if (item.children?.length) {
      if (path.length >= maxDepth) return;
      openSubmenu = expanded(path) ? path.slice(0, -1) : path;
    } else dispatch(item.id);
  }

  function itemAt(path: number[]): ContextMenuItem | null {
    if (!path.length || path.length > maxDepth) return null;
    let list = items;
    let item: ContextMenuItem | undefined;
    for (let depth = 0; depth < path.length; depth++) {
      const index = path[depth];
      if (!Number.isSafeInteger(index) || index < 0) return null;
      item = list[index];
      if (!item || (depth < path.length - 1 && item.disabled)) return null;
      list = item.children ?? [];
    }
    return item ?? null;
  }

  function anchorItem(anchor: HTMLElement): { item: ContextMenuItem; path: number[] } | null {
    const encoded = anchor.dataset.submenuPath;
    if (!encoded || !/^\d+(?:-\d+)*$/.test(encoded)) return null;
    const path = encoded.split("-").map(Number);
    const item = itemAt(path);
    if (item?.id !== anchor.dataset.submenuOwner) return null;
    return item ? { item, path } : null;
  }

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);

  function close(): void {
    openSubmenu = [];
    onclose();
  }

  function dispatch(id: string): void {
    openSubmenu = [];
    onaction(id);
  }

  function pointerHover(event: PointerEvent, item: ContextMenuItem, path: number[]): void {
    if (event.type === "pointerenter") {
      // Preserve touch admission; layout can move a row under a stationary mouse.
      if (event.pointerType !== "touch") return;
    } else if (
      event.type !== "pointermove" ||
      event.pointerType === "touch" ||
      (event.target as Element).closest(".submenu-anchor") !== event.currentTarget
    )
      return;
    hoverItem(event, item, path);
  }

  function hoverItem(event: PointerEvent, item: ContextMenuItem, path: number[]): void {
    if (itemAt(path) !== item) return;
    const anchor = event.currentTarget as HTMLElement;
    const active = document.activeElement as HTMLElement | null;
    let oldSubmenu = active?.closest<HTMLElement>(".submenu");
    // Removing a keyboard-focused child must not strand focus on BODY when
    // the pointer opens a sibling or closes the cascade.
    if (
      oldSubmenu &&
      !anchor.contains(active) &&
      oldSubmenu.closest(".viewport-menu") === anchor.closest(".viewport-menu")
    ) {
      // Find the owner at this exact level before removing deeper descendants.
      const level = anchor.closest('[role="menu"]');
      while (oldSubmenu && oldSubmenu.parentElement?.closest('[role="menu"]') !== level)
        oldSubmenu = oldSubmenu.parentElement?.closest<HTMLElement>(".submenu") ?? null;
      const next = item.disabled ? oldSubmenu?.parentElement : anchor;
      const button = next?.querySelector<HTMLButtonElement>('button[role^="menuitem"]');
      if (button) focusMenuItem(button);
    }
    if (item.children?.length && !item.disabled && path.length < maxDepth) {
      if (!expanded(path)) openSubmenu = path;
    } else openSubmenu = path.slice(0, -1);
  }

  function navigateSubmenu(event: KeyboardEvent): boolean {
    const target = event.target as HTMLElement;
    const button = target.closest<HTMLButtonElement>('button[role^="menuitem"]');
    const anchor = button?.parentElement;
    const current = anchor ? anchorItem(anchor) : null;
    if (event.key === "ArrowLeft" || event.key === "Escape") {
      if (current && expanded(current.path)) {
        openSubmenu = current.path.slice(0, -1);
        focusMenuItem(button!);
        return true;
      }
      const owner = target.closest<HTMLElement>(".submenu")?.parentElement;
      const ownerItem = owner && anchorItem(owner);
      const parent = owner?.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]');
      if (!ownerItem || !parent) return false;
      openSubmenu = ownerItem.path.slice(0, -1);
      focusMenuItem(parent);
      return true;
    }
    if (!anchor || !button || button.disabled || !["ArrowRight", "Enter", " "].includes(event.key))
      return false;
    return enterSubmenu(button);
  }

  function enterSubmenu(button: HTMLButtonElement): boolean {
    const anchor = button.parentElement;
    const current = anchor ? anchorItem(anchor) : null;
    if (
      !anchor ||
      !current ||
      button.disabled ||
      current.item.disabled ||
      !current.item.children?.length ||
      current.path.length >= maxDepth
    )
      return false;
    const opened = current.path;
    const sourceItems = items;
    openSubmenu = opened;
    void tick().then(() => {
      // A close, Tab, outside focus or unmount must defeat delayed child focus.
      const latest = anchorItem(anchor);
      if (
        !button.isConnected ||
        button.disabled ||
        items !== sourceItems ||
        openSubmenu !== opened ||
        document.activeElement !== button ||
        !latest ||
        latest.item.disabled ||
        latest.item !== current.item ||
        latest.path.length !== opened.length ||
        !latest.path.every((index, depth) => index === opened[depth])
      )
        return;
      const submenu = Array.from(anchor.children).find(
        (child) => child.getAttribute("role") === "menu",
      ) as HTMLElement | undefined;
      if (submenu) focusMenuItem(menuItems(submenu)[0] ?? submenu);
    });
    return true;
  }

  /** Fixed positioning keeps cascades outside the scrollable parent surface.
   *  Reposition on parent scroll and viewport/content resize. */
  function submenuFlip(node: HTMLDivElement): { destroy(): void } {
    const flip = (): void => {
      const anchor = node.parentElement?.getBoundingClientRect();
      if (!anchor) return;
      const rect = node.getBoundingClientRect();
      const preferredX =
        anchor.right + 4 + rect.width <= window.innerWidth - 8
          ? anchor.right + 4
          : anchor.left - rect.width - 4;
      node.style.left = `${Math.min(Math.max(8, preferredX), Math.max(8, window.innerWidth - rect.width - 8))}px`;
      node.style.top = `${Math.min(Math.max(8, anchor.top - 4), Math.max(8, window.innerHeight - rect.height - 8))}px`;
    };
    flip();
    const ro = new ResizeObserver(flip);
    ro.observe(node);
    window.addEventListener("resize", flip);
    window.addEventListener("scroll", flip, true);
    return {
      destroy() {
        ro.disconnect();
        window.removeEventListener("resize", flip);
        window.removeEventListener("scroll", flip, true);
      },
    };
  }
</script>

{#snippet rows(list: ContextMenuItem[], ancestors: number[])}
  {@const accessKeys = levelAccessKeys(list, ancestors.length + 1)}
  {#each list as item, index (item.id)}
    {#if item.separatorBefore && index > 0}
      <div class="submenu-divider" role="separator"></div>
    {/if}
    {@const path = [...ancestors, index]}
    {@const hasChildren = Boolean(item.children?.length) && path.length < maxDepth}
    {@const isExpanded = hasChildren && expanded(path)}
    {@const submenuId = `${menuId}-${path.join("-")}`}
    <div
      class="submenu-anchor"
      role="none"
      data-submenu-owner={item.id}
      data-submenu-path={path.join("-")}
      onpointerenter={(event) => pointerHover(event, item, path)}
      onpointermove={(event) => pointerHover(event, item, path)}
      onfocusin={(event) => {
        if ((event.target as HTMLElement).parentElement === event.currentTarget && !expanded(path))
          openSubmenu = path.slice(0, -1);
      }}
    >
      <MenuItem
        label={item.label}
        accessKey={accessKeys[index]}
        role={item.checked === undefined ? "menuitem" : "menuitemcheckbox"}
        checked={item.checked ?? false}
        destructive={item.destructive}
        disabled={item.disabled || (Boolean(item.children?.length) && path.length >= maxDepth)}
        submenuId={hasChildren ? submenuId : undefined}
        expanded={isExpanded}
        onclick={() => toggle(item, path)}
      >
        {#snippet leading()}<AppIcon name={item.icon} size={15} />{/snippet}
        {#if hasChildren}
          {#snippet trailing()}
            <span class="submenu-chevron" class:open={isExpanded}>
              <AppIcon name="chevron-right" size={12} />
            </span>
          {/snippet}
        {/if}
      </MenuItem>
      {#if hasChildren && isExpanded}
        <div
          id={submenuId}
          class="submenu"
          role="menu"
          aria-label={item.label}
          tabindex="-1"
          use:submenuFlip
          use:liquidGlass
        >
          <div class="submenu-content">
            {@render rows(item.children ?? [], path)}
          </div>
        </div>
      {/if}
    </div>
  {/each}
{/snippet}

<ViewportMenuShell
  {x}
  {y}
  onclose={close}
  ariaLabel={t(lang, "menu.contextMenu")}
  {navigateSubmenu}
  activateItem={enterSubmenu}
>
  {#snippet children()}{@render rows(items, [])}{/snippet}
</ViewportMenuShell>

<style>
  .submenu-anchor {
    position: relative;
  }

  .submenu-divider {
    margin: 4px 0;
    border-top: 1px solid var(--border-color);
  }

  .submenu {
    position: fixed;
    z-index: 9999;
    width: max-content;
    min-width: min(190px, calc(100vw - 16px));
    max-width: calc(100vw - 16px);
    max-height: calc(100dvh - 16px);
    padding: 0;
    border: 1px solid var(--glass-surface-border, var(--border-color));
    border-radius: var(--settings-control-radius, 6px);
    background: var(--glass-menu-base, var(--surface-bg));
    box-shadow: var(--glass-surface-shadow, 0 8px 32px rgba(0, 0, 0, 0.5));
  }

  /* Optics must not make fixed descendants relative to a scrollable cascade. */
  .submenu::before {
    content: var(--glass-menu-decoration, none);
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    pointer-events: none;
    background: var(--glass-surface-fill, var(--surface-bg));
    backdrop-filter: var(--liquid-refraction-filter, var(--glass-filter, none));
  }

  .submenu-content {
    max-height: calc(100dvh - 18px);
    overflow: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
    padding: 4px;
  }

  .submenu-chevron {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 14px;
    flex-shrink: 0;
    color: var(--text-faint);
    transition: transform 100ms ease;
  }

  .submenu-chevron.open {
    transform: rotate(90deg);
  }
</style>
