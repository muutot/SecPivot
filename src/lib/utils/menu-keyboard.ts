const ITEM_SELECTOR = 'button[role="menuitem"], button[role="menuitemcheckbox"]';

/** Only this menu level participates; an expanded cascade owns its own rows. */
export function menuItems(menu: HTMLElement): HTMLButtonElement[] {
  return Array.from(menu.querySelectorAll<HTMLButtonElement>(ITEM_SELECTOR)).filter(
    (item) => item.closest('[role="menu"]') === menu && !item.disabled,
  );
}

export function focusMenuItem(item: HTMLElement): void {
  item.focus({ preventScroll: true });
  item.scrollIntoView({ block: "nearest", inline: "nearest" });
}

/** Capture before page bubble shortcuts and release all listeners on unmount.
 * Tab restores the invocation point before the browser performs its normal
 * traversal. Outside clicks and newly focused dialogs retain their own focus. */
export function attachMenuKeyboard(
  root: HTMLElement,
  close: () => void,
  navigateSubmenu?: (event: KeyboardEvent) => boolean,
  activateItem?: (item: HTMLButtonElement) => boolean,
): () => void {
  const doc = root.ownerDocument;
  const invoker = doc.activeElement instanceof HTMLElement ? doc.activeElement : null;
  let restore = true;
  let restoringFocus = false;
  let closing = false;
  let prefix = "";
  let prefixUntil = 0;
  let prefixMenu: HTMLElement | null = null;

  function clearPrefix(): void {
    prefix = "";
    prefixUntil = 0;
    prefixMenu = null;
  }

  function accessKey(event: KeyboardEvent): boolean {
    if (!/^[A-Za-z0-9]$/.test(event.key) || event.getModifierState?.("AltGraph")) return false;
    const target = event.target as HTMLElement;
    const menu = target.closest<HTMLElement>('[role="menu"]');
    if (!menu) return false;
    const matches = menuItems(menu).filter(
      (row) => row.dataset?.menuAccessKey === event.key.toLowerCase(),
    );
    if (!matches.length) return false;
    clearPrefix();
    if (event.repeat) return true;
    const current = matches.indexOf(target.closest<HTMLButtonElement>(ITEM_SELECTOR)!);
    const row = matches[(current + 1) % matches.length];
    focusMenuItem(row);
    // Focus can synchronously change the menu or transfer ownership to a dialog.
    if (!row.isConnected || !root.contains(row) || doc.activeElement !== row || row.disabled)
      return true;
    // Ambiguous custom metadata cycles focus instead of executing an action.
    if (matches.length === 1 && !activateItem?.(row)) row.click();
    return true;
  }

  function typeahead(event: KeyboardEvent): boolean {
    const chars = Array.from(event.key);
    if (chars.length !== 1 || /[\p{C}\s]/u.test(event.key)) return false;
    const target = event.target as HTMLElement;
    const menu = target.closest<HTMLElement>('[role="menu"]');
    if (!menu) return false;
    const rows = menuItems(menu);
    if (!rows.length) return false;
    const now = performance.now();
    const letter = event.key.normalize("NFC").toLocaleLowerCase();
    const continuing = prefixMenu === menu && now < prefixUntil;
    prefix = continuing && prefix.length + letter.length <= 128 ? prefix + letter : letter;
    prefixUntil = now + 750;
    prefixMenu = menu;
    const repeated =
      prefix.length % letter.length === 0 &&
      prefix === letter.repeat(prefix.length / letter.length);
    const query = repeated ? letter : prefix;
    const current = rows.indexOf(target.closest<HTMLButtonElement>(ITEM_SELECTOR)!);
    const start = continuing && !repeated && current >= 0 ? current : (current + 1) % rows.length;
    for (let offset = 0; offset < rows.length; offset++) {
      const row = rows[(start + offset) % rows.length];
      const label = (row.querySelector<HTMLElement>(".label")?.textContent ?? row.textContent ?? "")
        .trimStart()
        .normalize("NFC")
        .toLocaleLowerCase();
      if (label.startsWith(query)) {
        focusMenuItem(row);
        break;
      }
    }
    // Even unmatched printable input belongs to this menu, not page shortcuts.
    return true;
  }

  function requestClose(): void {
    if (closing) return;
    clearPrefix();
    closing = true;
    close();
  }

  function restoreFocus(): void {
    if (
      restore &&
      invoker?.isConnected &&
      (root.contains(doc.activeElement) || doc.activeElement === doc.body)
    ) {
      restoringFocus = true;
      try {
        invoker.focus({ preventScroll: true });
      } finally {
        restoringFocus = false;
      }
    }
  }

  function keydown(event: KeyboardEvent): void {
    if (closing || event.defaultPrevented || !root.contains(event.target as Node)) return;
    if (event.key === "Tab") {
      event.stopPropagation();
      restoreFocus();
      requestClose();
      return;
    }
    if (event.ctrlKey || event.metaKey || event.isComposing) return;
    if (event.altKey) {
      if (accessKey(event)) {
        event.preventDefault();
        event.stopPropagation();
      }
      return;
    }
    if (navigateSubmenu?.(event)) {
      clearPrefix();
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      restoreFocus();
      requestClose();
      return;
    }
    if (event.key === "Enter" || event.key === " ") {
      clearPrefix();
      // Native buttons still activate; page bubble shortcuts cannot also run.
      event.stopPropagation();
      return;
    }
    if (typeahead(event)) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    if (!["ArrowDown", "ArrowUp", "Home", "End", "ArrowLeft", "ArrowRight"].includes(event.key))
      return;
    clearPrefix();
    event.preventDefault();
    event.stopPropagation();
    const target = event.target as HTMLElement;
    const menu = target.closest<HTMLElement>('[role="menu"]');
    if (!menu) return;
    const items = menuItems(menu);
    if (!items.length || event.key === "ArrowLeft" || event.key === "ArrowRight") return;
    const current = items.indexOf(target.closest<HTMLButtonElement>(ITEM_SELECTOR)!);
    const index =
      event.key === "Home"
        ? 0
        : event.key === "End"
          ? items.length - 1
          : event.key === "ArrowDown"
            ? (current + 1) % items.length
            : (current < 0 ? items.length - 1 : current - 1 + items.length) % items.length;
    focusMenuItem(items[index]);
  }

  function clickOutside(event: MouseEvent): void {
    if (root.contains(event.target as Node)) return;
    restore = false;
    requestClose();
  }

  function focusOutside(event: FocusEvent): void {
    if (restoringFocus) return;
    if (root.contains(event.target as Node)) {
      if (prefixMenu && (event.target as HTMLElement).closest('[role="menu"]') !== prefixMenu)
        clearPrefix();
      return;
    }
    restore = false;
    requestClose();
  }

  doc.addEventListener("keydown", keydown, true);
  doc.addEventListener("click", clickOutside);
  // Register after initial focus so no invocation-point event closes the menu.
  focusMenuItem(menuItems(root)[0] ?? root);
  doc.addEventListener("focusin", focusOutside);
  return () => {
    clearPrefix();
    doc.removeEventListener("keydown", keydown, true);
    doc.removeEventListener("click", clickOutside);
    doc.removeEventListener("focusin", focusOutside);
    restoreFocus();
  };
}
