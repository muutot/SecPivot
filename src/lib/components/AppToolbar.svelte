<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import WindowControls from "$lib/components/WindowControls.svelte";
  import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import { canSaveDatabase, showCloseDatabaseButton } from "$lib/utils/database-actions";
  import type { ToolbarItemVisibility, ToolbarRightId, ToolbarButtonId } from "$lib/types/settings";

  interface Props {
    /** Two-way bound search text. */
    search?: string;
    /** Keep navigation and window chrome when business actions are folded. */
    showToolbar?: boolean;
    iconOnlyButtons: boolean;
    toolbarItems: ToolbarItemVisibility;
    toolbarOrder: ToolbarRightId[];
    toolbarSeparators: ToolbarRightId[];
    toolbarFullOrder?: ToolbarButtonId[];
    toolbarSides?: Record<ToolbarButtonId, "left" | "right">;
    toolbarFullSeparators?: ToolbarButtonId[];
    showWindowControls: boolean;
    busy: boolean;
    dirty: boolean;
    readOnly: boolean;
    sessionCount?: number;
    mobileNavOpen: boolean;
    detailVisible: boolean;
    showDetailOnSelect?: boolean;
    toolbarMenuOpen: boolean;
    advancedFilterActive: boolean;
    /** Visible exact-tag view, separate from typed keyword syntax. */
    tagFilterLabel?: string | null;
    ontogglenav: () => void;
    onsave: () => void;
    onsaveas: () => void;
    onclosedatabase?: () => void;
    onlock: () => void;
    onnewentry: () => void;
    onclearsearch: () => void;
    onsearchsubmit?: () => boolean;
    onsearchinput?: () => void;
    onadvancedsearch: () => void;
    ontoggledetail: () => void;
    onreport: () => void;
    onexportcsv: () => void;
    onsettings: () => void;
    ontogglemenu: (event: MouseEvent) => void;
    onsimilar?: () => void;
    onhibp?: () => void;
    onexpired?: () => void;
    onclearhistory?: () => void;
    ondbsettings?: () => void;
    onimportcsv?: () => void;
  }

  let {
    search = $bindable(""),
    showToolbar = true,
    iconOnlyButtons,
    toolbarItems,
    toolbarOrder,
    toolbarSeparators,
    toolbarFullOrder,
    toolbarSides,
    toolbarFullSeparators,
    showWindowControls,
    busy,
    dirty,
    readOnly,
    sessionCount = 1,
    mobileNavOpen,
    detailVisible,
    showDetailOnSelect = true,
    toolbarMenuOpen,
    advancedFilterActive,
    tagFilterLabel = null,
    ontogglenav,
    onsave,
    onsaveas,
    onclosedatabase,
    onlock,
    onnewentry,
    onclearsearch,
    onsearchsubmit,
    onsearchinput,
    onadvancedsearch,
    ontoggledetail,
    onreport,
    onexportcsv,
    onsettings,
    ontogglemenu,
    onsimilar,
    onhibp,
    onexpired,
    onclearhistory,
    ondbsettings,
    onimportcsv,
  }: Props = $props();

  const useFull = $derived(
    Array.isArray(toolbarFullOrder) && toolbarFullOrder.length > 0 && toolbarSides,
  );
  const fullOrder = $derived(
    (!showToolbar && !(toolbarFullOrder ?? []).includes("moreMenu")
      ? [...(toolbarFullOrder ?? []), "moreMenu"]
      : (toolbarFullOrder ?? [])) as ToolbarButtonId[],
  );
  const fullSeparators = $derived(new Set<string>((toolbarFullSeparators ?? []) as string[]));
  const sidesMap = $derived((toolbarSides ?? {}) as Record<string, "left" | "right">);
  const windowControlIds = ["windowMinimize", "windowMaximize", "windowClose"];
  function sideOf(id: ToolbarButtonId): "left" | "right" {
    return sidesMap[id] ?? (["newEntry", "save", "saveAs", "lock"].includes(id) ? "left" : "right");
  }
  function isVisible(id: string): boolean {
    if (id === "moreMenu") return true;
    if (!showToolbar && !windowControlIds.includes(id)) return false;
    if (windowControlIds.includes(id) && !showWindowControls) return false;
    return (toolbarItems as unknown as Record<string, boolean>)[id] !== false;
  }
  function visibleAfter(id: string): boolean {
    const side = sideOf(id as ToolbarButtonId);
    const ordered = fullOrder.filter((item) => sideOf(item) === side && isVisible(item));
    const index = ordered.indexOf(id as ToolbarButtonId);
    if (index === -1) return false;
    if (index < ordered.length - 1) return true;
    return side === "left" && showToolbar && showCloseDatabase && !!onclosedatabase;
  }

  let maximized = $state(false);
  const appWindow = isTauriRuntime() ? getCurrentWindow() : null;

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);
  const saveDisabled = $derived(
    busy || !canSaveDatabase({ dirty, readOnly }, s.general.disableSaveIfNotModified),
  );
  const showCloseDatabase = $derived(
    showCloseDatabaseButton(sessionCount, s.general.hideCloseDatabaseButton),
  );
  onMount(() => {
    if (!appWindow || isMobile()) return;
    const sync = (): void => {
      appWindow.isMaximized().then((v) => {
        maximized = v;
      });
    };
    sync();
    // Keep the promise: if cleanup runs before onResized resolves, the
    // then-callback still unregisters, closing the unmount race.
    const resized: Promise<() => void> = appWindow.onResized(sync);
    return () => {
      void resized.then((fn) => fn());
    };
  });
  function winMinimize(): void {
    void appWindow?.minimize().catch(() => {});
  }
  function winToggleMaximize(): void {
    void appWindow?.toggleMaximize().catch(() => {});
  }
  function winClose(): void {
    void appWindow?.close().catch(() => {});
  }

  const hasOverflow = $derived(
    !toolbarItems.newEntry ||
      !toolbarItems.save ||
      !toolbarItems.saveAs ||
      !toolbarItems.lock ||
      !toolbarItems.toggleDetail ||
      !toolbarItems.securityReport ||
      !toolbarItems.similarPasswords ||
      !toolbarItems.hibpCheck ||
      !toolbarItems.importMenu ||
      !toolbarItems.exportMenu ||
      !toolbarItems.expiredEntries ||
      !toolbarItems.clearHistory ||
      !toolbarItems.dbSettings ||
      !toolbarItems.appSettings,
  );

  let searchInputEl = $state<HTMLInputElement | null>(null);

  function revealFocusedAction(event: FocusEvent): void {
    if (event.target instanceof HTMLButtonElement) {
      event.target.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "instant" });
    }
  }

  /** Focus the search input. When `seed` is given (type-to-search), the
   *  character is appended first and the caret moves to the end, so the very
   *  first typed character is not lost. */
  export function focusSearch(seed?: string): void {
    const el = searchInputEl;
    if (!el) return;
    if (seed) {
      search += seed;
      el.value = search;
    }
    el.focus();
    const end = el.value.length;
    el.setSelectionRange(end, end);
  }
