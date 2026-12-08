<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import type {
    VaultEntry,
    HistoryVersion,
    HistoryEntryPropertyPair,
    HistoryItemChange,
    CustomField,
    AttachmentInfo,
    WebsiteMode,
  } from "$lib/types/vault";
  import { formatLocalDateTime } from "$lib/utils/date";
  import { historyTimeRows } from "$lib/utils/history-times";
  import { formatBytes } from "$lib/utils/format";
  import { vault } from "$lib/services/vault";
  import { showTip } from "$lib/services/tips";
  import { KeyedViewGuard } from "$lib/utils/session-state";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import HistoryIconPreview from "$lib/components/HistoryIconPreview.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import { HistoryRuleView, initialHistoryRuleView } from "$lib/utils/history-rule-view";

  import Button from "$lib/components/templates/action/Button.svelte";
  interface Props {
    entry: VaultEntry;
    version: HistoryVersion;
    sessionId: string;
    /** Image metadata belonging to the same source as entry and version. */
    customIcons?: Readonly<Record<string, string>>;
    onclose: () => void;
  }

  let { entry, version, sessionId, onclose, customIcons = {} }: Props = $props();

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);
  const dateLocale = $derived(lang === "en" ? "en-US" : "zh-CN");

  let revealedFields = $state<Record<string, boolean>>(Object.create(null));
  let fetchedValues = $state<Record<string, string>>(Object.create(null));
  const secretView = new KeyedViewGuard();
  const pendingFields = new Map<string, symbol>();
  let alive = true;
  let propertyPair = $state<HistoryEntryPropertyPair | null>(null);
  let propertiesVisible = $state(false);
  let propertiesLoading = $state(false);
  let propertiesError = $state(false);
  let pendingProperties: symbol | null = null;

  function clearProperties(): void {
    pendingProperties = null;
    propertyPair = null;
    propertiesVisible = false;
    propertiesLoading = false;
    propertiesError = false;
    showCurrent.autoType = false;
    showCurrent.overrideUrl = false;
  }

  function clearSecrets(): void {
    clearProperties();
    secretView.activate(null);
    pendingFields.clear();
    revealedFields = Object.create(null);
    fetchedValues = Object.create(null);
  }

  $effect(() => {
    const origin = sessionId;
    const snapshot = entry;
    const selected = version;
    const key = JSON.stringify([origin, snapshot.uuid, selected.index, selected.selectionToken]);
    const reset = () => {
      clearSecrets();
      if (alive && vault.getActiveSessionId() === origin) secretView.activate(key);
    };
    // Store callbacks run synchronously, preserving transitions that Svelte
    // may batch (including A-to-B-to-A and same-entry snapshot replacement).
    const unsubscribeActive = vault.activeId.subscribe(() => untrack(reset));
    const unsubscribeState = vault.subscribe(() => untrack(reset));
    return () => {
      unsubscribeActive();
      unsubscribeState();
      clearSecrets();
    };
  });
  onDestroy(() => {
    alive = false;
    clearSecrets();
  });
  /** Per-field toggle: true shows the current-entry value instead of the
   * historical version value. */
  let showCurrent = $state<Record<string, boolean>>({});
  type HistoryTab = "fields" | "meta" | "properties" | "custom" | "data" | "attachments";
  let activeTab = $state<HistoryTab>("fields");
  function switchTab(tab: HistoryTab): void {
    if (tab !== activeTab) clearProperties();
    activeTab = tab;
  }
  const viewedAutoType = $derived(
    (showCurrent.autoType ? propertyPair?.current : propertyPair?.version)?.autoType,
  );
  const viewedOverrideUrl = $derived(
    (showCurrent.overrideUrl ? propertyPair?.current : propertyPair?.version)?.overrideUrl,
  );

  async function loadProperties(): Promise<void> {
    if (!alive || activeTab !== "properties" || pendingProperties) return;
    const origin = sessionId;
    const view = secretView.capture();
    const epoch = vault.getSessionEpoch(origin);
    if (!view || !epoch || vault.getActiveSessionId() !== origin) return;
    const snapshot = entry;
    const selected = version;
    const uuid = snapshot.uuid;
    const selection = { index: selected.index, selectionToken: selected.selectionToken };
    const operation = Symbol();
    pendingProperties = operation;
    propertyPair = null;
    propertiesVisible = true;
    propertiesLoading = true;
    propertiesError = false;
    const isCurrent = () =>
      alive &&
      activeTab === "properties" &&
      secretView.isCurrent(view) &&
      pendingProperties === operation &&
      sessionId === origin &&
      vault.getActiveSessionId() === origin &&
      vault.getSessionEpoch(origin) === epoch &&
      entry === snapshot &&
      entry.uuid === uuid &&
      version === selected &&
      version.index === selection.index &&
      version.selectionToken === selection.selectionToken;
    try {
      const pair = await vault.callInSession(origin, () =>
        vault.getHistoryEntryProperties(uuid, selection),
      );
      if (isCurrent()) propertyPair = pair;
    } catch {
      if (isCurrent()) propertiesError = true;
    } finally {
      if (pendingProperties === operation) {
        pendingProperties = null;
        propertiesLoading = false;
      }
    }
  }

  function viewProperties(): void {
    if (propertiesVisible) clearProperties();
    else void loadProperties();
  }

  function propertyText(value: string | null): string {
    if (value === null) return t(lang, "history.notRecorded");
    return value === "" ? t(lang, "history.emptyValue") : value;
  }
  let ruleView = $state(initialHistoryRuleView());
  let ruleController: HistoryRuleView | null = null;

  $effect(() => {
    const origin = sessionId;
    const uuid = entry.uuid;
    const selection = { index: version.index, selectionToken: version.selectionToken };
    untrack(() => {
      showCurrent.websiteRules = false;
      showCurrent.foregroundColor = false;
      showCurrent.color = false;
      for (const key of Object.keys(showCurrent)) {
        if (key.startsWith("time:")) delete showCurrent[key];
      }
      ruleView = initialHistoryRuleView();
    });
    const controller = new HistoryRuleView(
      (source) =>
        vault.callInSession(origin, () => vault.getHistoryWebsiteRules(uuid, selection, source)),
      (state) => {
        ruleView = state;
      },
      () =>
        sessionId === origin &&
        entry.uuid === uuid &&
        version.index === selection.index &&
        version.selectionToken === selection.selectionToken,
    );
    ruleController = controller;
    return () => {
      controller.dispose();
      if (ruleController === controller) ruleController = null;
    };
  });
  onDestroy(() => ruleController?.dispose());

  function viewRules(): void {
    if (ruleView.visible) ruleController?.hide();
    else void ruleController?.load(showCurrent.websiteRules ? "current" : "version");
  }

  function ruleModeLabel(mode: WebsiteMode): string {
    if (mode === "host") return t(lang, "editor.websiteHost");
    if (mode === "site")
      return t(lang, ruleView.value?.bitwarden ? "io.bitwardenDomain" : "editor.websiteSite");
    if (mode === "exact") return t(lang, "editor.websiteExact");
    if (mode === "prefix") return t(lang, "editor.websitePrefix");
    if (mode === "regex") return t(lang, "editor.websiteRegex");
    return t(lang, "editor.websiteNever");
  }

  function toggleValue(key: string): void {
    showCurrent[key] = !showCurrent[key];
    if (key === "websiteRules" && ruleView.visible) {
      void ruleController?.load(showCurrent.websiteRules ? "current" : "version");
    }
  }

  // Change flags come from the backend diff, which sees the password and
  // protected custom-field values that never reach the renderer.
  const diff = $derived(version.diff);
  const autoTypeDiff = $derived(diff.autoType === true);
  const overrideUrlDiff = $derived(diff.overrideUrl === true);

  const titleDiff = $derived(diff.title);
  const usernameDiff = $derived(diff.username);
  const urlDiff = $derived(diff.url);
  const notesDiff = $derived(diff.notes);
  const expiresDiff = $derived(diff.expires);
  const tagsDiff = $derived(diff.tags);
  const hasTotpDiff = $derived(diff.hasTotp);
  const iconDiff = $derived(diff.icon);
  const viewedIcon = $derived(showCurrent.icon ? entry : version);
  const colorDiff = $derived(diff.color);
  const backgroundColor = $derived(
    (showCurrent.color ? version.currentColor : version.color) ?? null,
  );
  const foregroundColorDiff = $derived(diff.foregroundColor === true);
  const foregroundColor = $derived(
    (showCurrent.foregroundColor ? version.currentForegroundColor : version.foregroundColor) ??
      null,
  );
  const qualityCheckDiff = $derived(diff.qualityCheck);
  const websiteRulesDiff = $derived(diff.websiteRules === true);
  const linkedFieldsDiff = $derived(diff.linkedFields === true);
  const favoriteDiff = $derived(diff.favorite);
  const passwordDiff = $derived(diff.password);
  const timeRows = $derived(historyTimeRows(version.times, version.currentTimes));
  const timeDiffCount = $derived(timeRows.filter((row) => row.changed).length);

  const fieldsGroupDiff = $derived(
    titleDiff || usernameDiff || expiresDiff || urlDiff || notesDiff || tagsDiff || passwordDiff,
  );
  const metaGroupDiff = $derived(
    hasTotpDiff ||
      iconDiff ||
      favoriteDiff ||
      qualityCheckDiff ||
      colorDiff ||
      foregroundColorDiff ||
      websiteRulesDiff ||
      linkedFieldsDiff ||
      timeDiffCount > 0,
  );

  type FieldChange = "unchanged" | "added" | "removed" | "modified";

  /** Change flag for one named item from the backend diff lists. */
  function changeOf(changes: HistoryItemChange[], name: string): FieldChange {
    const found = changes.find((c) => c.name === name);
    return (found?.change as FieldChange) ?? "unchanged";
  }

  interface CustomFieldRow {
    name: string;
    change: FieldChange;
    value: string;
    protected: boolean;
    /** True when the value must be fetched on demand (a protected field that
     * only exists in the current snapshot, where protected values are absent). */
    fetchable: boolean;
    /** Current-entry counterpart value for the value toggle, when available. */
    currentValue?: string;
    currentProtected?: boolean;
  }

  /** Union of the version's and the current entry's custom fields, tagged with
   * the backend's per-field change flags. */
  const customFieldRows = $derived.by<CustomFieldRow[]>(() => {
    const currentByName = new Map((entry.customFields ?? []).map((f) => [f.name, f]));
    const versionByName = new Map(version.customFields.map((f) => [f.name, f]));
    const rows: CustomFieldRow[] = [];
    for (const [name, vf] of versionByName) {
      const cf = currentByName.get(name);
      rows.push({
        name,
        change: changeOf(diff.customFields, name),
        value: vf.value,
        protected: vf.protected ?? false,
        fetchable: false,
        currentValue: cf?.value,
        currentProtected: cf?.protected ?? false,
      });
    }
    for (const [name, cf] of currentByName) {
      if (!versionByName.has(name)) {
        rows.push({
          name,
          change: changeOf(diff.customFields, name),
          value: cf.value,
          protected: cf.protected ?? false,
          fetchable: cf.protected ?? false,
        });
      }
    }
    rows.sort((a, b) => a.name.localeCompare(b.name));
    return rows.filter((r) => r.name !== "KPRPC JSON");
  });

  const customFieldChangedCount = $derived(
    customFieldRows.filter((r) => r.change !== "unchanged").length,
  );

  interface AttachmentRow {
    name: string;
    size: number;
    /** Current-entry counterpart of `size` for the value toggle. */
    currentSize?: number;
    change: FieldChange;
  }

  /** Union of the version's and the current entry's attachments, tagged with
   * the backend's per-item change flags. */
  const attachmentRows = $derived.by<AttachmentRow[]>(() => {
    const currentByName = new Map((entry.attachments ?? []).map((a) => [a.name, a]));
    const versionByName = new Map(version.attachments.map((a) => [a.name, a]));
    const rows: AttachmentRow[] = [];
    for (const [name, va] of versionByName) {
      const ca = currentByName.get(name);
      rows.push({
        name,
        size: va.size,
        currentSize: ca?.size,
        change: changeOf(diff.attachments, name),
      });
    }
    for (const [name, ca] of currentByName) {
      if (!versionByName.has(name)) {
        rows.push({ name, size: ca.size, change: changeOf(diff.attachments, name) });
      }
    }
    rows.sort((a, b) => a.name.localeCompare(b.name));
    return rows;
  });

  const attachmentChangedCount = $derived(
    attachmentRows.filter((r) => r.change !== "unchanged").length,
  );

  interface CustomDataRow {
    key: string;
    change: FieldChange;
    label: string;
    /** Current-entry counterpart of `label` for the value toggle. */
    currentLabel?: string;
  }

  /** Union of the version's and the current entry's `CustomData` items, tagged
   * with the backend's per-key change flags. */
  const customDataRows = $derived.by<CustomDataRow[]>(() => {
    const label = (item: { value?: string; binary?: string; modified?: string }) =>
      item.binary !== undefined
        ? t(lang, "history.binaryBytes", { bytes: item.binary.length })
        : (item.value ?? "—");
    const currentByName = new Map((entry.customData ?? []).map((item) => [item.key, label(item)]));
    const versionByName = new Map(
      (version.customData ?? []).map((item) => [item.key, label(item)]),
    );
    const rows: CustomDataRow[] = [];
    for (const [key, value] of versionByName) {
      rows.push({
        key,
        change: changeOf(diff.customData, key),
        label: value,
        currentLabel: currentByName.get(key),
      });
    }
    for (const [key, value] of currentByName) {
      if (!versionByName.has(key)) {
        rows.push({ key, change: changeOf(diff.customData, key), label: value });
      }
    }
    rows.sort((a, b) => a.key.localeCompare(b.key));
    return rows;
  });

  const customDataChangedCount = $derived(
    customDataRows.filter((r) => r.change !== "unchanged").length,
  );

  const totalDiffs = $derived(
    (titleDiff ? 1 : 0) +
      (usernameDiff ? 1 : 0) +
      (passwordDiff ? 1 : 0) +
      (urlDiff ? 1 : 0) +
      (notesDiff ? 1 : 0) +
      (timeRows.length ? timeDiffCount : expiresDiff ? 1 : 0) +
      (tagsDiff ? 1 : 0) +
      (hasTotpDiff ? 1 : 0) +
      (iconDiff ? 1 : 0) +
      (colorDiff ? 1 : 0) +
      (foregroundColorDiff ? 1 : 0) +
      (qualityCheckDiff ? 1 : 0) +
      (favoriteDiff ? 1 : 0) +
      (websiteRulesDiff ? 1 : 0) +
      (linkedFieldsDiff ? 1 : 0) +
      (autoTypeDiff ? 1 : 0) +
      (overrideUrlDiff ? 1 : 0) +
      customFieldChangedCount +
      customDataChangedCount +
      attachmentChangedCount,
  );

  function badgeLabel(change: FieldChange): string | null {
    if (change === "added") return t(lang, "history.added");
    if (change === "removed") return t(lang, "history.removed");
    if (change === "modified") return t(lang, "history.changed");
    return null;
  }

  function fmtDate(value: string | null | undefined): string {
    return value ? formatLocalDateTime(value, dateLocale) : t(lang, "history.none");
  }

  function timeValue(value: string | boolean | null, date: boolean): string {
    if (value === null) return t(lang, "history.notRecorded");
    if (typeof value === "boolean") return t(lang, value ? "history.enabled" : "history.disabled");
    return date ? formatLocalDateTime(value, dateLocale) : value;
  }

  function fieldTipValue(value: string | undefined, isProtected: boolean | undefined): string {
    if (isProtected) return t(lang, "history.protected");
    return value || "—";
  }

  function iconLabel(e: { icon?: number; customIcon?: string }): string {
    if (e.customIcon) {
      return e.icon !== undefined
        ? t(lang, "history.iconCustomFallback", { icon: e.icon })
        : t(lang, "history.iconCustom");
    }
    return e.icon !== undefined
      ? t(lang, "history.iconBuiltin", { icon: e.icon })
      : t(lang, "history.iconDefault");
  }

  function iconTitle(e: { icon?: number; customIcon?: string }): string {
    const label = iconLabel(e);
    return e.customIcon ? `${label} · ${e.customIcon}` : label;
  }

  function iconImage(e: { customIcon?: string }): string | undefined {
    const uuid = e.customIcon;
    if (!uuid || !Object.hasOwn(customIcons, uuid)) return undefined;
    const image = customIcons[uuid];
    return typeof image === "string" && image.length > 0 ? image : undefined;
  }

  async function toggleReveal(row: CustomFieldRow): Promise<void> {
    // Only the current entry's protected values are fetchable on demand;
    // historical snapshots never carry their plaintext (server-side policy).
    if (!alive || !row.protected || !row.fetchable || !customFieldRows.includes(row)) return;
    const origin = sessionId;
    const view = secretView.capture();
    const epoch = vault.getSessionEpoch(origin);
    if (!view || !epoch || vault.getActiveSessionId() !== origin) return;
    if (revealedFields[row.name]) {
      const revealed = Object.assign(Object.create(null), revealedFields);
      const fetched = Object.assign(Object.create(null), fetchedValues);
      delete revealed[row.name];
      delete fetched[row.name];
      revealedFields = revealed;
      fetchedValues = fetched;
      return;
    }
    if (pendingFields.has(row.name)) return;
    const snapshot = entry;
    const selected = version;
    const uuid = snapshot.uuid;
    const index = selected.index;
    const selectionToken = selected.selectionToken;
    const operation = Symbol();
    pendingFields.set(row.name, operation);
    const isCurrent = () =>
      alive &&
      secretView.isCurrent(view) &&
      pendingFields.get(row.name) === operation &&
      sessionId === origin &&
      vault.getActiveSessionId() === origin &&
      vault.getSessionEpoch(origin) === epoch &&
      entry === snapshot &&
      entry.uuid === uuid &&
      version === selected &&
      version.index === index &&
      version.selectionToken === selectionToken &&
      customFieldRows.includes(row);
    try {
      const value = await vault.callInSession(origin, () =>
        vault.getCustomFieldValue(uuid, row.name),
      );
      if (!isCurrent() || value === null) return;
      // Null-prototype records are not deeply proxied by Svelte; replacing
      // them both preserves literal keys and publishes reveal/hide changes.
      fetchedValues = Object.assign(Object.create(null), fetchedValues, { [row.name]: value });
      revealedFields = Object.assign(Object.create(null), revealedFields, { [row.name]: true });
    } catch {
      if (isCurrent()) showTip(t(lang, "detail.opFailed"), "error");
    } finally {
      if (pendingFields.get(row.name) === operation) pendingFields.delete(row.name);
    }
  }
