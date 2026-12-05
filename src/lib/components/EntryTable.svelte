<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import type { VaultEntry } from "$lib/types/vault";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import CustomIconPreview from "$lib/components/CustomIconPreview.svelte";
  import type { IconName } from "$lib/components/AppIcon.svelte";
  import EntryTotpBadge from "$lib/components/EntryTotpBadge.svelte";
  import {
    buildEntryRowOffsets,
    entryRowAtOffset,
    entryRowRange,
  } from "$lib/utils/entry-row-layout";
  import { columnLabel } from "$lib/services/columns.svelte";
  import { appSettings } from "$lib/services/settings";
  import { accessibility } from "$lib/services/accessibility";
  import { accessibleEntryPages, accessiblePageForIndex } from "$lib/utils/accessible-entry-pages";
  import Button from "$lib/components/templates/action/Button.svelte";
  import { t } from "$lib/i18n";
  import type { DisplayRow } from "$lib/utils/display-rows";
  import {
    entryPositions,
    findNearestEntryIndex,
    findNextEntryIndex,
    pageDownTargetIndex,
    pageUpTargetIndex,
  } from "$lib/utils/entry-nav";
  import { formatEntryDescription } from "$lib/utils/format";
  import {
    EntryListValuesController,
    entryListCellKey,
    isEntryListProjectionColumn,
    type EntryListProjectionContext,
    type EntryListProjectionRequest,
    type EntryListProjectionState,
  } from "$lib/services/entry-list-values";
  import type { EntryListValuesResult } from "$lib/types/vault";
  import { createLongPressTracker } from "$lib/utils/long-press";
  import {
    VisiblePasswordCache,
    entryPasswordEmpty,
    hiddenPasswordText,
  } from "$lib/utils/password-hiding";
  import { zebraRowIndices } from "$lib/utils/entry-list-layout";
  import { readableAutoEntryGrid } from "$lib/utils/entry-column-widths";

  export interface EntryTableColumn {
    id: string;
    label: string;
    /** Optional non-secret explanation for the header's action tooltip. */
    hint?: string;
    width: number;
    sortable: boolean;
  }

  export interface EntryTableRow {
    entry: VaultEntry;
  }

  export interface ContextMenuPoint {
    x: number;
    y: number;
  }

  interface Props {
    rows: DisplayRow[];
    /** Entry-only total supplied by the caller (counted in the display-rows
     *  build pass, so the table never re-filters `rows` itself). */
    entryCount: number;
    visibleCols: EntryTableColumn[];
    entryGridCols: string;
    sortCol: string | null;
    sortDir: "asc" | "desc";
    selectedUuids: Set<string>;
    showDescriptions: boolean;
    /** Entry-row height in px from `density.entryRowHeight`; drives both the
     *  virtualization math and the `--entry-row-height` CSS so they stay in
     *  sync (narrow rows floor at 36px). */
    entryRowHeight: number;
    searchActive: boolean;
    searchPending?: boolean;
    /** Render the full column grid on narrow screens too (user opt-in). */
    mobileColumns?: boolean;
    /** Custom font color for group separator lines (hex, empty = theme default). */
    separatorColor?: string;
    zebra?: boolean;
    zebraColor?: string;
    autoResizeColumns?: boolean;
    /** Identify a report grid: reset transient widths and keep its display order fixed. */
    columnLayoutOwner?: object | null;
    customIconUrl: (entry: VaultEntry) => string | undefined;
    entryIconName: (entry: VaultEntry) => IconName;
    colText: (entry: VaultEntry, colId: string) => string;
    listValuesContext?: EntryListProjectionContext | null;
    onlistvalues?: (
      context: EntryListProjectionContext,
      entryIds: string[],
      columnIds: string[],
      requestId: string,
      whenCurrent: () => boolean,
    ) => Promise<EntryListValuesResult>;
    oncancellistvalues?: (requestId: string) => Promise<void>;
    /** Resolve the entry's password for in-place reveal (explicit user
     * action); returns `null` when the secret cannot be fetched (stale
     * session, locked vault, no password) and the cell stays masked. */
    onrevealpassword: (entry: VaultEntry) => Promise<string | null>;
    oncyclesort: (colId: string) => void;
    /** Return false when the caller owns a temporary width and skips layout saving. */
    oncolumnresize: (colId: string, width: number) => false | void;
    oncolumnreorder: (colId: string, toIndex: number) => void;
    onsavelayout: () => void;
    onrowclick: (event: MouseEvent, entry: VaultEntry, occurrenceId?: string) => void;
    onentrycontextmenu: (
      event: MouseEvent,
      entry: VaultEntry,
      point?: ContextMenuPoint,
      occurrenceId?: string,
    ) => void;
    oncolumncontextmenu: (event: MouseEvent, point?: ContextMenuPoint) => void;
    onblankcontextmenu: (event: MouseEvent, point?: ContextMenuPoint) => void;
    onselectall: () => void;
    onselectentry: (entry: VaultEntry, occurrenceId?: string) => void;
    onfavorite: (entry: VaultEntry) => void;
    oncopyusername: (entry: VaultEntry) => void;
    oncopypassword: (entry: VaultEntry) => void;
  }

  let {
    rows,
    entryCount,
    visibleCols,
    entryGridCols,
    sortCol,
    sortDir,
    selectedUuids,
    showDescriptions,
    entryRowHeight,
    searchActive,
    searchPending = false,
    mobileColumns = false,
    separatorColor = "",
    zebra = false,
    zebraColor = "",
    autoResizeColumns = false,
    columnLayoutOwner = null,
    customIconUrl,
    entryIconName,
    colText,
    listValuesContext = null,
    onlistvalues,
    oncancellistvalues,
    onrevealpassword,
    oncyclesort,
    oncolumnresize,
    oncolumnreorder,
    onsavelayout,
    onrowclick,
    onentrycontextmenu,
    oncolumncontextmenu,
    onblankcontextmenu,
    onselectall,
    onselectentry,
    onfavorite,
    oncopyusername,
    oncopypassword,
  }: Props = $props();

  const COL_WIDTH_MIN = 30;
  const COL_WIDTH_MAX = 400;
  const NARROW_ROW_HEIGHT = 36;
  const VIRTUAL_OVERSCAN = 6;
  /** How long a touch must be held before the context menu opens. */
  const LONG_PRESS_THRESHOLD_MS = 500;
  /** How far the finger may travel before the press is abandoned. */
  const LONG_PRESS_MOVE_TOLERANCE_PX = 12;
  /** How long an in-place revealed password stays visible before the cell
   * re-masks itself (also re-masked on second click, mouse leave, unmount). */
  const REVEAL_TIMEOUT_MS = 10_000;

  let revealedPassword = $state<{ uuid: string; value: string } | null>(null);
  let revealTimer: ReturnType<typeof setTimeout> | undefined;
  /** Bumped on every reveal request and on every hide, so a late
   * `onrevealpassword` response from a superseded click cannot paint another
   * entry's plaintext into the cell the user is actually looking at. */
  let revealGeneration = 0;
  let passwordCacheRevision = $state(0);
  const visiblePasswords = new VisiblePasswordCache(() => {
    passwordCacheRevision += 1;
  });
  function globalPassword(entry: VaultEntry): string | undefined {
    void passwordCacheRevision;
    return s.security.hidePasswordsMain ? undefined : visiblePasswords.value(entry);
  }

  /** Long-press (touch) → context menu, mirroring desktop right-click. */
  const longPress = createLongPressTracker({
    threshold: LONG_PRESS_THRESHOLD_MS,
    moveTolerance: LONG_PRESS_MOVE_TOLERANCE_PX,
  });
  /** Android WebView can emit a native `contextmenu` with (0, 0) after the
   *  long-press timer. Keep the last touch point so every menu path can still
   *  anchor to the finger instead of the viewport corner. */
  let lastTouchPoint: ContextMenuPoint | null = null;

  function eventPoint(event: MouseEvent): ContextMenuPoint | undefined {
    const hasCoords =
      Number.isFinite(event.clientX) &&
      Number.isFinite(event.clientY) &&
      (event.clientX !== 0 || event.clientY !== 0);
    if (hasCoords) return undefined;
    if (lastTouchPoint) return lastTouchPoint;
    const rect = (event.currentTarget as HTMLElement | null)?.getBoundingClientRect();
    if (!rect) return undefined;
    return {
      x: rect.left + Math.min(24, rect.width / 2),
      y: rect.top + Math.min(24, rect.height / 2),
    };
  }

  function startPress(
    event: PointerEvent,
    fire: (event: MouseEvent, point: ContextMenuPoint) => void,
  ): void {
    const point = { x: event.clientX, y: event.clientY };
    if (event.pointerType !== "mouse") lastTouchPoint = point;
    // Only the innermost element under the finger arms the press: the same
    // `pointerdown` also bubbles to the list's blank-area handler, and a
    // second armed timer would fire the context menu after a plain tap.
    longPress.start(event.pointerType, point, (fired) => {
      fire(new MouseEvent("contextmenu", { clientX: fired.x, clientY: fired.y }), fired);
    });
  }

  function movePress(event: PointerEvent): void {
    longPress.move({ x: event.clientX, y: event.clientY });
  }

  function clearPress(): void {
    longPress.cancel();
  }

  function hideRevealedPassword(): void {
    // Invalidate any in-flight reveal so its response is discarded.
    revealGeneration += 1;
    if (revealTimer !== undefined) clearTimeout(revealTimer);
    revealTimer = undefined;
    revealedPassword = null;
  }

  async function toggleRevealPassword(entry: VaultEntry): Promise<void> {
    if (!s.security.hidePasswordsMain) {
      appSettings.updateSecurity("hidePasswordsMain", true);
      return;
    }
    if (revealedPassword?.uuid === entry.uuid) {
      hideRevealedPassword();
      return;
    }
    hideRevealedPassword();
    const generation = revealGeneration;
    const value = await onrevealpassword(entry);
    // A newer click (or a hide) landed while the read was in flight: drop this
    // response instead of showing a password the user never asked to see here.
    if (value === null || generation !== revealGeneration) return;
    revealedPassword = { uuid: entry.uuid, value };
    revealTimer = setTimeout(hideRevealedPassword, REVEAL_TIMEOUT_MS);
  }

  $effect(() => {
    // A revealed password is rendered inside its row's cell, so scrolling that
    // row out of the virtual window unmounts the cell. Re-mask here so the
    // plaintext never outlives the visible row in component state.
    const revealedUuid = revealedPassword?.uuid;
    if (
      revealedUuid !== undefined &&
      !virtualRows.some((row) => row.kind === "entry" && row.entry.uuid === revealedUuid)
    ) {
      hideRevealedPassword();
    }
  });

  // Re-mask on component destroy.
  $effect(() => {
    return () => {
      hideRevealedPassword();
      visiblePasswords.clear();
    };
  });

  let entryPagesEl = $state<HTMLElement>();
  let entryHeadEl = $state<HTMLElement>();
  let entryListEl = $state<HTMLDivElement>();
  let entryTableEl = $state<HTMLDivElement>();
  let colDrag = $state<{ id: string; fromIndex: number } | null>(null);
  let colDropIndex = $state<number | null>(null);
  let suppressColumnSort = $state(false);
  let scrollTop = $state(0);
  let viewportHeight = $state(0);
  let viewportWidth = $state(0);
  let narrow = $state(false);
  let manualGridCols = $state<string | null>(null);
  const columnOrder = $derived(visibleCols.map((column) => column.id).join("\0"));
  const autoGridCols = $derived(
    autoResizeColumns && (!narrow || mobileColumns)
      ? readableAutoEntryGrid(visibleCols, viewportWidth)
      : null,
  );
  const renderedGridCols = $derived(manualGridCols ?? autoGridCols ?? entryGridCols);
  const zebraOddIndices = $derived(zebraRowIndices(rows));
  let lastFocusedIndex = $state(0);
  let accessiblePageIndex = $state(0);
  let focusGeneration = 0;
  const screenReaderEnabled = $derived($accessibility.enabled);
  const accessiblePages = $derived(screenReaderEnabled ? accessibleEntryPages(rows) : []);
  const accessiblePage = $derived(
    accessiblePages[Math.min(accessiblePageIndex, Math.max(0, accessiblePages.length - 1))],
  );

  $effect(() => {
    void rows;
    void viewportWidth;
    void columnOrder;
    void autoResizeColumns;
    void columnLayoutOwner;
    void narrow;
    void mobileColumns;
    manualGridCols = null;
  });

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);

  function columnHeaderTitle(column: EntryTableColumn): string {
    const action = column.sortable
      ? t(lang, "table.sortCycle")
      : columnLayoutOwner
        ? columnLabel(lang, column.id, column.label)
        : t(lang, "table.reorderOnly");
    const hint = column.hint;
    const hasHint =
      typeof hint === "string" &&
      hint.length <= 2048 &&
      hint.trim().length > 0 &&
      !/[\u0000-\u001f\u007f]/.test(hint);
    return hasHint ? `${hint} — ${action}` : action;
  }

  const rowHeight = $derived(narrow ? Math.max(NARROW_ROW_HEIGHT, entryRowHeight) : entryRowHeight);
  const separatorHeight = $derived(Math.max(14, Math.round(rowHeight / 2)));
  const rowOffsets = $derived(buildEntryRowOffsets(rows, rowHeight));
  const totalRowHeight = $derived(rowOffsets[rows.length]);
  const headerHeight = $derived(
    (narrow && !mobileColumns ? 0 : (entryHeadEl?.offsetHeight ?? 0)) +
      (screenReaderEnabled ? (entryPagesEl?.offsetHeight ?? 0) : 0),
  );
  const virtualRange = $derived(
    screenReaderEnabled
      ? { start: accessiblePage?.start ?? 0, end: accessiblePage?.end ?? 0 }
      : entryRowRange(rowOffsets, scrollTop, viewportHeight - headerHeight, VIRTUAL_OVERSCAN),
  );
  const mountedRowHeight = $derived(
    screenReaderEnabled
      ? rowOffsets[virtualRange.end] - rowOffsets[virtualRange.start]
      : totalRowHeight,
  );
  const accessibleGroups = $derived.by(() => {
    const labels = new Map<string, string>();
    if (!screenReaderEnabled) return labels;
    let group = accessiblePage?.groupLabel ?? "";
    for (let index = virtualRange.start; index < virtualRange.end; index += 1) {
      const row = rows[index];
      if (row.kind === "group") group = row.label;
      else labels.set(row.id ?? row.entry.uuid, group);
    }
    return labels;
  });

  $effect(() => {
    const sourceRows = rows;
    const sourceMode = screenReaderEnabled;
    untrack(() => {
      const active = typeof document === "undefined" ? null : document.activeElement;
      const recoverFocus =
        typeof HTMLElement !== "undefined" &&
        active instanceof HTMLElement &&
        entryTableEl?.contains(active) &&
        active.closest(".entry-row") !== null;
      focusGeneration += 1;
      hideRevealedPassword();
      visiblePasswords.clear();
      const anchor = Math.max(0, Math.min(rows.length - 1, lastFocusedIndex));
      accessiblePageIndex = sourceMode ? accessiblePageForIndex(accessiblePages, anchor) : 0;
      if (recoverFocus)
        void focusRowAt(anchor, 1, () => rows === sourceRows && screenReaderEnabled === sourceMode);
    });
  });
  const virtualRows = $derived(rows.slice(virtualRange.start, virtualRange.end));
  $effect(() => {
    const entries = virtualRows.flatMap((row) => (row.kind === "entry" ? [row.entry] : []));
    const hidden =
      s.security.hidePasswordsMain ||
      !visibleCols.some((column) => column.id === "password") ||
      (narrow && !mobileColumns);
    untrack(() => visiblePasswords.synchronize(entries, hidden, onrevealpassword));
  });
  $effect(() => {
    void rows;
    void s.security.hidePasswordsMain;
    untrack(hideRevealedPassword);
  });
  const topSpacerHeight = $derived(screenReaderEnabled ? 0 : rowOffsets[virtualRange.start]);
  /** Entry-only ordinals for `aria-posinset`: separators are visual, so the
   *  announced position counts focusable options, not physical rows. */
  const entryOrdinals = $derived(
    entryPositions(rows, (row) => (row.kind === "entry" ? (row.id ?? row.entry.uuid) : null)),
  );
  const bottomSpacerHeight = $derived(
    screenReaderEnabled ? 0 : totalRowHeight - rowOffsets[virtualRange.end],
  );

  let projectionState = $state<EntryListProjectionState>({ values: new Map(), pending: new Set() });
  const projection = new EntryListValuesController({
    read: (context, ids, cols, requestId, whenCurrent) => {
      if (!onlistvalues) return Promise.reject(new Error("ENTRY_LIST_UNAVAILABLE"));
      return onlistvalues(context, ids, cols, requestId, whenCurrent);
    },
    cancel: (requestId) => oncancellistvalues?.(requestId) ?? Promise.resolve(),
    publish: (state) => {
      projectionState = state;
    },
  });
  const projectionRequest = $derived.by((): EntryListProjectionRequest | null => {
    const context = listValuesContext;
    if (!context || !onlistvalues || !s.general.entryListShowDerefData) return null;
    const columnIds = [
      ...new Set([
        "title",
        ...(showDescriptions ? ["url"] : []),
        ...visibleCols.map((column) => column.id).filter(isEntryListProjectionColumn),
      ]),
    ];
    const entryIds: string[] = [];
    const cells: string[] = [];
    const seen = new Set<string>();
    for (const row of virtualRows) {
      if (row.kind !== "entry" || seen.has(row.entry.uuid)) continue;
      seen.add(row.entry.uuid);
      let needsQuery = false;
      for (const column of columnIds) {
        if (!colText(row.entry, column).includes("{")) continue;
        needsQuery = true;
        cells.push(entryListCellKey(row.entry.uuid, column));
      }
      if (needsQuery) entryIds.push(row.entry.uuid);
    }
    return {
      context,
      options: {
        enabled: s.general.entryListShowDerefData,
        asynchronous: s.general.entryListShowDerefDataAsync,
        andRefs: s.general.entryListShowDerefDataAndRefs,
      },
      entryIds,
      columnIds,
      cells,
    };
  });
  $effect(() => {
    projection.update(projectionRequest);
  });
  const projectionMatches = $derived.by(() => {
    void projectionState;
    return projection.matches(projectionRequest);
  });
  onDestroy(() => projection.dispose());

  function projectedText(entry: VaultEntry, columnId: string): string {
    const original = colText(entry, columnId);
    if (!projectionMatches || !isEntryListProjectionColumn(columnId)) return original;
    const key = entryListCellKey(entry.uuid, columnId);
    const value = projectionState.values.get(key);
    if (value !== undefined) return value;
    if (!s.general.entryListShowDerefDataAsync && projectionState.pending.has(key)) return "…";
    return original;
  }

  function projectedDescription(entry: VaultEntry): string {
    return formatEntryDescription({ url: projectedText(entry, "url") });
  }

  onMount(() => {
    const media = window.matchMedia("(max-width: 720px)");
    const updateNarrow = (): void => {
      narrow = media.matches;
    };
    const resizeObserver = new ResizeObserver(([entry]) => {
      viewportHeight = entryTableEl?.clientHeight ?? entry.contentRect.height;
      viewportWidth = entryTableEl?.clientWidth ?? entry.contentRect.width;
    });

    updateNarrow();
    media.addEventListener("change", updateNarrow);
    if (entryTableEl) {
      viewportHeight = entryTableEl.clientHeight;
      viewportWidth = entryTableEl.clientWidth;
      resizeObserver.observe(entryTableEl);
    }

    return () => {
      media.removeEventListener("change", updateNarrow);
      resizeObserver.disconnect();
    };
  });

  $effect(() => {
    const table = entryTableEl;
    const maxScrollTop = Math.max(0, mountedRowHeight + headerHeight - viewportHeight);
    if (!table) return;
    const nextScrollTop = Math.min(table.scrollTop, maxScrollTop);
    if (table.scrollTop !== nextScrollTop) table.scrollTop = nextScrollTop;
    scrollTop = nextScrollTop;
  });

  $effect(() => {
    // Filtering/sorting can shrink `rows` below the remembered focus index.
    // `findNextEntryIndex(rows, lastFocusedIndex + 1, 1)` then starts past the
    // end and returns null, so ArrowDown/ArrowUp stop working until the user
    // clicks a row. Clamp alongside the scroll position so keyboard navigation
    // always has a valid anchor.
    const last = rows.length - 1;
    if (rows.length === 0) {
      if (lastFocusedIndex !== 0) lastFocusedIndex = 0;
      return;
    }
    if (lastFocusedIndex > last) lastFocusedIndex = last;
    else if (lastFocusedIndex < 0) lastFocusedIndex = 0;
  });

  /** Teardown for the in-flight column resize/drag. `onUp` was the only
   *  removal point, so a destroy mid-gesture (idle lock, tab switch, route
   *  change) left three window listeners plus the `body` cursor class behind
   *  for the rest of the process. */
  let endColumnGesture: (() => void) | null = null;

  $effect(() => {
    void columnLayoutOwner;
    void columnOrder;
    untrack(() => {
      endColumnGesture?.();
      endColumnGesture = null;
      colDrag = null;
      colDropIndex = null;
    });
  });

  onDestroy(() => {
    focusGeneration += 1;
    endColumnGesture?.();
    endColumnGesture = null;
  });

  function startColResize(event: PointerEvent, colId: string): void {
    event.preventDefault();
    event.stopPropagation();
    endColumnGesture?.();
    const target = event.currentTarget as HTMLElement;
    target.setPointerCapture(event.pointerId);
    const startX = event.clientX;
    const cellEl = target.parentElement;
    const renderWidth = cellEl ? Math.round(cellEl.getBoundingClientRect().width) : 0;
    const storedWidth = visibleCols.find((column) => column.id === colId)?.width ?? 0;
    const startWidth = autoGridCols
      ? Math.max(renderWidth, COL_WIDTH_MIN)
      : storedWidth > 0
        ? storedWidth
        : Math.max(renderWidth, COL_WIDTH_MIN);
    const container = entryTableEl;
    const dragGridCols = renderedGridCols;
    const commitResize = oncolumnresize;
    const saveResize = onsavelayout;
    const colIndex = visibleCols.findIndex((column) => column.id === colId);
    let retired = false;
    document.body.classList.add("resizing-column");
    const onMove = (moveEvent: PointerEvent): void => {
      if (retired || moveEvent.pointerId !== event.pointerId) return;
      const width = Math.min(
        COL_WIDTH_MAX,
        Math.max(COL_WIDTH_MIN, startWidth + (moveEvent.clientX - startX)),
      );
      // Update the shared grid template directly on the DOM during the drag so
      // the header and every row reflow via CSS without re-rendering the whole
      // table on each pointermove; the width is committed to state on pointerup.
      if (container && colIndex >= 0) {
        const tokens = dragGridCols.split(" ");
        tokens[1 + colIndex] = `${width}px`;
        container.style.setProperty("--entry-cols", tokens.join(" "));
      }
    };
    const detach = (): void => {
      retired = true;
      if (target.hasPointerCapture(event.pointerId)) target.releasePointerCapture(event.pointerId);
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      document.body.classList.remove("resizing-column");
      if (container) container.style.setProperty("--entry-cols", renderedGridCols);
      if (endColumnGesture === detach) endColumnGesture = null;
    };
    const onUp = (upEvent: PointerEvent): void => {
      if (retired || upEvent.pointerId !== event.pointerId) return;
      if (target.hasPointerCapture(upEvent.pointerId)) {
        target.releasePointerCapture(upEvent.pointerId);
      }
      detach();
      if (commitResize !== oncolumnresize) return;
      const finalWidth = Math.min(
        COL_WIDTH_MAX,
        Math.max(COL_WIDTH_MIN, startWidth + (upEvent.clientX - startX)),
      );
      if (autoGridCols && colIndex >= 0) {
        const tokens = dragGridCols.split(" ");
        tokens[1 + colIndex] = `${finalWidth}px`;
        manualGridCols = tokens.join(" ");
      }
      if (commitResize(colId, finalWidth) !== false) saveResize();
    };
    const onCancel = (cancelEvent: PointerEvent): void => {
      if (retired || cancelEvent.pointerId !== event.pointerId) return;
      if (target.hasPointerCapture(cancelEvent.pointerId))
        target.releasePointerCapture(cancelEvent.pointerId);
      detach();
    };
    endColumnGesture = detach;
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
  }

  function startColDrag(event: PointerEvent, colId: string, fromIndex: number): void {
    // Report columns are a fixed projection, not indices in the saved layout.
    if (event.button !== 0 || columnLayoutOwner) return;
    const layoutOwner = columnLayoutOwner;
    const pointerId = event.pointerId;
    const startX = event.clientX;
    const startY = event.clientY;
    let active = false;
    let retired = false;
    const onMove = (moveEvent: PointerEvent): void => {
      if (retired || moveEvent.pointerId !== pointerId) return;
      if (columnLayoutOwner !== layoutOwner) {
        detach();
        colDrag = null;
        colDropIndex = null;
        return;
      }
      if (!active && Math.hypot(moveEvent.clientX - startX, moveEvent.clientY - startY) > 4) {
        active = true;
        colDrag = { id: colId, fromIndex };
        colDropIndex = fromIndex;
        document.body.classList.add("dragging-column");
      }
      if (active) colDropIndex = computeColumnDropIndex(moveEvent.clientX);
    };
    const detach = (): void => {
      retired = true;
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
      document.body.classList.remove("dragging-column");
      if (endColumnGesture === detach) endColumnGesture = null;
    };
    const onUp = (upEvent: PointerEvent): void => {
      if (retired || upEvent.pointerId !== pointerId) return;
      detach();
      if (active && columnLayoutOwner === layoutOwner) {
        oncolumnreorder(colId, colDropIndex ?? fromIndex);
        suppressColumnSort = true;
        setTimeout(() => (suppressColumnSort = false), 50);
        onsavelayout();
      }
      colDrag = null;
      colDropIndex = null;
    };
    const onCancel = (cancelEvent: PointerEvent): void => {
      if (retired || cancelEvent.pointerId !== pointerId) return;
      detach();
      colDrag = null;
      colDropIndex = null;
    };
    endColumnGesture?.();
    endColumnGesture = detach;
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
  }

  function computeColumnDropIndex(clientX: number): number {
    const cells = Array.from(entryHeadEl?.querySelectorAll<HTMLElement>(".head-cell") ?? []);
    let index = cells.length;
    for (let i = 0; i < cells.length; i++) {
      const rect = cells[i].getBoundingClientRect();
      if (clientX < rect.left + rect.width / 2) {
        index = i;
        break;
      }
    }
    return index;
  }

  function startEntryDrag(event: DragEvent, entry: VaultEntry): void {
    const targets = selectedUuids.has(entry.uuid) ? Array.from(selectedUuids) : [entry.uuid];
    event.dataTransfer?.setData("application/x-secpivot-entries", JSON.stringify(targets));
    if (event.dataTransfer) event.dataTransfer.effectAllowed = "move";
  }

  function handleListScroll(event: Event): void {
    const container = event.currentTarget as HTMLDivElement;
    const nextScrollTop = container.scrollTop;
    if (screenReaderEnabled) {
      scrollTop = nextScrollTop;
      return;
    }
    const nextRange = entryRowRange(
      rowOffsets,
      nextScrollTop,
      (viewportHeight || container.clientHeight) - headerHeight,
      VIRTUAL_OVERSCAN,
    );
    const active = document.activeElement as HTMLElement | null;
    const activeIndex = Number(active?.dataset.entryIndex);
    if (
      active?.classList.contains("entry-row") &&
      Number.isInteger(activeIndex) &&
      (activeIndex < nextRange.start || activeIndex >= nextRange.end)
    ) {
      const fallback = findNearestEntryIndex(rows, entryRowAtOffset(rowOffsets, nextScrollTop), 1);
      lastFocusedIndex = fallback ?? activeIndex;
      entryListEl?.focus({ preventScroll: true });
    }
    scrollTop = nextScrollTop;
  }

  async function focusRowAt(
    index: number,
    direction: 1 | -1 = 1,
    whenCurrent: () => boolean = () => true,
  ): Promise<void> {
    if (rows.length === 0 || !entryTableEl || !whenCurrent()) return;
    const sourceRows = rows;
    const sourceTable = entryTableEl;
    const sourceMode = screenReaderEnabled;
    const generation = ++focusGeneration;
    const current = (): boolean =>
      generation === focusGeneration &&
      whenCurrent() &&
      rows === sourceRows &&
      entryTableEl === sourceTable &&
      screenReaderEnabled === sourceMode;
    const targetIndex = findNearestEntryIndex(
      rows,
      Math.max(0, Math.min(rows.length - 1, index)),
      direction,
    );
    if (targetIndex === null) return;
    if (sourceMode) {
      const targetPage = accessiblePageForIndex(accessiblePages, targetIndex);
      if (targetPage !== accessiblePageIndex) {
        hideRevealedPassword();
        visiblePasswords.clear();
        accessiblePageIndex = targetPage;
        entryTableEl.scrollTop = 0;
        scrollTop = 0;
      }
      await tick();
      if (!current()) return;
    }
    const pageTop = sourceMode ? rowOffsets[virtualRange.start] : 0;
    const itemTop = rowOffsets[targetIndex] - pageTop;
    const itemBottom = rowOffsets[targetIndex + 1] - pageTop;
    const visibleHeight = Math.max(0, (viewportHeight || sourceTable.clientHeight) - headerHeight);
    let nextScrollTop = sourceTable.scrollTop;
    if (itemTop < nextScrollTop) nextScrollTop = itemTop;
    else if (itemBottom > nextScrollTop + visibleHeight) nextScrollTop = itemBottom - visibleHeight;
    sourceTable.scrollTop = nextScrollTop;
    scrollTop = nextScrollTop;
    lastFocusedIndex = targetIndex;
    await tick();
    if (!current()) return;
    sourceTable
      .querySelector<HTMLElement>(`[data-entry-index="${targetIndex}"]`)
      ?.focus({ preventScroll: true });
  }

  function changeAccessiblePage(direction: 1 | -1): void {
    if (searchPending) return;
    const page = accessiblePages[accessiblePageIndex + direction];
    if (page) void focusRowAt(page.start, 1);
  }

  function accessibleRowLabel(row: Extract<DisplayRow, { kind: "entry" }>): string | undefined {
    if (!screenReaderEnabled) return undefined;
    const entry = row.entry;
    return [
      projectedText(entry, "title") || t(lang, "common.untitled"),
      accessibleGroups.get(row.id ?? entry.uuid),
      row.reportValue?.text,
      entry.expired ? t(lang, "table.expired") : "",
      selectedUuids.has(entry.uuid) ? t(lang, "table.selected") : "",
      t(lang, "table.openEntryHint"),
    ]
      .filter(Boolean)
      .join(" — ");
  }

  function accessibleActionLabel(entry: VaultEntry, action: string): string {
    return screenReaderEnabled
      ? action + " — " + (projectedText(entry, "title") || t(lang, "common.untitled"))
      : action;
  }

  /** Focus current quick-find results, including the empty list. */
  export async function focusResults(whenCurrent: () => boolean): Promise<void> {
    if (!whenCurrent()) return;
    const selected = rows.findIndex(
      (row) => row.kind === "entry" && selectedUuids.has(row.entry.uuid),
    );
    const index = selected >= 0 ? selected : findNextEntryIndex(rows, 0, 1);
    if (index === null) {
      entryListEl?.focus({ preventScroll: true });
      return;
    }
    await focusRowAt(index, 1, whenCurrent);
  }

  function handleListKeydown(event: KeyboardEvent): void {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
      event.preventDefault();
      onselectall();
      return;
    }
    if (event.target !== event.currentTarget || rows.length === 0) return;

    if (event.key === "ArrowDown") {
      event.preventDefault();
      const next = findNextEntryIndex(rows, lastFocusedIndex + 1, 1);
      if (next !== null) void focusRowAt(next, 1);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      const prev = findNextEntryIndex(rows, lastFocusedIndex - 1, -1);
      if (prev !== null) void focusRowAt(prev, -1);
    } else if (event.key === "Home") {
      event.preventDefault();
      const first = findNextEntryIndex(rows, 0, 1);
      if (first !== null) void focusRowAt(first, 1);
    } else if (event.key === "End") {
      event.preventDefault();
      const last = findNextEntryIndex(rows, rows.length - 1, -1);
      if (last !== null) void focusRowAt(last, -1);
    }
  }

  function handleRowKeydown(event: KeyboardEvent, index: number, entry: VaultEntry): void {
    const row = rows[index];
    const occurrenceId = row?.kind === "entry" ? row.id : undefined;
    // Rows own focus ~all the time: Ctrl+A here must select entries, not row text.
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
      event.preventDefault();
      event.stopPropagation();
      onselectall();
      return;
    }
    if (
      screenReaderEnabled &&
      (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10"))
    ) {
      event.preventDefault();
      event.stopPropagation();
      const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
      onentrycontextmenu(
        new MouseEvent("contextmenu"),
        entry,
        {
          x: rect.left + Math.min(24, rect.width / 2),
          y: rect.top + Math.min(24, rect.height / 2),
        },
        occurrenceId,
      );
      return;
    }
    // Inline controls keep their own activation/navigation. In particular,
    // native button Enter must not also select the surrounding entry row.
    if (event.target !== event.currentTarget) return;
    if (event.key === "Enter") {
      onselectentry(entry, occurrenceId);
      return;
    }

    let targetIndex: number | null = null;
    if (event.key === "ArrowDown") {
      targetIndex = findNextEntryIndex(rows, index + 1, 1);
    } else if (event.key === "ArrowUp") {
      targetIndex = findNextEntryIndex(rows, index - 1, -1);
    } else if (event.key === "Home") {
      targetIndex = findNextEntryIndex(rows, 0, 1);
    } else if (event.key === "End") {
      targetIndex = findNextEntryIndex(rows, rows.length - 1, -1);
    } else if (event.key === "PageDown") {
      const probe = entryRowAtOffset(
        rowOffsets,
        rowOffsets[index] + Math.max(rowHeight, viewportHeight - headerHeight - rowHeight),
      );
      targetIndex = pageDownTargetIndex(rows, index, Math.max(1, probe - index));
    } else if (event.key === "PageUp") {
      const probe = entryRowAtOffset(
        rowOffsets,
        rowOffsets[index] - Math.max(rowHeight, viewportHeight - headerHeight - rowHeight),
      );
      targetIndex = pageUpTargetIndex(rows, index, Math.max(1, index - probe));
    }

    if (targetIndex !== null) {
      event.preventDefault();
      event.stopPropagation();
      void focusRowAt(targetIndex, targetIndex > index ? 1 : -1);
    }
  }
