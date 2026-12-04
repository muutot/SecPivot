//! Panel layout state machine for the main window: group/detail panel widths,
//! detail-panel visibility (with selection auto-open suppression), the mobile
//! navigation drawer, pointer-drag resizing, and persistence ordering.
//!
//! Extracted from `+page.svelte`: the two effects here have documented
//! ordering hazards (settings mirror vs. fresh drag widths) and are easier to
//! reason about as one owned unit. The page supplies read-back closures for
//! the pieces that live elsewhere (entry columns, selected entry).

import { get } from "svelte/store";
import { appSettings } from "$lib/services/settings";
import type { DetailPanePosition, EntryColumnState } from "$lib/types/settings";
import type { VaultEntry } from "$lib/types/vault";

export type PanelLayoutOptions = {
  /** Currently persisted entry columns. `saveLayout` writes them before
   *  `panelWidths` so the settings mirror cannot clobber freshly dragged
   *  column widths (see the ordering note in `saveLayout`). */
  entryColumns: () => EntryColumnState[];
  /** Width fallback for the URL column slot of `panelWidths.urlCol`. */
  urlColWidth: () => number;
  /** Selection whose change auto-opens the detail panel. */
  selectedEntry: () => VaultEntry | null;
  /** Monotonic version that bumps on every selection (even same uuid) to re-trigger auto-open after close. */
  selectionVersion?: () => number;
  /** Changing the visible workspace retires a gesture before it can save columns. */
  layoutOwner?: () => unknown;
};

export type PanelLayout = {
  groupWidth: number;
  detailWidth: number;
  detailHeight: number;
  readonly detailPosition: DetailPanePosition;
  mainContentElement: HTMLElement | null;
  readonly detailSeparatorValue: number;
  readonly detailSeparatorMin: number;
  readonly detailSeparatorMax: number;
  detailVisible: boolean;
  mobileNavOpen: boolean;
  /** Suppress the next selection-driven auto-open (right-click menus). */
  suppressNextAutoOpen: () => void;
  startDetailResize: (event: PointerEvent) => void;
  startGroupResize: (event: PointerEvent) => void;
  handleDetailResizeKey: (event: KeyboardEvent) => void;
  saveLayout: () => void;
};