</script>

<ModalShell
  title={t(lang, "history.title")}
  description={`${version.modified ? formatLocalDateTime(version.modified, dateLocale) : t(lang, "detail.unknownTime")}${totalDiffs > 0 ? ` · ${t(lang, "history.diffs", { count: totalDiffs })}` : ""}`}
  size="large"
  scrollable
  closeOnEscape
  {onclose}
>
  {#snippet icon()}<AppIcon name="clock" size={18} />{/snippet}
  {#snippet children()}
    <div
      class="editor-tabs"
      role="tablist"
      aria-label={t(lang, "history.tabs")}
      onfocusin={(event) => {
        if (event.target instanceof HTMLElement)
          event.target.scrollIntoView({ block: "nearest", inline: "nearest" });
      }}
    >
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "fields"}
        aria-selected={activeTab === "fields"}
        onclick={() => switchTab("fields")}
      >
        {t(lang, "detail.tabFields")}{#if fieldsGroupDiff}<span
            class="tab-dot"
            title={t(lang, "history.hasChanges")}
          ></span>{/if}
      </button>
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "meta"}
        aria-selected={activeTab === "meta"}
        onclick={() => switchTab("meta")}
      >
        {t(lang, "detail.tabMeta")}{#if metaGroupDiff}<span
            class="tab-dot"
            title={t(lang, "history.hasChanges")}
          ></span>{/if}
      </button>
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "custom"}
        aria-selected={activeTab === "custom"}
        onclick={() => switchTab("custom")}
      >
        {t(
          lang,
          "editor.customFields",
        )}{#if customFieldRows.length}({customFieldRows.length}){/if}{#if customFieldChangedCount > 0}<span
            class="tab-dot"
            title={t(lang, "history.hasChanges")}
          ></span>{/if}
      </button>
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "data"}
        aria-selected={activeTab === "data"}
        onclick={() => switchTab("data")}
      >
        {t(
          lang,
          "history.tabCustomData",
        )}{#if customDataRows.length}({customDataRows.length}){/if}{#if customDataChangedCount > 0}<span
            class="tab-dot"
            title={t(lang, "history.hasChanges")}
          ></span>{/if}
      </button>
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "attachments"}
        aria-selected={activeTab === "attachments"}
        onclick={() => switchTab("attachments")}
      >
        {t(
          lang,
          "detail.tabAttachments",
        )}{#if attachmentRows.length}({attachmentRows.length}){/if}{#if attachmentChangedCount > 0}<span
            class="tab-dot"
            title={t(lang, "history.hasChanges")}
          ></span>{/if}
      </button>
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "properties"}
        aria-selected={activeTab === "properties"}
        onclick={() => switchTab("properties")}
      >
        {t(lang, "history.tabProperties")}{#if autoTypeDiff || overrideUrlDiff}<span
            class="tab-dot"
            title={t(lang, "history.hasChanges")}
          ></span>{/if}
      </button>
    </div>

    {#if activeTab === "properties"}
      <div role="tabpanel">
        <p class="property-source">{t(lang, "history.propertiesHint")}</p>
        <div class="property-actions">
          <Button variant="action" onclick={viewProperties}>
            {t(lang, propertiesVisible ? "history.hide" : "history.show")}
          </Button>
          {#if autoTypeDiff}<span class="diff-badge">{t(lang, "menu.autotype")}</span>{/if}
          {#if overrideUrlDiff}<span class="diff-badge">{t(lang, "editor.overrideUrl")}</span>{/if}
        </div>
        {#if propertiesVisible}
          <div aria-busy={propertiesLoading}>
            {#if propertiesLoading}
              <p class="property-source" role="status">{t(lang, "editor.loading")}</p>
            {:else if propertiesError}
              <Feedback inline message={t(lang, "history.propertiesReadFailed")} />
              <Button variant="action" onclick={() => void loadProperties()}>
                {t(lang, "editor.websiteRetry")}
              </Button>
            {:else if propertyPair}
              <div class="field" role="group" aria-label={t(lang, "menu.autotype")}>
                <span class="field-label">{t(lang, "menu.autotype")}</span>
                <div class="read-value property-actions" class:changed={autoTypeDiff}>
                  <span class="read-text">
                    {t(
                      lang,
                      showCurrent.autoType ? "history.currentValue" : "history.historyValue",
                    )}
                  </span>
                  {#if autoTypeDiff}{@render swapBtn("autoType")}{/if}
                </div>
                {#if viewedAutoType}
                  <div class="property-grid">
                    <div class="field">
                      <span class="field-label">{t(lang, "editor.autotypeEnabled")}</span>
                      <div class="read-value">
                        <span class="read-text">
                          {t(lang, viewedAutoType.enabled ? "history.enabled" : "history.disabled")}
                        </span>
                      </div>
                    </div>
                    <div class="field">
                      <span class="field-label">{t(lang, "history.obfuscation")}</span>
                      <div class="read-value">
                        <span class="read-text read-pre">
                          {t(
                            lang,
                            viewedAutoType.dataTransferObfuscation === 1
                              ? "history.obfuscationClipboard"
                              : "history.obfuscationNone",
                          )}
                        </span>
                      </div>
                    </div>
                    <div class="field property-wide">
                      <span class="field-label">{t(lang, "editor.defaultSequence")}</span>
                      <div class="read-value property-value">
                        <span class="read-text mono read-pre">
                          {propertyText(viewedAutoType.defaultSequence)}
                        </span>
                      </div>
                    </div>
                  </div>
                  <span class="field-label">
                    {t(lang, "editor.windowAssoc")} ({viewedAutoType.associations.length})
                  </span>
                  {#if viewedAutoType.associations.length}
                    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users must focus this bounded list to scroll the complete associations.) -->
                    <ol
                      class="property-associations"
                      tabindex="0"
                      aria-label={t(lang, "editor.windowAssoc")}
                    >
                      {#each viewedAutoType.associations as row, index (index)}
                        <li class="property-association">
                          <div class="field">
                            <span class="field-label">
                              {index + 1}. {t(lang, "history.windowTitle")}
                            </span>
                            <div class="read-value property-value">
                              <span class="read-text mono read-pre">
                                {propertyText(row.window)}
                              </span>
                            </div>
                          </div>
                          <div class="field">
                            <span class="field-label">{t(lang, "history.sequence")}</span>
                            <div class="read-value property-value">
                              <span class="read-text mono read-pre">
                                {propertyText(row.sequence)}
                              </span>
                            </div>
                          </div>
                        </li>
                      {/each}
                    </ol>
                  {:else}
                    <p class="property-source">{t(lang, "history.none")}</p>
                  {/if}
                {:else}
                  <p class="property-source">{t(lang, "history.notRecorded")}</p>
                {/if}
              </div>
              <div class="field" role="group" aria-label={t(lang, "editor.overrideUrl")}>
                <span class="field-label">{t(lang, "editor.overrideUrl")}</span>
                <div class="read-value property-actions" class:changed={overrideUrlDiff}>
                  <span class="read-text">
                    {t(
                      lang,
                      showCurrent.overrideUrl ? "history.currentValue" : "history.historyValue",
                    )}
                  </span>
                  {#if overrideUrlDiff}{@render swapBtn("overrideUrl")}{/if}
                </div>
                <div class="read-value property-value">
                  <span class="read-text mono read-pre">
                    {propertyText(viewedOverrideUrl ?? null)}
                  </span>
                </div>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    {:else if activeTab === "fields"}
      <div role="tabpanel">
        <div class="field">
          <span class="field-label">{t(lang, "editor.title")}</span>
          <div class="read-value" class:changed={titleDiff}>
            {#if titleDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            <span class="read-text">
              {(showCurrent.title ? entry.title : version.title) || t(lang, "common.untitled")}
            </span>
            {#if titleDiff}{@render swapBtn("title")}{/if}
          </div>
        </div>

        <div class="field">
          <span class="field-label">{t(lang, "tcato.password")}</span>
          <div class="read-value" class:changed={passwordDiff}>
            {#if passwordDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            {#if version.hasPassword}
              <AppIcon name="lock" size={12} />
              <span class="read-text mono password-font">••••••••</span>
            {:else}
              <span class="read-text muted" data-testid="history-password-empty">{t(lang, "history.emptyPassword")}</span>
            {/if}
          </div>
        </div>

        <div class="form-grid">
          <div class="field">
            <span class="field-label">{t(lang, "tcato.username")}</span>
            <div class="read-value" class:changed={usernameDiff}>
              {#if usernameDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
              <span class="read-text">
                {(showCurrent.username ? entry.username : version.username) || "—"}
              </span>
              {#if usernameDiff}{@render swapBtn("username")}{/if}
            </div>
          </div>
          <div class="field">
            <span class="field-label">{t(lang, "detail.expires")}</span>
            <div class="read-value" class:changed={expiresDiff}>
              {#if expiresDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
              <span class="read-text">
                {fmtDate(showCurrent.expires ? entry.expires : version.expires)}
              </span>
              {#if expiresDiff}{@render swapBtn("expires")}{/if}
            </div>
          </div>
        </div>

        <div class="field">
          <span class="field-label">{t(lang, "detail.url")}</span>
          <div class="read-value" class:changed={urlDiff}>
            {#if urlDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            <span class="read-text link">{(showCurrent.url ? entry.url : version.url) || "—"}</span>
            {#if urlDiff}{@render swapBtn("url")}{/if}
          </div>
        </div>

        <div class="field">
          <span class="field-label">{t(lang, "detail.notes")}</span>
          <div class="read-value read-area" class:changed={notesDiff}>
            {#if notesDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            <span class="read-text read-pre">
              {(showCurrent.notes ? entry.notes : version.notes) || "—"}
            </span>
            {#if notesDiff}{@render swapBtn("notes")}{/if}
          </div>
        </div>

        <div class="field">
          <span class="field-label">{t(lang, "detail.tags")}</span>
          <div class="read-value" class:changed={tagsDiff}>
            {#if tagsDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            <span class="read-text">{(showCurrent.tags ? entry.tags : version.tags) || "—"}</span>
            {#if tagsDiff}{@render swapBtn("tags")}{/if}
          </div>
        </div>
      </div>
    {:else if activeTab === "meta"}
      <div class="meta-grid" role="tabpanel">
        {#if timeRows.length}
          <div class="history-times" role="group" aria-label={t(lang, "history.times")}>
            {#each timeRows as row (row.key)}
              <div class="field">
                <span class="field-label">{t(lang, row.label)}</span>
                <div class="read-value history-time-value" class:changed={row.changed}>
                  {#if row.changed}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
                  <span
                    class="read-text read-pre"
                    title={String(
                      (showCurrent[`time:${row.key}`] ? row.currentValue : row.value) ?? "",
                    )}
                  >
                    {timeValue(
                      showCurrent[`time:${row.key}`] ? row.currentValue : row.value,
                      row.date,
                    )}
                  </span>
                  {#if row.changed}{@render swapBtn(`time:${row.key}`)}{/if}
                </div>
              </div>
            {/each}
          </div>
        {/if}
        {#if websiteRulesDiff || version.hasWebsiteRules || entry.hasWebsiteRules}
          <div class="read-value website-policy" class:changed={websiteRulesDiff}>
            {#if websiteRulesDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            <AppIcon name="globe" size={12} />
            <span class="read-text">
              {t(lang, "editor.websiteRules")}: {(
                showCurrent.websiteRules ? entry.hasWebsiteRules : version.hasWebsiteRules
              )
                ? t(lang, "history.websiteRulesPresent")
                : t(lang, "history.websiteRulesAbsent")}
            </span>
            {#if websiteRulesDiff}{@render swapBtn("websiteRules")}{/if}
            <Button variant="action" onclick={viewRules}>
              {t(lang, ruleView.visible ? "history.websiteHide" : "history.websiteView")}
            </Button>
            {#if ruleView.visible}
              <div class="website-content" aria-busy={ruleView.loading}>
                <p class="website-source">
                  {t(
                    lang,
                    ruleView.source === "current" ? "history.currentValue" : "history.historyValue",
                  )}
                </p>
                {#if ruleView.loading}
                  <p class="website-source" role="status">{t(lang, "history.websiteLoading")}</p>
                {:else if ruleView.error}
                  <Feedback inline message={t(lang, "history.websiteReadFailed")} />
                  <Button
                    variant="action"
                    onclick={() =>
                      void ruleController?.load(showCurrent.websiteRules ? "current" : "version")}
                  >
                    {t(lang, "editor.websiteRetry")}
                  </Button>
                {:else if ruleView.ready}
                  {#if ruleView.value?.bitwarden}
                    <p class="website-source">{t(lang, "editor.websiteBitwardenHint")}</p>
                  {/if}
                  {#if ruleView.value === null}
                    <p class="website-source">{t(lang, "history.websiteUnset")}</p>
                  {:else if ruleView.value.rules.length === 0}
                    <p class="website-source">{t(lang, "editor.websiteEmpty")}</p>
                  {:else}
                    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users must focus this bounded list to scroll its complete rule contents.) -->
                    <ol
                      class="website-rules"
                      tabindex="0"
                      aria-label={t(lang, "editor.websiteRules")}
                    >
                      {#each ruleView.value.rules as rule, index (index)}
                        <li class="read-value website-rule">
                          <span class="website-mode">{ruleModeLabel(rule.mode)}</span>
                          <span class="read-text mono website-url">{rule.url}</span>
                        </li>
                      {/each}
                    </ol>
                  {/if}
                {/if}
              </div>
            {/if}
          </div>
        {/if}
        <div class="read-value" class:changed={hasTotpDiff}>
          {#if hasTotpDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
          <AppIcon name="key" size={12} />
          <span class="read-text">
            {(showCurrent.totp ? entry.hasTotp : version.hasTotp)
              ? t(lang, "history.hasTotp")
              : t(lang, "history.noTotp")}
          </span>
          {#if hasTotpDiff}{@render swapBtn("totp")}{/if}
        </div>
        {#if linkedFieldsDiff || version.linkedFields?.links.length || entry.linkedFields?.links.length}
          <div class="read-value website-policy" class:changed={linkedFieldsDiff}>
            {#if linkedFieldsDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
            <AppIcon name="link" size={12} />
            <span class="read-text">
              {t(lang, "editor.linkedFields")}: {t(lang, "history.linkedCount", {
                count:
                  (showCurrent.linkedFields ? entry.linkedFields : version.linkedFields)?.links
                    .length ?? 0,
              })}
            </span>
            {#if linkedFieldsDiff}{@render swapBtn("linkedFields")}{/if}
          </div>
        {/if}
        <div class="read-value" class:changed={iconDiff}>
          {#if iconDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
          <HistoryIconPreview index={viewedIcon.icon} imageUrl={iconImage(viewedIcon)} />
          <span class="read-text" title={iconTitle(viewedIcon)}>{iconLabel(viewedIcon)}</span>
          {#if iconDiff}{@render swapBtn("icon")}{/if}
        </div>
        <div class="read-value" class:changed={favoriteDiff}>
          {#if favoriteDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
          <AppIcon
            name="star"
            size={12}
            filled={showCurrent.favorite ? entry.favorite : version.favorite}
          />
          <span class="read-text">
            {(showCurrent.favorite ? entry.favorite : version.favorite)
              ? t(lang, "detail.favorited")
              : t(lang, "detail.notFavorited")}
          </span>
          {#if favoriteDiff}{@render swapBtn("favorite")}{/if}
        </div>
        <div class="read-value" class:changed={qualityCheckDiff}>
          {#if qualityCheckDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
          <AppIcon name="shield" size={12} />
          <span class="read-text">
            {(showCurrent.qualityCheck ? entry.qualityCheck : version.qualityCheck)
              ? t(lang, "history.qualityOn")
              : t(lang, "history.qualityOff")}
          </span>
          {#if qualityCheckDiff}{@render swapBtn("qualityCheck")}{/if}
        </div>
        {#if colorDiff || foregroundColorDiff || version.color || version.currentColor || version.foregroundColor || version.currentForegroundColor}
          <div class="history-colors" role="group" aria-label={t(lang, "history.color")}>
            <div class="field" role="group" aria-label={t(lang, "history.backgroundColor")}>
              <span class="field-label">{t(lang, "history.backgroundColor")}</span>
              <div class="read-value history-color-value" class:changed={colorDiff}>
                {#if colorDiff}<span class="diff-badge">{t(lang, "history.changed")}</span>{/if}
                <span class="color-swatch" style:--swatch={backgroundColor ?? "transparent"}></span>
                <span class="read-text mono">{backgroundColor ?? t(lang, "history.noColor")}</span>
                {#if colorDiff}{@render swapBtn("color")}{/if}
              </div>
            </div>
            <div class="field" role="group" aria-label={t(lang, "history.foregroundColor")}>
              <span class="field-label">{t(lang, "history.foregroundColor")}</span>
              <div class="read-value history-color-value" class:changed={foregroundColorDiff}>
                {#if foregroundColorDiff}<span class="diff-badge">
                    {t(lang, "history.changed")}
                  </span>{/if}
                <span class="color-swatch" style:--swatch={foregroundColor ?? "transparent"}></span>
                <span class="read-text mono">
                  {foregroundColor ?? t(lang, "history.noForegroundColor")}
                </span>
                {#if foregroundColorDiff}{@render swapBtn("foregroundColor")}{/if}
              </div>
            </div>
          </div>
        {/if}
      </div>
    {:else if activeTab === "custom"}
      <div role="tabpanel">
        {#if customFieldRows.length === 0}
          <div class="read-value">
            <span class="read-text faint">{t(lang, "history.none")}</span>
          </div>
        {:else}
          {#each customFieldRows as row (row.name)}
            <div class="custom-row">
              <span class="custom-name">
                {row.name}
                {#if row.change === "modified"}
                  <span class="diff-badge modified">{t(lang, "history.modified")}</span>
                {:else if row.change !== "unchanged"}
                  <span
                    class="diff-badge"
                    class:added={row.change === "added"}
                    class:removed={row.change === "removed"}
                  >
                    {badgeLabel(row.change)}
                  </span>
                {/if}
              </span>
              <div
                class="read-value"
                class:changed={row.change !== "unchanged"}
                class:added={row.change === "added"}
                class:removed={row.change === "removed"}
                class:modified={row.change === "modified"}
              >
                {#if row.protected}
                  <AppIcon name="lock" size={12} />
                {/if}
                <span class="read-text mono">
                  {#if showCurrent[`cf:${row.name}`]}
                    {fieldTipValue(row.currentValue, row.currentProtected)}
                  {:else if row.protected && !revealedFields[row.name]}
                    ••••••••
                  {:else}
                    {(row.fetchable && fetchedValues[row.name] !== undefined
                      ? fetchedValues[row.name]
                      : row.value) || "—"}
                  {/if}
                </span>
                {#if row.protected && row.fetchable}
                  <button
                    class="copy-btn"
                    onclick={() => toggleReveal(row)}
                    title={revealedFields[row.name]
                      ? t(lang, "history.hide")
                      : t(lang, "history.show")}
                  >
                    <AppIcon name={revealedFields[row.name] ? "eye-off" : "eye"} size={12} />
                  </button>
                {/if}
                {#if row.change === "modified"}{@render swapBtn(`cf:${row.name}`)}{/if}
              </div>
            </div>
          {/each}
        {/if}
      </div>
    {:else if activeTab === "data"}
      <div role="tabpanel">
        {#if customDataRows.length === 0}
          <div class="read-value">
            <span class="read-text faint">{t(lang, "history.none")}</span>
          </div>
        {:else}
          {#each customDataRows as row (row.key)}
            <div class="custom-row">
              <span class="custom-name">
                {row.key}
                {#if row.change === "modified"}
                  <span class="diff-badge modified">{t(lang, "history.modified")}</span>
                {:else if row.change !== "unchanged"}
                  <span
                    class="diff-badge"
                    class:added={row.change === "added"}
                    class:removed={row.change === "removed"}
                  >
                    {badgeLabel(row.change)}
                  </span>
                {/if}
              </span>
              <div
                class="read-value"
                class:added={row.change === "added"}
                class:removed={row.change === "removed"}
                class:modified={row.change === "modified"}
              >
                <span class="read-text mono">
                  {showCurrent[`cd:${row.key}`] ? (row.currentLabel ?? "—") : row.label}
                </span>
                {#if row.change === "modified"}{@render swapBtn(`cd:${row.key}`)}{/if}
              </div>
            </div>
          {/each}
        {/if}
      </div>
    {:else}
      <div role="tabpanel">
        {#if attachmentRows.length === 0}
          <div class="read-value">
            <span class="read-text faint">{t(lang, "history.none")}</span>
          </div>
        {:else}
          {#each attachmentRows as row (row.name)}
            <div class="custom-row">
              <span class="custom-name">
                {row.name}
                {#if row.change === "modified"}
                  <span class="diff-badge modified">{t(lang, "history.modified")}</span>
                {:else if row.change !== "unchanged"}
                  <span
                    class="diff-badge"
                    class:added={row.change === "added"}
                    class:removed={row.change === "removed"}
                  >
                    {badgeLabel(row.change)}
                  </span>
                {/if}
              </span>
              <div
                class="read-value"
                class:added={row.change === "added"}
                class:removed={row.change === "removed"}
                class:modified={row.change === "modified"}
              >
                <AppIcon name="file" size={12} />
                <span class="read-text mono">
                  {formatBytes(
                    showCurrent[`at:${row.name}`] ? (row.currentSize ?? row.size) : row.size,
                  )}
                </span>
                {#if row.change === "modified"}{@render swapBtn(`at:${row.name}`)}{/if}
              </div>
            </div>
          {/each}
        {/if}
      </div>
    {/if}
  {/snippet}
  {#snippet actions()}
    <Button variant="primary" onclick={onclose}>{t(lang, "common.close")}</Button>
  {/snippet}
</ModalShell>

{#snippet swapBtn(key: string)}
  <button
    class="swap-btn"
    class:active={showCurrent[key]}
    onclick={() => toggleValue(key)}
    title={showCurrent[key] ? t(lang, "history.showCurrent") : t(lang, "history.showVersion")}
  >
    {showCurrent[key] ? t(lang, "history.currentValue") : t(lang, "history.historyValue")}
  </button>
{/snippet}

<style>
  .property-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    padding-block: 6px;
    margin-bottom: 6px;
  }

  .property-source {
    margin: 6px 0;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
  }

  .property-grid,
  .property-association {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(230px, 100%), 1fr));
    gap: 10px;
    margin-block: 6px;
  }

  .property-grid .field,
  .property-association .field {
    margin-bottom: 0;
  }

  .property-wide {
    grid-column: 1 / -1;
  }

  .property-value {
    align-items: flex-start;
    padding-block: 6px;
  }

  .property-value .read-text {
    overflow-wrap: anywhere;
    overflow: visible;
    text-overflow: clip;
  }

  .property-associations {
    display: grid;
    gap: 6px;
    max-height: min(240px, 30vh);
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
    margin: 6px 0;
    padding: 0;
    list-style: none;
  }
  .form-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .meta-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 6px;
  }

  .history-times,
  .history-colors {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(230px, 100%), 1fr));
    gap: 10px;
  }

  .history-times .field,
  .history-colors .field {
    margin-bottom: 0;
  }

  .history-time-value,
  .history-color-value {
    flex-wrap: wrap;
    padding-block: 6px;
  }

  .website-policy {
    grid-column: 1 / -1;
    flex-wrap: wrap;
    padding-block: 4px;
  }

  .website-policy .read-text {
    flex: 1 1 140px;
  }

  .website-content {
    flex: 1 0 100%;
    min-width: 0;
  }

  .website-source {
    margin: 6px 0;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
  }

  .website-rules {
    display: grid;
    gap: 6px;
    max-height: min(240px, 30vh);
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
    margin: 6px 0;
    padding: 0;
    list-style: none;
  }

  .website-rules .website-rule {
    align-items: flex-start;
    padding-block: 6px;
  }

  .website-mode {
    flex: 0 0 auto;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }

  .website-rule .website-url {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    overflow: visible;
    text-overflow: clip;
  }

  .color-swatch {
    width: 12px;
    height: 12px;
    flex: 0 0 auto;
    border: 1px solid var(--border-subtle);
    border-radius: 3px;
    background: var(--swatch, transparent);
  }

  .editor-tabs {
    display: flex;
    overflow-x: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
    gap: 2px;
    margin: -12px 0 12px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .editor-tab {
    flex: 0 0 auto;
    white-space: nowrap;
    display: inline-flex;
    align-items: flex-start;
    gap: 3px;
    padding: 5px 12px;
    border: 0;
    border-bottom: 2px solid transparent;
    border-radius: var(--settings-control-radius, 6px) var(--settings-control-radius, 6px) 0 0;
    background: transparent;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
    transition:
      color 80ms ease,
      border-color 80ms ease;
  }

  .editor-tab:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .editor-tab.active {
    color: var(--text-primary);
    border-bottom-color: var(--selection-color);
  }

  .editor-tab:focus-visible {
    outline-offset: -2px;
  }

  .tab-dot {
    width: 5px;
    height: 5px;
    flex: 0 0 auto;
    margin-top: 1px;
    border-radius: 999px;
    background: var(--selection-color);
  }

  .field {
    display: block;
    min-width: 0;
    margin-bottom: 12px;
  }

  .field-label {
    display: block;
    margin-bottom: 5px;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
  }

  .read-value {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    padding: 0 8px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--input-bg);
  }

  .read-value.changed {
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 8%, var(--input-bg));
  }

  .read-value.added {
    border-color: color-mix(in srgb, var(--success-color) 55%, transparent);
    background: color-mix(in srgb, var(--success-color) 8%, var(--input-bg));
  }

  .read-value.removed {
    border-color: color-mix(in srgb, var(--danger-color) 55%, transparent);
    background: color-mix(in srgb, var(--danger-color) 8%, var(--input-bg));
  }

  .read-value.modified {
    border-color: color-mix(in srgb, var(--warning-color) 55%, transparent);
    background: color-mix(in srgb, var(--warning-color) 8%, var(--input-bg));
  }

  .read-value.read-area {
    min-height: 0;
    align-items: flex-start;
    padding: 8px;
  }

  .read-text {
    flex: 1;
    min-width: 0;
    color: var(--text-primary);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .read-text.read-pre {
    white-space: pre-wrap;
    word-break: break-word;
    line-height: 1.5;
  }

  .read-text.mono {
    font-family: var(--font-mono);
    letter-spacing: 0.02em;
  }

  .read-text.link {
    color: var(--link-color);
  }

  .read-text.faint {
    color: var(--text-faint);
  }

  .diff-badge {
    display: inline-flex;
    flex: 0 0 auto;
    padding: 1px 6px;
    border-radius: 999px;
    color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 15%, transparent);
    font-size: 10px;
    font-weight: 520;
    vertical-align: middle;
  }

  .swap-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 18px;
    flex: 0 0 auto;
    padding: 0 7px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: transparent;
    font-size: 10px;
    font-weight: 520;
    cursor: pointer;
  }

  .swap-btn:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .swap-btn.active {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 45%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .diff-badge.added {
    color: color-mix(in srgb, var(--success-color) 85%, white);
    background: color-mix(in srgb, var(--success-color) 15%, transparent);
  }

  .diff-badge.removed {
    color: color-mix(in srgb, var(--danger-color) 85%, white);
    background: color-mix(in srgb, var(--danger-color) 15%, transparent);
  }

  .custom-row {
    margin-bottom: 6px;
  }

  .custom-name {
    display: block;
    margin-bottom: 4px;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    letter-spacing: 0.04em;
  }

  .copy-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    flex: 0 0 auto;
    padding: 0;
    border: 0;
    border-radius: var(--settings-control-radius, 6px);
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
  }

  .copy-btn:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }
</style>