</script>

<!-- `deep` (Tauri >= 2.6) makes every non-interactive descendant part of the
     drag region, so the empty stretches between the action groups and around
     the search box move the frameless window. A bare attribute only accepts
     direct clicks on this element, which the three full-width group wrappers
     never leave. Buttons and the search input still block dragging because
     the hit-test walk stops at clickable elements. -->
<div class="toolbar" role="presentation" data-tauri-drag-region="deep">
  <div class="toolbar-left" onfocusin={revealFocusedAction}>
    <button
      class="mobile-nav-toggle"
      class:active={mobileNavOpen}
      onclick={ontogglenav}
      title={t(lang, "toolbar.groups")}
      aria-label={t(lang, "toolbar.toggleGroups")}
      aria-expanded={mobileNavOpen}
    >
      <AppIcon name="menu" size={15} />
    </button>
    {#if useFull}
      {#each fullOrder.filter((id) => sideOf(id) === "left") as id (id)}
        {#if isVisible(id)}
          {#if id === "newEntry"}
            <button
              class="tool-button primary"
              class:icon-only={iconOnlyButtons}
              onclick={onnewentry}
              title={t(lang, "toolbar.newEntry")}
            >
              <AppIcon name="plus" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.newEntryLabel")}</span
                >{/if}
            </button>
          {:else if id === "save"}
            <button
              class="tool-button"
              class:icon-only={iconOnlyButtons}
              onclick={onsave}
              disabled={saveDisabled}
              title={t(lang, "toolbar.save")}
            >
              <AppIcon name="save" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.saveLabel")}</span
                >{/if}
            </button>
          {:else if id === "saveAs"}
            <button
              class="tool-button"
              class:icon-only={iconOnlyButtons}
              onclick={onsaveas}
              title={t(lang, "toolbar.saveAs")}
            >
              <AppIcon name="copy" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.saveAsLabel")}</span
                >{/if}
            </button>
          {:else if id === "lock"}
            <button
              class="tool-button"
              class:icon-only={iconOnlyButtons}
              onclick={onlock}
              title={t(lang, "toolbar.lock")}
            >
              <AppIcon name="lock" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.lockLabel")}</span
                >{/if}
            </button>
          {:else if id === "toggleDetail"}
            <button
              class="icon-action"
              onclick={ontoggledetail}
              title={showDetailOnSelect
                ? t(lang, "toolbar.detailOn")
                : t(lang, "toolbar.detailOff")}
              aria-pressed={showDetailOnSelect}
            >
              <AppIcon name={showDetailOnSelect ? "eye" : "eye-off"} size={15} />
            </button>
          {:else if id === "securityReport"}
            <button class="icon-action" onclick={onreport} title={t(lang, "toolbar.report")}>
              <AppIcon name="shield" size={15} />
            </button>
          {:else if id === "similarPasswords"}
            <button
              class="icon-action"
              onclick={() => onsimilar?.()}
              title={t(lang, "toolbar.similar")}
            >
              <AppIcon name="shield" size={15} />
            </button>
          {:else if id === "hibpCheck"}
            <button class="icon-action" onclick={() => onhibp?.()} title={t(lang, "toolbar.hibp")}>
              <AppIcon name="globe" size={15} />
            </button>
          {:else if id === "expiredEntries"}
            <button
              class="icon-action"
              onclick={() => onexpired?.()}
              title={t(lang, "toolbar.expired")}
            >
              <AppIcon name="clock" size={15} />
            </button>
          {:else if id === "clearHistory"}
            <button
              class="icon-action"
              onclick={() => onclearhistory?.()}
              title={t(lang, "toolbar.clearHistory")}
            >
              <AppIcon name="trash" size={15} />
            </button>
          {:else if id === "importMenu"}
            <button
              class="icon-action"
              onclick={() => onimportcsv?.()}
              title={t(lang, "toolbar.import")}
            >
              <AppIcon name="upload" size={15} />
            </button>
          {:else if id === "exportMenu"}
            <button class="icon-action" onclick={onexportcsv} title={t(lang, "toolbar.exportCsv")}>
              <AppIcon name="download" size={15} />
            </button>
          {:else if id === "dbSettings"}
            <button
              class="icon-action"
              onclick={() => ondbsettings?.()}
              title={t(lang, "toolbar.dbSettings")}
            >
              <AppIcon name="database" size={15} />
            </button>
          {:else if id === "appSettings"}
            <button class="icon-action" onclick={onsettings} title={t(lang, "toolbar.settings")}>
              <AppIcon name="settings" size={16} />
            </button>
          {:else if id === "moreMenu"}
            <button
              class="icon-action"
              class:active={toolbarMenuOpen}
              onclick={ontogglemenu}
              title={t(lang, "toolbar.more")}
              aria-label={t(lang, "toolbar.more")}
              aria-haspopup="menu"
              aria-expanded={toolbarMenuOpen}
            >
              <AppIcon name="more-horizontal" size={16} />
            </button>
          {:else if id === "windowMinimize"}
            {#if showWindowControls}
              <button
                class="icon-action"
                onclick={winMinimize}
                title={t(lang, "window.minimize")}
                aria-label={t(lang, "window.minimize")}
              >
                <AppIcon name="minimize" size={13} />
              </button>
            {/if}
          {:else if id === "windowMaximize"}
            {#if showWindowControls}
              <button
                class="icon-action"
                onclick={winToggleMaximize}
                title={maximized ? t(lang, "window.restore") : t(lang, "window.maximize")}
                aria-label={maximized ? t(lang, "window.restore") : t(lang, "window.maximize")}
              >
                <AppIcon name={maximized ? "restore" : "maximize"} size={12} />
              </button>
            {/if}
          {:else if id === "windowClose"}
            {#if showWindowControls}
              <button
                class="icon-action wc-close"
                onclick={winClose}
                title={t(lang, "common.close")}
                aria-label={t(lang, "common.close")}
              >
                <AppIcon name="x" size={13} />
              </button>
            {/if}
          {/if}
          {#if fullSeparators.has(id) && visibleAfter(id)}
            <span class="toolbar-divider" aria-hidden="true"></span>
          {/if}
        {/if}
      {/each}
    {:else if showToolbar}
      <button
        class="tool-button primary"
        class:icon-only={iconOnlyButtons}
        onclick={onnewentry}
        title={t(lang, "toolbar.newEntry")}
      >
        <AppIcon name="plus" size={14} />
        {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.newEntryLabel")}</span>{/if}
      </button>
      <button
        class="tool-button"
        class:icon-only={iconOnlyButtons}
        onclick={onsave}
        disabled={saveDisabled}
        title={t(lang, "toolbar.save")}
      >
        <AppIcon name="save" size={14} />
        {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.saveLabel")}</span>{/if}
      </button>
      {#if toolbarItems.saveAs}
        <button
          class="tool-button"
          class:icon-only={iconOnlyButtons}
          onclick={onsaveas}
          title={t(lang, "toolbar.saveAs")}
        >
          <AppIcon name="copy" size={14} />
          {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.saveAsLabel")}</span>{/if}
        </button>
      {/if}
      <span class="toolbar-divider" aria-hidden="true"></span>
      <button
        class="tool-button"
        class:icon-only={iconOnlyButtons}
        onclick={onlock}
        title={t(lang, "toolbar.lock")}
      >
        <AppIcon name="lock" size={14} />
        {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.lockLabel")}</span>{/if}
      </button>
    {/if}
    {#if showToolbar && showCloseDatabase && onclosedatabase}
      <button
        type="button"
        class="tool-button"
        class:icon-only={iconOnlyButtons}
        onclick={onclosedatabase}
        disabled={busy}
        title={t(lang, "toolbar.closeDatabase")}
        aria-label={t(lang, "toolbar.closeDatabase")}
      >
        <AppIcon name="x" size={14} />
        {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.closeDatabaseLabel")}</span
          >{/if}
      </button>
    {/if}
  </div>

  <div class="toolbar-center">
    <div class="search-box">
      <span class="search-icon"><AppIcon name="search" size={13} /></span>
      <input
        class="search-input"
        type="search"
        placeholder={tagFilterLabel ?? t(lang, "toolbar.search")}
        bind:value={search}
        bind:this={searchInputEl}
        aria-label={tagFilterLabel ?? t(lang, "toolbar.searchEntries")}
        title={tagFilterLabel ?? undefined}
        oninput={() => onsearchinput?.()}
        onkeydown={(event) => {
          if (
            event.key === "Enter" &&
            !event.isComposing &&
            !event.ctrlKey &&
            !event.metaKey &&
            !event.altKey &&
            !event.shiftKey &&
            onsearchsubmit?.()
          )
            event.preventDefault();
        }}
      />
      {#if search || tagFilterLabel}
        <button
          class="clear-button"
          onclick={onclearsearch}
          aria-label={t(lang, "toolbar.clearSearch")}>×</button
        >
      {/if}
      <button
        class="filter-button"
        class:active={advancedFilterActive}
        onclick={onadvancedsearch}
        title={t(lang, "toolbar.advancedSearch")}
        aria-label={t(lang, "toolbar.advancedSearch")}
      >
        <AppIcon name="sliders" size={13} />
      </button>
    </div>
  </div>

  <div class="toolbar-right" onfocusin={revealFocusedAction}>
    {#if readOnly}
      <span class="readonly-badge" title={t(lang, "toolbar.readonlyTitle")}
        >{t(lang, "toolbar.readonly")}</span
      >
    {/if}
    {#if useFull}
      {#each fullOrder.filter((id) => sideOf(id) === "right") as id (id)}
        {#if isVisible(id)}
          {#if id === "toggleDetail"}
            <button
              class="icon-action"
              onclick={ontoggledetail}
              title={showDetailOnSelect
                ? t(lang, "toolbar.detailOn")
                : t(lang, "toolbar.detailOff")}
              aria-pressed={showDetailOnSelect}
            >
              <AppIcon name={showDetailOnSelect ? "eye" : "eye-off"} size={15} />
            </button>
          {:else if id === "securityReport"}
            <button class="icon-action" onclick={onreport} title={t(lang, "toolbar.report")}>
              <AppIcon name="shield" size={15} />
            </button>
          {:else if id === "similarPasswords"}
            <button
              class="icon-action"
              onclick={() => onsimilar?.()}
              title={t(lang, "toolbar.similar")}
            >
              <AppIcon name="shield" size={15} />
            </button>
          {:else if id === "hibpCheck"}
            <button class="icon-action" onclick={() => onhibp?.()} title={t(lang, "toolbar.hibp")}>
              <AppIcon name="globe" size={15} />
            </button>
          {:else if id === "expiredEntries"}
            <button
              class="icon-action"
              onclick={() => onexpired?.()}
              title={t(lang, "toolbar.expired")}
            >
              <AppIcon name="clock" size={15} />
            </button>
          {:else if id === "clearHistory"}
            <button
              class="icon-action"
              onclick={() => onclearhistory?.()}
              title={t(lang, "toolbar.clearHistory")}
            >
              <AppIcon name="trash" size={15} />
            </button>
          {:else if id === "importMenu"}
            <button
              class="icon-action"
              onclick={() => onimportcsv?.()}
              title={t(lang, "toolbar.import")}
            >
              <AppIcon name="upload" size={15} />
            </button>
          {:else if id === "exportMenu"}
            <button class="icon-action" onclick={onexportcsv} title={t(lang, "toolbar.exportCsv")}>
              <AppIcon name="download" size={15} />
            </button>
          {:else if id === "dbSettings"}
            <button
              class="icon-action"
              onclick={() => ondbsettings?.()}
              title={t(lang, "toolbar.dbSettings")}
            >
              <AppIcon name="database" size={15} />
            </button>
          {:else if id === "appSettings"}
            <button class="icon-action" onclick={onsettings} title={t(lang, "toolbar.settings")}>
              <AppIcon name="settings" size={16} />
            </button>
          {:else if id === "moreMenu"}
            <button
              class="icon-action"
              class:active={toolbarMenuOpen}
              onclick={ontogglemenu}
              title={t(lang, "toolbar.more")}
              aria-label={t(lang, "toolbar.more")}
              aria-haspopup="menu"
              aria-expanded={toolbarMenuOpen}
            >
              <AppIcon name="more-horizontal" size={16} />
            </button>
          {:else if id === "windowMinimize"}
            {#if showWindowControls}
              <button
                class="icon-action"
                onclick={winMinimize}
                title={t(lang, "window.minimize")}
                aria-label={t(lang, "window.minimize")}
              >
                <AppIcon name="minimize" size={13} />
              </button>
            {/if}
          {:else if id === "windowMaximize"}
            {#if showWindowControls}
              <button
                class="icon-action"
                onclick={winToggleMaximize}
                title={maximized ? t(lang, "window.restore") : t(lang, "window.maximize")}
                aria-label={maximized ? t(lang, "window.restore") : t(lang, "window.maximize")}
              >
                <AppIcon name={maximized ? "restore" : "maximize"} size={12} />
              </button>
            {/if}
          {:else if id === "windowClose"}
            {#if showWindowControls}
              <button
                class="icon-action wc-close"
                onclick={winClose}
                title={t(lang, "common.close")}
                aria-label={t(lang, "common.close")}
              >
                <AppIcon name="x" size={13} />
              </button>
            {/if}
          {:else if id === "newEntry"}
            <button
              class="tool-button primary"
              class:icon-only={iconOnlyButtons}
              onclick={onnewentry}
              title={t(lang, "toolbar.newEntry")}
            >
              <AppIcon name="plus" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.newEntryLabel")}</span
                >{/if}
            </button>
          {:else if id === "save"}
            <button
              class="tool-button"
              class:icon-only={iconOnlyButtons}
              onclick={onsave}
              disabled={saveDisabled}
              title={t(lang, "toolbar.save")}
            >
              <AppIcon name="save" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.saveLabel")}</span
                >{/if}
            </button>
          {:else if id === "saveAs"}
            <button
              class="tool-button"
              class:icon-only={iconOnlyButtons}
              onclick={onsaveas}
              title={t(lang, "toolbar.saveAs")}
            >
              <AppIcon name="copy" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.saveAsLabel")}</span
                >{/if}
            </button>
          {:else if id === "lock"}
            <button
              class="tool-button"
              class:icon-only={iconOnlyButtons}
              onclick={onlock}
              title={t(lang, "toolbar.lock")}
            >
              <AppIcon name="lock" size={14} />
              {#if !iconOnlyButtons}<span class="btn-label">{t(lang, "toolbar.lockLabel")}</span
                >{/if}
            </button>
          {/if}
          {#if fullSeparators.has(id) && visibleAfter(id)}
            <span class="toolbar-divider" aria-hidden="true"></span>
          {/if}
        {/if}
      {/each}
    {:else}
      {#each toolbarOrder as id (id)}
        {#if showToolbar && (toolbarItems as unknown as Record<string, boolean>)[id]}
          {#if id === "toggleDetail"}
            <button
              class="icon-action"
              onclick={ontoggledetail}
              title={showDetailOnSelect
                ? t(lang, "toolbar.detailOn")
                : t(lang, "toolbar.detailOff")}
              aria-pressed={showDetailOnSelect}
            >
              <AppIcon name={showDetailOnSelect ? "eye" : "eye-off"} size={15} />
            </button>
          {:else if id === "securityReport"}
            <button class="icon-action" onclick={onreport} title={t(lang, "toolbar.report")}>
              <AppIcon name="shield" size={15} />
            </button>
          {:else if id === "similarPasswords"}
            <button
              class="icon-action"
              onclick={() => onsimilar?.()}
              title={t(lang, "toolbar.similar")}
            >
              <AppIcon name="shield" size={15} />
            </button>
          {:else if id === "hibpCheck"}
            <button class="icon-action" onclick={() => onhibp?.()} title={t(lang, "toolbar.hibp")}>
              <AppIcon name="globe" size={15} />
            </button>
          {:else if id === "expiredEntries"}
            <button
              class="icon-action"
              onclick={() => onexpired?.()}
              title={t(lang, "toolbar.expired")}
            >
              <AppIcon name="clock" size={15} />
            </button>
          {:else if id === "clearHistory"}
            <button
              class="icon-action"
              onclick={() => onclearhistory?.()}
              title={t(lang, "toolbar.clearHistory")}
            >
              <AppIcon name="trash" size={15} />
            </button>
          {:else if id === "importMenu"}
            <button
              class="icon-action"
              onclick={() => onimportcsv?.()}
              title={t(lang, "toolbar.import")}
            >
              <AppIcon name="upload" size={15} />
            </button>
          {:else if id === "exportMenu"}
            <button class="icon-action" onclick={onexportcsv} title={t(lang, "toolbar.exportCsv")}>
              <AppIcon name="download" size={15} />
            </button>
          {:else if id === "dbSettings"}
            <button
              class="icon-action"
              onclick={() => ondbsettings?.()}
              title={t(lang, "toolbar.dbSettings")}
            >
              <AppIcon name="database" size={15} />
            </button>
          {:else if id === "appSettings"}
            <button class="icon-action" onclick={onsettings} title={t(lang, "toolbar.settings")}>
              <AppIcon name="settings" size={16} />
            </button>
          {/if}
          {#if (toolbarSeparators as unknown as string[]).includes(id)}
            <span class="toolbar-divider" aria-hidden="true"></span>
          {/if}
        {/if}
      {/each}
      {#if !showToolbar || hasOverflow}
        <button
          class="icon-action"
          class:active={toolbarMenuOpen}
          onclick={ontogglemenu}
          title={t(lang, "toolbar.more")}
          aria-label={t(lang, "toolbar.more")}
          aria-haspopup="menu"
          aria-expanded={toolbarMenuOpen}
        >
          <AppIcon name="more-horizontal" size={16} />
        </button>
      {/if}
    {/if}
    {#if showWindowControls && !useFull}
      <span class="toolbar-divider" aria-hidden="true"></span>
      <WindowControls
        variant="toolbar"
        showMinimize={toolbarItems.windowMinimize}
        showMaximize={toolbarItems.windowMaximize}
        showClose={toolbarItems.windowClose}
      />
    {/if}
  </div>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 14px;
    border-top: 1px solid var(--border-subtle);
    border-bottom: 1px solid var(--border-subtle);
    background: var(--glass-sidebar-fill, transparent);
    backdrop-filter: var(--glass-filter, none);
    box-shadow: inset 0 1px 0 var(--glass-rim, transparent);
  }

  .toolbar-divider {
    width: 1px;
    height: 18px;
    flex: 0 0 auto;
    background: var(--border-subtle);
  }

  .toolbar-left,
  .toolbar-center,
  .toolbar-right {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .toolbar-center {
    flex: 1;
    justify-content: center;
    min-width: min(160px, 100%);
  }

  .toolbar-left,
  .toolbar-right {
    max-width: 100%;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .toolbar-left button:focus-visible,
  .toolbar-right button:focus-visible {
    outline-offset: -2px;
  }

  .search-box {
    display: flex;
    align-items: center;
    gap: 6px;
    width: min(340px, 100%);
    height: 28px;
    padding: 0 9px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--input-bg);
  }

  .search-box:focus-within {
    border-color: var(--selection-color);
  }

  .search-icon {
    display: inline-flex;
    color: var(--text-faint);
  }

  .search-input {
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    outline: none;
    color: var(--text-primary);
    background: transparent;
    font-size: var(--font-size-secondary, 11px);
  }

  .search-input::placeholder {
    color: var(--placeholder-color);
  }

  .search-input::-webkit-search-cancel-button {
    display: none;
  }

  .clear-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    color: var(--text-muted);
    background: transparent;
    font-size: 13px;
    line-height: 1;
    cursor: pointer;
  }

  .clear-button:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .filter-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    flex: 0 0 auto;
    padding: 0;
    border: 0;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-faint);
    background: transparent;
    cursor: pointer;
  }

  .filter-button:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .filter-button.active {
    color: var(--selection-color);
  }

  .icon-action {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    flex: 0 0 auto;
    padding: 0;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--card-bg);
    cursor: pointer;
  }

  .icon-action:hover,
  .icon-action.active {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .icon-action.wc-close:hover {
    color: #ffffff;
    background: var(--danger-color);
    border-color: var(--danger-color);
  }

  .tool-button {
    display: inline-flex;
    align-items: center;
    flex: 0 0 auto;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-secondary);
    background: var(--card-bg);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .tool-button:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .tool-button:disabled {
    cursor: not-allowed;
    opacity: 0.55;
  }

  .tool-button.icon-only {
    justify-content: center;
    width: 28px;
    padding: 0;
  }

  .readonly-badge {
    flex: 0 0 auto;
    padding: 2px 7px;
    border: 1px solid color-mix(in srgb, var(--danger-color) 45%, transparent);
    border-radius: 10px;
    color: var(--danger-color);
    font-size: var(--font-size-tiny, 10px);
  }

  .mobile-nav-toggle {
    display: none;
  }

  @media (max-width: 720px) {
    .toolbar {
      gap: 6px;
      padding: 6px 8px;
    }

    .tool-button {
      width: 28px;
      padding: 0;
      justify-content: center;
    }

    .tool-button .btn-label {
      display: none;
    }

    .tool-button.primary {
      width: 28px;
      padding: 0;
      justify-content: center;
    }
    .toolbar-center {
      flex: 1;
      justify-content: flex-start;
    }

    .search-box {
      width: 100%;
    }

    .mobile-nav-toggle {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 28px;
      height: 28px;
      flex: 0 0 auto;
      padding: 0;
      border: 1px solid var(--border-color);
      border-radius: var(--settings-control-radius, 6px);
      color: var(--text-muted);
      background: var(--card-bg);
      cursor: pointer;
    }

    .mobile-nav-toggle:hover,
    .mobile-nav-toggle.active {
      color: var(--text-primary);
      background: var(--hover-bg);
    }
  }

  @media (max-width: 420px) {
    .toolbar {
      display: grid;
      grid-template-columns: minmax(160px, 1fr) minmax(0, max-content);
      grid-template-areas:
        "primary primary"
        "search secondary";
      align-items: center;
    }

    .toolbar-left {
      grid-area: primary;
      justify-self: start;
    }

    .toolbar-center {
      grid-area: search;
      width: 100%;
    }

    .toolbar-right {
      grid-area: secondary;
      justify-self: end;
    }

    .toolbar-divider {
      display: none;
    }

    .mobile-nav-toggle,
    .tool-button,
    .tool-button.primary,
    .icon-action {
      width: 32px;
      height: 32px;
    }

    .search-box {
      height: 32px;
    }
  }
</style>