export function usePanelLayout(options: PanelLayoutOptions): PanelLayout {
  let groupWidth = $state(get(appSettings).general.panelWidths.group);
  let detailWidth = $state(get(appSettings).general.panelWidths.detail);
  let detailHeight = $state(get(appSettings).general.detailPaneHeight);
  let detailPosition = $state(get(appSettings).general.detailPanePosition);
  let mainContentElement = $state<HTMLElement | null>(null);
  let contentWidth = $state(0);
  let contentHeight = $state(0);
  let detailVisible = $state(false);
  let showDetailOnSelect = $state(get(appSettings).general.showDetailOnSelect ?? true);
  /** Set before a selection change that must not auto-open the detail panel
   *  (right-click context menu). Consumed by the effect below. Deliberately
   *  non-reactive: the effect must not track it and re-run when it resets. */
  let suppressDetailAutoOpen = false;
  /** Whether the group tree drawer is open on narrow/mobile layouts. */
  let mobileNavOpen = $state(false);
  // Derive identity separately so equal-UUID snapshots do not invalidate the
  // auto-open effect through the selected entry object's reactive getter.
  const selectedUuid = $derived(options.selectedEntry()?.uuid ?? null);
  type Gesture = {
    pointerId: number;
    position: DetailPanePosition;
    owner: unknown;
    detail: boolean;
    cancel: () => void;
  };
  let gesture: Gesture | null = null;
  let savedLayout = {
    group: groupWidth,
    detail: detailWidth,
    height: detailHeight,
    position: detailPosition,
  };

  $effect(() => {
    // Subscribing (instead of one untracked get()) keeps external settings
    // edits applying immediately, mirroring the previous page-local behavior.
    const unsubscribe = appSettings.subscribe((s) => {
      // Unrelated settings writes must not replace a live drag with stale saved
      // dimensions. An actual external layout edit retires the draft instead.
      const previous = savedLayout;
      const next = {
        group: s.general.panelWidths.group,
        detail: s.general.panelWidths.detail,
        height: s.general.detailPaneHeight,
        position: s.general.detailPanePosition,
      };
      if (
        gesture &&
        (next.group !== previous.group ||
          next.detail !== previous.detail ||
          next.height !== previous.height ||
          next.position !== previous.position)
      )
        gesture.cancel();
      savedLayout = next;
      if (!gesture) {
        groupWidth = next.group;
        detailWidth = next.detail;
        detailHeight = next.height;
      }
      detailPosition = next.position;
      showDetailOnSelect = s.general.showDetailOnSelect ?? true;
    });
    return unsubscribe;
  });

  $effect(() => {
    const element = mainContentElement;
    if (!element) return;
    let lastWidth = -1;
    let lastHeight = -1;
    const measure = (): void => {
      const rect = element.getBoundingClientRect();
      const width = Math.max(0, Math.floor(rect.width));
      const height = Math.max(0, Math.floor(rect.height));
      if (width !== lastWidth || height !== lastHeight) gesture?.cancel();
      lastWidth = contentWidth = width;
      lastHeight = contentHeight = height;
    };
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  });

  $effect(() => {
    const owner = options.layoutOwner?.();
    const position = detailPosition;
    const visible = detailVisible;
    if (
      gesture &&
      (gesture.owner !== owner || gesture.position !== position || (gesture.detail && !visible))
    )
      gesture.cancel();
  });

  $effect(() => () => gesture?.cancel());

  $effect(() => {
    // Track the selected entry's *uuid*, not the object. `selectedEntry` is
    // re-created on every vault snapshot (favourite toggle, notes autosave,
    // favicon download, browser-bridge write), and tracking object identity
    // made each of those background updates count as a new selection — which
    // re-opened a detail panel the user had deliberately closed. Genuine
    // re-selection of the same entry is covered by `selectionVersion`.
    // also track showDetailOnSelect so toggling the setting re-evaluates
    const autoShow = showDetailOnSelect;
    // track version to re-open same entry after detail was closed
    const version = options.selectionVersion?.() ?? 0;
    void version;
    if (selectedUuid !== null) {
      if (suppressDetailAutoOpen) {
        suppressDetailAutoOpen = false;
      } else {
        detailVisible = autoShow;
      }
    } else {
      suppressDetailAutoOpen = false;
      detailVisible = false;
    }
  });

  function detailBounds(): { min: number; max: number } {
    const bottom = detailPosition === "bottom";
    const hardMin = bottom ? 120 : 260;
    const hardMax = bottom ? 480 : 640;
    const space = bottom ? contentHeight : Math.max(0, contentWidth - groupWidth);
    const measured = bottom ? contentHeight > 0 : contentWidth > 0;
    // Keep the list usable even in a short desktop window. Small containers
    // shrink the displayed pane without overwriting the remembered dimension.
    const max = measured
      ? Math.min(hardMax, Math.max(0, Math.floor(space - Math.min(bottom ? 120 : 200, space / 2))))
      : hardMax;
    return { min: Math.min(hardMin, max), max };
  }

  function fittedDetail(): number {
    const bounds = detailBounds();
    return Math.min(
      bounds.max,
      Math.max(bounds.min, detailPosition === "bottom" ? detailHeight : detailWidth),
    );
  }

  function canResize(): boolean {
    // Match the viewport media query; shell borders reduce the content width.
    // The measured content dimensions still constrain the pane in detailBounds.
    return (
      mainContentElement !== null &&
      typeof window !== "undefined" &&
      window.innerWidth > 720 &&
      typeof document !== "undefined"
    );
  }

  function beginPanelDrag(
    event: PointerEvent,
    detail: boolean,
    axis: "x" | "y",
    compute: (start: number, delta: number) => number,
    read: () => number,
    write: (value: number) => void,
  ): void {
    if (
      !canResize() ||
      event.button !== 0 ||
      event.isPrimary === false ||
      !Number.isInteger(event.pointerId) ||
      (detail && !detailVisible)
    )
      return;
    const target = event.currentTarget as HTMLElement | null;
    if (!target || typeof target.setPointerCapture !== "function") return;
    if (detail && detailBounds().min === detailBounds().max) return;
    gesture?.cancel();
    event.preventDefault();
    event.stopPropagation();
    try {
      target.setPointerCapture(event.pointerId);
    } catch {
      return;
    }
    const start = axis === "x" ? event.clientX : event.clientY;
    const startValue = read();
    const original = { group: groupWidth, detail: detailWidth, height: detailHeight };
    const owner = options.layoutOwner?.();
    const position = detailPosition;
    const cursor = axis === "y" ? "resizing-row" : "resizing-column";
    let live = true;
    const current = (): boolean =>
      live &&
      gesture === captured &&
      options.layoutOwner?.() === owner &&
      detailPosition === position &&
      (!detail || detailVisible) &&
      canResize();
    const cleanup = (): void => {
      if (!live) return;
      live = false;
      if (gesture === captured) gesture = null;
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      target.removeEventListener("lostpointercapture", onCancel);
      document.body.classList.remove(cursor);
      try {
        if (target.hasPointerCapture(event.pointerId))
          target.releasePointerCapture(event.pointerId);
      } catch {
        /* The owning element may already have been detached. */
      }
    };
    const cancel = (): void => {
      if (!live) return;
      cleanup();
      groupWidth = original.group;
      detailWidth = original.detail;
      detailHeight = original.height;
    };
    const onMove = (ev: PointerEvent): void => {
      if (ev.pointerId !== event.pointerId) return;
      if (!current()) {
        cancel();
        return;
      }
      const next = compute(startValue, (axis === "x" ? ev.clientX : ev.clientY) - start);
      if (next !== read()) write(next);
    };
    const onUp = (ev: PointerEvent): void => {
      if (ev.pointerId !== event.pointerId) return;
      if (!current()) {
        cancel();
        return;
      }
      const changed =
        groupWidth !== original.group ||
        detailWidth !== original.detail ||
        detailHeight !== original.height;
      cleanup();
      if (changed) saveLayout();
    };
    const onCancel = (ev: PointerEvent): void => {
      if (ev.pointerId === event.pointerId) cancel();
    };
    const captured: Gesture = { pointerId: event.pointerId, position, owner, detail, cancel };
    gesture = captured;
    document.body.classList.add(cursor);
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    target.addEventListener("lostpointercapture", onCancel);
  }

  function startDetailResize(event: PointerEvent): void {
    const bottom = detailPosition === "bottom";
    beginPanelDrag(
      event,
      true,
      bottom ? "y" : "x",
      (start, delta) => Math.min(detailBounds().max, Math.max(detailBounds().min, start - delta)),
      fittedDetail,
      (value) => {
        if (bottom) detailHeight = Math.min(480, Math.max(120, Math.round(value)));
        else detailWidth = Math.min(640, Math.max(260, Math.round(value)));
      },
    );
  }

  function startGroupResize(event: PointerEvent): void {
    beginPanelDrag(
      event,
      false,
      "x",
      (startWidth, deltaX) => Math.min(320, Math.max(140, startWidth + deltaX)),
      () => groupWidth,
      (value) => (groupWidth = value),
    );
  }

  function handleDetailResizeKey(event: KeyboardEvent): void {
    if (
      !canResize() ||
      !detailVisible ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      event.isComposing
    )
      return;
    const bottom = detailPosition === "bottom";
    const increase = bottom ? "ArrowUp" : "ArrowLeft";
    const decrease = bottom ? "ArrowDown" : "ArrowRight";
    if (![increase, decrease, "Home", "End"].includes(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    gesture?.cancel();
    const bounds = detailBounds();
    const before = fittedDetail();
    const next =
      event.key === "Home"
        ? bounds.min
        : event.key === "End"
          ? bounds.max
          : Math.min(
              bounds.max,
              Math.max(
                bounds.min,
                before + (event.key === increase ? 1 : -1) * (event.shiftKey ? 50 : 10),
              ),
            );
    if (next === before) return;
    if (bottom) detailHeight = Math.min(480, Math.max(120, next));
    else detailWidth = Math.min(640, Math.max(260, next));
    saveLayout();
  }

  function saveLayout(): void {
    // Capture fresh values before any store write: the `appSettings`
    // subscription that mirrors `panelWidths`/`entryColumns` back into
    // local `$state` runs synchronously on each `updateGeneral`.
    // Writing `entryColumns` first would reset `groupWidth`/`detailWidth`
    // to the stale in-store `panelWidths` before the second write reads
    // them, reverting a panel drag on release (see PITFALLS).
    const freshColumns = options.entryColumns().map((c) => ({ ...c }));
    const freshGroup = groupWidth;
    const freshDetail = detailWidth;
    const freshHeight = detailHeight;
    const freshUrlCol = options.urlColWidth();
    // Order still matches the column-drag hazard: entryColumns first so the
    // column mirror cannot clobber freshly dragged widths before they are
    // persisted; panel data uses the captured snapshot.
    appSettings.updateGeneral("entryColumns", freshColumns);
    appSettings.updateGeneral("panelWidths", {
      group: freshGroup,
      detail: freshDetail,
      urlCol: freshUrlCol,
    });
    appSettings.updateGeneral("detailPaneHeight", freshHeight);
  }

  return {
    get groupWidth() {
      return groupWidth;
    },
    set groupWidth(value) {
      groupWidth = value;
    },
    get detailWidth() {
      return detailPosition === "right" ? fittedDetail() : detailWidth;
    },
    set detailWidth(value) {
      detailWidth = value;
    },
    get detailHeight() {
      return detailPosition === "bottom" ? fittedDetail() : detailHeight;
    },
    set detailHeight(value) {
      detailHeight = value;
    },
    get detailPosition() {
      return detailPosition;
    },
    get mainContentElement() {
      return mainContentElement;
    },
    set mainContentElement(value) {
      gesture?.cancel();
      mainContentElement = value;
    },
    get detailSeparatorValue() {
      return fittedDetail();
    },
    get detailSeparatorMin() {
      return detailBounds().min;
    },
    get detailSeparatorMax() {
      return detailBounds().max;
    },
    get detailVisible() {
      return detailVisible;
    },
    set detailVisible(value) {
      detailVisible = value;
    },
    get mobileNavOpen() {
      return mobileNavOpen;
    },
    set mobileNavOpen(value) {
      mobileNavOpen = value;
    },
    suppressNextAutoOpen: () => {
      suppressDetailAutoOpen = true;
    },
    startDetailResize,
    startGroupResize,
    handleDetailResizeKey,
    saveLayout,
  };
}