</script>

{#snippet entryTitle(entry: VaultEntry, occurrenceId: string | undefined)}
  {#if screenReaderEnabled}
    <button
      class="entry-title-button"
      type="button"
      aria-label={accessibleActionLabel(entry, t(lang, "table.openEntry"))}
      onclick={(event) => {
        event.stopPropagation();
        onselectentry(entry, occurrenceId);
      }}
    >
      <span class="entry-row-title" title={entry.expired ? t(lang, "table.expired") : undefined}>
        {projectedText(entry, "title") || t(lang, "common.untitled")}{#if entry.expired}
          <span class="expired-flag">{t(lang, "table.expired")}</span>
        {/if}
      </span>
    </button>
  {:else}
    <span class="entry-row-title" title={entry.expired ? t(lang, "table.expired") : undefined}>
      {projectedText(entry, "title") || t(lang, "common.untitled")}{#if entry.expired}
        <span class="expired-flag">{t(lang, "table.expired")}</span>
      {/if}
    </span>
  {/if}
{/snippet}

<div
  class="entry-table"
  class:show-cols={mobileColumns}
  class:zebra
  style:--entry-cols={renderedGridCols}
  style:--entry-zebra-color={zebraColor || undefined}
  style:--entry-row-height={`${rowHeight}px`}
  style:--group-separator-height={`${separatorHeight}px`}
  bind:this={entryTableEl}
  onscroll={handleListScroll}
>
  {#if screenReaderEnabled}
    <nav
      class="entry-list-pages"
      aria-label={t(lang, "table.accessiblePages")}
      bind:this={entryPagesEl}
    >
      <Button
        variant="action"
        disabled={searchPending || accessiblePageIndex === 0}
        onclick={() => changeAccessiblePage(-1)}>{t(lang, "table.previousPage")}</Button
      >
      <span role="status" aria-live="polite" aria-atomic="true">
        {t(lang, "table.entryPage", {
          first: accessiblePage?.firstEntry ?? 0,
          last: accessiblePage?.lastEntry ?? 0,
          total: entryCount,
          selected: selectedUuids.size,
        })}
      </span>
      <Button
        variant="action"
        disabled={searchPending || accessiblePageIndex >= accessiblePages.length - 1}
        onclick={() => changeAccessiblePage(1)}>{t(lang, "table.nextPage")}</Button
      >
    </nav>
  {/if}
  <div
    class="entry-table-head"
    role={screenReaderEnabled ? "group" : "row"}
    tabindex="-1"
    oncontextmenu={(event) => oncolumncontextmenu(event, eventPoint(event))}
    onpointerdown={(e) => startPress(e, (event, point) => oncolumncontextmenu(event, point))}
    onpointermove={movePress}
    onpointerup={clearPress}
    onpointercancel={clearPress}
    bind:this={entryHeadEl}
  >
    <span class="head-icon-col" aria-hidden="true"></span>
    {#each visibleCols as col, i (col.id)}
      <div
        class="head-cell"
        class:head-sortable={col.sortable}
        class:col-dragging={colDrag?.id === col.id}
        class:drop-before={colDrag && colDropIndex === i}
        class:drop-after={colDrag && colDropIndex === i + 1}
        role="presentation"
        onpointerdown={(event) => startColDrag(event, col.id, i)}
      >
        <button
          class="head-button"
          type="button"
          onclick={() => {
            if (suppressColumnSort) return;
            if (col.sortable) oncyclesort(col.id);
          }}
          title={columnHeaderTitle(col)}
          aria-label={screenReaderEnabled
            ? columnLabel(lang, col.id, col.label) +
              (sortCol === col.id
                ? " — " +
                  t(lang, sortDir === "asc" ? "table.sortAscending" : "table.sortDescending")
                : "")
            : undefined}
        >
          <span class="head-label">{columnLabel(lang, col.id, col.label)}</span>
          {#if sortCol === col.id}
            <span class="sort-arrow" aria-hidden="true">{sortDir === "asc" ? "▲" : "▼"}</span>
          {/if}
        </button>
        <span
          class="resize-handle"
          role="separator"
          aria-orientation="vertical"
          title={t(lang, "table.resizeColumn")}
          onpointerdown={(event) => startColResize(event, col.id)}
        ></span>
      </div>
    {/each}
    <div class="head-actions"></div>
  </div>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Both list modes retain the quick-find focus destination.) -->
  <div
    class="entry-list"
    role={screenReaderEnabled ? "list" : "listbox"}
    aria-label={t(lang, "table.listLabel")}
    aria-multiselectable={screenReaderEnabled ? undefined : true}
    aria-busy={searchPending}
    tabindex={screenReaderEnabled ? 0 : -1}
    bind:this={entryListEl}
    oncontextmenu={(event) => onblankcontextmenu(event, eventPoint(event))}
    onpointerdown={(e) => startPress(e, (event, point) => onblankcontextmenu(event, point))}
    onpointermove={movePress}
    onpointerup={clearPress}
    onpointercancel={clearPress}
    onkeydown={handleListKeydown}
  >
    {#if entryCount === 0}
      <div class="empty-state">
        <span class="empty-icon"><AppIcon name="key" size={20} /></span>
        <strong
          >{searchPending
            ? t(lang, "table.searching")
            : searchActive
              ? t(lang, "table.noMatch")
              : t(lang, "table.emptyGroup")}</strong
        >
        {#if !searchPending}<p>
            {searchActive ? t(lang, "table.adjustSearch") : t(lang, "table.createEntryHint")}
          </p>{/if}
      </div>
    {:else}
      <div
        class="virtual-spacer"
        style:height={`${topSpacerHeight}px`}
        role="presentation"
        aria-hidden="true"
      ></div>
      {#each virtualRows as row, virtualIndex (row.kind === "group" ? `g-${row.id}` : (row.id ?? row.entry.uuid))}
        {@const rowIndex = virtualRange.start + virtualIndex}
        {#if row.kind === "group"}
          <div
            class="group-separator"
            aria-hidden="true"
            data-group-index={rowIndex}
            style:color={separatorColor || undefined}
          >
            <span class="group-separator-label" title={row.label}>{row.label}</span>
            <span
              class="group-separator-line"
              aria-hidden="true"
              style:background={separatorColor
                ? `color-mix(in srgb, ${separatorColor} 35%, transparent)`
                : undefined}
            ></span>
          </div>
        {:else}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Accessible list items receive programmatic focus; option mode remains keyboard navigable.) -->
          <div
            class="entry-row"
            class:selected={selectedUuids.has(row.entry.uuid)}
            class:expired-row={row.entry.expired}
            class:zebra-odd={zebraOddIndices.has(rowIndex)}
            style:--row-color={row.entry.color ?? "transparent"}
            style:--row-fg={row.entry.foregroundColor}
            data-entry-index={rowIndex}
            role={screenReaderEnabled ? "listitem" : "option"}
            aria-label={accessibleRowLabel(row)}
            aria-selected={screenReaderEnabled ? undefined : selectedUuids.has(row.entry.uuid)}
            aria-posinset={entryOrdinals.get(row.id ?? row.entry.uuid) ?? rowIndex + 1}
            aria-setsize={entryCount}
            tabindex={screenReaderEnabled ? -1 : 0}
            draggable="true"
            onfocus={() => (lastFocusedIndex = rowIndex)}
            ondragstart={(event) => startEntryDrag(event, row.entry)}
            onpointerdown={(e) =>
              startPress(e, (event, point) => onentrycontextmenu(event, row.entry, point, row.id))}
            onpointermove={movePress}
            onpointerup={clearPress}
            onpointercancel={clearPress}
            onclick={(event) => {
              // Swallow the click that follows a fired long-press so the
              // menu's target row is not also selected when the finger lifts.
              if (longPress.consumeSuppressedClick()) return;
              onrowclick(event, row.entry, row.id);
            }}
            oncontextmenu={(event) =>
              onentrycontextmenu(event, row.entry, eventPoint(event), row.id)}
            onkeydown={(event) => handleRowKeydown(event, rowIndex, row.entry)}
          >
            {#if row.entry.color}
              <span class="entry-row-color-bar" aria-hidden="true"></span>
            {/if}
            <span class="entry-row-icon-cell">
              <span class="entry-row-icon">
                <span class="entry-row-img">
                  <CustomIconPreview
                    imageUrl={customIconUrl(row.entry)}
                    fallback={entryIconName(row.entry)}
                    size={16}
                    imageRadius={2}
                  />
                </span>
              </span>
            </span>
            <span class="mobile-entry-summary">
              <span class="entry-row-main">
                {@render entryTitle(row.entry, row.id)}
                {#if showDescriptions}
                  {@const description = projectedDescription(row.entry)}
                  {#if description}
                    <span class="entry-row-sub">{description}</span>
                  {/if}
                {/if}
              </span>
            </span>
            {#each visibleCols as col (col.id)}
              {#if col.id === "title"}
                <span class="entry-row-col col-title">
                  <div class="entry-row-main">
                    {@render entryTitle(row.entry, row.id)}
                    {#if showDescriptions}
                      {@const description = projectedDescription(row.entry)}
                      {#if description}
                        <span class="entry-row-sub">{description}</span>
                      {/if}
                    {/if}
                  </div>
                </span>
              {:else if col.id === "totp"}
                <span class="entry-row-col col-totp">
                  {#if row.entry.hasTotp}
                    <EntryTotpBadge entryUuid={row.entry.uuid} />
                  {/if}
                </span>
              {:else if col.id === "password"}
                {@const globalValue = globalPassword(row.entry)}
                {@const locallyRevealed = revealedPassword?.uuid === row.entry.uuid}
                {@const revealed = locallyRevealed || globalValue !== undefined}
                <span
                  class="entry-row-col col-password password-font"
                  class:col-revealable={row.entry.hasPassword || row.entry.password}
                  class:col-revealed={revealed}
                  role="button"
                  tabindex="0"
                  title={revealed ? t(lang, "table.hidePassword") : t(lang, "table.showPassword")}
                  aria-label={screenReaderEnabled
                    ? accessibleActionLabel(
                        row.entry,
                        t(lang, revealed ? "table.hidePassword" : "table.showPassword"),
                      )
                    : undefined}
                  aria-pressed={screenReaderEnabled ? revealed : undefined}
                  onclick={(event) => {
                    event.stopPropagation();
                    void toggleRevealPassword(row.entry);
                  }}
                  onkeydown={(event) => {
                    if (event.key !== "Enter" && event.key !== " ") return;
                    event.preventDefault();
                    event.stopPropagation();
                    void toggleRevealPassword(row.entry);
                  }}
                  onmouseleave={() => {
                    if (locallyRevealed) hideRevealedPassword();
                  }}
                >
                  <span class="entry-row-col-text">
                    {locallyRevealed
                      ? revealedPassword?.value
                      : (globalValue ??
                        (s.security.hidePasswordsMain
                          ? hiddenPasswordText(
                              entryPasswordEmpty(row.entry),
                              s.security.unhideEmptyData,
                            )
                          : entryPasswordEmpty(row.entry)
                            ? ""
                            : "••••••"))}
                  </span>
                </span>
              {:else}
                {@const text =
                  row.reportValue?.column === col.id
                    ? row.reportValue.text
                    : projectedText(row.entry, col.id)}
                <span class="entry-row-col" title={text || undefined}>
                  <span class="entry-row-col-text">{text}</span>
                </span>
              {/if}
            {/each}
            <div class="entry-row-actions">
              <button
                class="row-btn"
                class:star-active={row.entry.favorite}
                title={row.entry.favorite ? t(lang, "menu.unfavorite") : t(lang, "menu.favorite")}
                aria-label={accessibleActionLabel(
                  row.entry,
                  row.entry.favorite ? t(lang, "menu.unfavorite") : t(lang, "menu.favorite"),
                )}
                onclick={(event) => {
                  event.stopPropagation();
                  onfavorite(row.entry);
                }}
              >
                <AppIcon name="star" size={12} />
              </button>
              <button
                class="row-btn"
                title={t(lang, "menu.copyUsername")}
                aria-label={accessibleActionLabel(row.entry, t(lang, "menu.copyUsername"))}
                onclick={(event) => {
                  event.stopPropagation();
                  oncopyusername(row.entry);
                }}
              >
                <AppIcon name="user" size={12} />
              </button>
              <button
                class="row-btn"
                title={t(lang, "menu.copyPassword")}
                aria-label={accessibleActionLabel(row.entry, t(lang, "menu.copyPassword"))}
                onclick={(event) => {
                  event.stopPropagation();
                  oncopypassword(row.entry);
                }}
              >
                <AppIcon name="copy" size={12} />
              </button>
            </div>
          </div>
        {/if}
      {/each}
      <div
        class="virtual-spacer"
        style:height={`${bottomSpacerHeight}px`}
        role="presentation"
        aria-hidden="true"
      ></div>
    {/if}
  </div>
</div>

<style>
  .entry-list-pages {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px;
    padding: 3px 6px;
    border-bottom: 1px solid var(--border-color);
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }

  .entry-title-button {
    display: block;
    max-width: 100%;
    min-width: 0;
    padding: 0;
    border: 0;
    color: inherit;
    background: transparent;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .entry-table {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    /* Single scroll container for both axes so the vertical scrollbar hugs
     * the panel's right edge instead of the last rendered column. */
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .entry-table-head {
    position: sticky;
    top: 0;
    z-index: 1;
    display: grid;
    grid-template-columns: var(--entry-cols);
    align-items: center;
    gap: 0;
    flex: 0 0 auto;
    height: 28px;
    padding: 0;
    /* Match the scrollable content width so the header band covers every
     * column even when the grid overflows the panel. */
    width: max-content;
    min-width: 100%;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--surface-bg);
  }

  .head-icon-col {
    height: 100%;
    border-right: 1px solid var(--border-subtle);
  }

  .head-cell {
    position: relative;
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    height: 100%;
    padding: 0 8px;
    border-right: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--font-size-tiny, 10px);
    font-weight: 600;
    cursor: pointer;
    user-select: none;
  }

  .head-cell:not(.head-sortable) {
    cursor: default;
  }

  .head-cell:hover {
    color: var(--text-primary);
  }

  .head-button {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    color: inherit;
    background: transparent;
    font: inherit;
    cursor: pointer;
  }

  .head-button:hover {
    color: var(--text-primary);
  }

  .head-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sort-arrow {
    flex: 0 0 auto;
    color: var(--selection-color);
    font-size: 9px;
  }

  .resize-handle {
    position: absolute;
    top: 0;
    bottom: 0;
    right: -5px;
    z-index: 2;
    width: 10px;
    cursor: col-resize;
    touch-action: none;
  }

  .head-cell.col-dragging {
    opacity: 0.45;
    cursor: grabbing;
  }

  .head-cell.drop-before::after,
  .head-cell.drop-after::after {
    content: "";
    position: absolute;
    top: 3px;
    bottom: 3px;
    width: 2px;
    border-radius: 1px;
    background: var(--selection-color);
  }

  .head-cell.drop-before::after {
    left: -2px;
  }

  .head-cell.drop-after::after {
    right: -2px;
  }

  .head-actions {
    min-width: 0;
    height: 100%;
    padding: 0 10px;
    border-left: 1px solid var(--border-subtle);
  }

  .entry-list {
    flex: 0 0 auto;
    width: max-content;
    /* At least the full table width, so a narrow column set stretches to
     * the panel edge while a wide one overflows into the shared scroller. */
    min-width: 100%;
    overflow-anchor: none;
    padding: 0 0 16px;
  }

  .virtual-spacer {
    width: 1px;
    min-width: 1px;
    pointer-events: none;
  }

  .entry-row {
    position: relative;
    display: grid;
    grid-template-columns: var(--entry-cols);
    align-items: center;
    gap: 0;
    height: var(--entry-row-height, 30px);
    padding: 0;
    cursor: pointer;
    color: var(--row-fg, var(--text-primary));
  }

  .entry-row-color-bar {
    position: absolute;
    left: 0;
    top: 4px;
    bottom: 4px;
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--row-color);
  }

  .group-separator {
    display: flex;
    align-items: center;
    gap: 8px;
    height: var(--group-separator-height, 15px);
    width: max-content;
    min-width: 100%;
    padding: 0 10px 0 8px;
    box-sizing: border-box;
    border-bottom: 1px solid var(--border-subtle);
    color: var(--text-muted);
    background: color-mix(in srgb, var(--surface-bg) 85%, transparent);
    font-size: var(--font-size-tiny, 10px);
    font-weight: 600;
    letter-spacing: 0.02em;
    line-height: 1;
  }

  .group-separator-label {
    flex: 0 0 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .group-separator-line {
    flex: 1 1 auto;
    height: 1px;
    min-width: 24px;
    background: var(--border-subtle);
  }

  /* Entry-only parity stays stable across virtual slices and resets by group.
     The optional user color falls back to the existing semantic theme token. */
  .entry-table.zebra .entry-row.zebra-odd:not(.selected) {
    background: var(--entry-zebra-color, color-mix(in srgb, var(--card-bg) 55%, transparent));
  }

  .entry-table.zebra .entry-row.zebra-odd:not(.selected):hover {
    background: var(--hover-bg);
  }

  .entry-row:hover {
    background: var(--hover-bg);
  }

  .entry-row.selected {
    background: color-mix(in srgb, var(--selection-color) 15%, var(--hover-bg));
  }

  .entry-row-icon-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    border-right: 1px solid var(--border-subtle);
  }

  .entry-row-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    flex: 0 0 auto;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-icon-radius, 7px);
    color: var(--warning-color);
    background: var(--input-bg);
  }

  .entry-row-img {
    width: 16px;
    height: 16px;
    display: block;
    border-radius: 2px;
    object-fit: contain;
  }

  .entry-row-main {
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-width: 0;
    height: 100%;
    flex: 1;
  }

  .mobile-entry-summary {
    display: none;
  }

  .entry-row-title {
    overflow: hidden;
    color: var(--row-fg, var(--text-primary));
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .entry-row.expired-row .entry-row-title {
    color: color-mix(in srgb, var(--danger-color) 80%, var(--text-primary));
  }

  .expired-flag {
    display: inline-block;
    margin-left: 6px;
    padding: 1px 5px;
    border: 1px solid color-mix(in srgb, var(--danger-color) 40%, transparent);
    border-radius: 4px;
    color: var(--danger-color);
    background: color-mix(in srgb, var(--danger-color) 10%, transparent);
    font-size: 9px;
    line-height: 1.4;
    vertical-align: 1px;
  }

  .entry-row-sub {
    overflow: hidden;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .entry-row-col {
    display: flex;
    align-items: center;
    overflow: hidden;
    min-width: 0;
    height: 100%;
    padding: 0 8px;
    border-right: 1px solid var(--border-subtle);
    font-size: 12px;
  }

  .entry-row-col-text {
    overflow: hidden;
    min-width: 0;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .col-title {
    color: var(--text-primary);
  }

  .col-password.col-revealable {
    cursor: pointer;
    color: var(--text-faint);
  }

  .col-password.col-revealed {
    font-family: var(--font-mono, Consolas, monospace);
    color: var(--text-primary);
  }

  .col-totp {
    display: flex;
    align-items: center;
    min-width: 0;
  }

  .entry-row-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 2px;
    min-width: 0;
    height: 100%;
    padding: 0 10px;
    border-left: 1px solid var(--border-subtle);
    opacity: 0;
  }

  .entry-row:hover .entry-row-actions,
  .entry-row.selected .entry-row-actions,
  .entry-row:focus-within .entry-row-actions {
    opacity: 1;
  }

  .row-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-faint);
    background: transparent;
    cursor: pointer;
  }

  .row-btn:hover {
    color: var(--text-primary);
    background: color-mix(in srgb, var(--text-primary) 10%, transparent);
  }

  .row-btn.star-active,
  .row-btn.star-active:hover {
    color: var(--warning-color);
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 40px 20px;
    color: var(--text-faint);
    text-align: center;
  }

  .empty-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    margin-bottom: 4px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-card-radius, 9px);
    background: var(--card-bg);
  }

  .empty-state strong {
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 560;
  }

  .empty-state p {
    margin: 0;
    font-size: var(--font-size-tiny, 10px);
  }

  @media (max-width: 720px) {
    .entry-table {
      overflow-x: auto;
      scrollbar-width: thin;
      scrollbar-color: var(--scrollbar-color) transparent;
    }

    /* Opt-in full column grid on mobile: behave exactly like desktop. */
    .entry-table.show-cols .entry-table-head {
      display: grid;
    }

    .entry-table.show-cols .entry-list {
      width: max-content;
    }

    .entry-table:not(.show-cols) {
      overflow-x: hidden;
    }

    .entry-table:not(.show-cols) .entry-table-head {
      display: none;
    }

    .entry-table:not(.show-cols) .entry-list {
      width: 100%;
      overflow-x: hidden;
    }

    .entry-table:not(.show-cols) .entry-row {
      grid-template-columns: 44px minmax(0, 1fr) 100px;
      width: 100%;
      min-width: 0;
      border-bottom: 1px solid var(--border-subtle);
    }

    .entry-table:not(.show-cols) .entry-row-col {
      display: none;
    }

    .entry-table:not(.show-cols) .mobile-entry-summary {
      display: flex;
      min-width: 0;
      height: 100%;
      padding: 0 6px;
    }

    .entry-row-icon-cell,
    .mobile-entry-summary,
    .entry-row-actions {
      border: 0;
    }

    .entry-table:not(.show-cols) .entry-row-actions {
      gap: 4px;
      padding: 0 8px 0 2px;
      opacity: 1;
    }

    .row-btn {
      width: 28px;
      height: 32px;
    }
  }

  :global(body.dragging-column) {
    cursor: grabbing !important;
    user-select: none;
  }
</style>
