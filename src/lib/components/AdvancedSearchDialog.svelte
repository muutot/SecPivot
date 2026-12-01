<script lang="ts">
  import { onDestroy } from "svelte";
  import { get } from "svelte/store";
  import type { AdvancedSearchQuery, SearchFieldScope } from "$lib/utils/entry-search";
  import {
    DEFAULT_PUBLIC_SEARCH_FIELDS,
    SEARCH_FIELD_SCOPES,
    normalizeSearchFieldSelection,
    parseAdvancedSearchTerms,
    requiresNativeAdvancedSearch,
    advancedSearchInputError,
  } from "$lib/utils/entry-search";
  import type { SavedSearch } from "$lib/types/settings";
  import {
    saveSearchProfile,
    sortedSearchProfiles,
    type SearchProfileRange,
  } from "$lib/utils/search-profiles";
  import { appSettings, isTauriRuntime } from "$lib/services/settings";
  import {
    validateNativeAdvancedSearch,
    type NativeSearchValidationError,
  } from "$lib/services/advanced-search-validation";
  import {
    DEFAULT_SEARCH_OPTIONS,
    initialSearchQuery,
    normalizeSearchOptions,
  } from "$lib/utils/advanced-search-options";
  import { t, type I18nKey } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import RadioGroup from "$lib/components/templates/form/RadioGroup.svelte";

  interface Props {
    initialQuery?: AdvancedSearchQuery | null;
    initialProfile?: SavedSearch | null;
    initialRange?: SearchProfileRange;
    selectedGroupName?: string | null;
    onapply: (query: AdvancedSearchQuery, range: SearchProfileRange) => boolean | void;
    onclear: () => boolean | void;
    onclose: () => void;
  }

  let {
    initialQuery = null,
    initialProfile = null,
    initialRange = "current",
    selectedGroupName = null,
    onapply,
    onclear,
    onclose,
  }: Props = $props();

  // The dialog is mounted per open, so the query is captured once.
  // svelte-ignore state_referenced_locally
  const captured = initialSearchQuery(
    initialProfile?.query ?? initialQuery,
    get(appSettings).general.lastUsedSearchOptions,
  );
  // svelte-ignore state_referenced_locally
  let range = $state<SearchProfileRange>(initialRange);
  let text = $state(captured?.text ?? "");
  let field = $state<SearchFieldScope>(captured?.field ?? "all");
  let multipleFields = $state(captured.fields !== undefined);
  let fields = $state<SearchFieldScope[]>(captured.fields ?? []);
  let regex = $state(captured?.regex ?? false);
  let matchAllTerms = $state(captured.matchAllTerms ?? false);
  let caseSensitive = $state(captured?.caseSensitive ?? false);
  let exclude = $state(captured?.exclude ?? false);
  let onlyExpired = $state(captured?.onlyExpired ?? false);
  let excludeExpired = $state(captured?.excludeExpired ?? false);
  let ignoreGroupSearching = $state(captured?.ignoreGroupSearching ?? false);
  let searchInHistory = $state(captured.searchInHistory ?? false);
  let derefData = $state(captured.derefData ?? false);
  const nativeAvailable = isTauriRuntime();
  const nativeSelected = $derived(
    requiresNativeAdvancedSearch({
      text,
      field,
      ...(multipleFields ? { fields } : {}),
      regex,
      exclude,
      searchInHistory,
      derefData,
    }),
  );
  let onlyFavorites = $state(captured?.onlyFavorites ?? false);
  let tags = $state(captured?.tags ?? "");
  let requireQualityCheck = $state(captured?.requireQualityCheck ?? false);
  const termsInvalid = $derived(matchAllTerms && !regex && parseAdvancedSearchTerms(text) === null);
  const inputError = $derived(
    advancedSearchInputError({ text, tags, regex, matchAllTerms, caseSensitive }),
  );

  let settings = $state(get(appSettings));
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      settings = value;
    });
    return unsubscribe;
  });
  const lang = $derived(settings.general.language);
  const savedSearches = $derived(settings.general.savedSearches);
  const displayedProfiles = $derived(sortedSearchProfiles(savedSearches, lang));
  // svelte-ignore state_referenced_locally
  let saveName = $state(initialProfile?.name ?? "");
  const profileNameInvalid = $derived(saveName.trim().length > 128 || saveName.includes("\0"));
  const replacingProfile = $derived(
    savedSearches.some((search) => search.name === saveName.trim()),
  );
  let nativeValidating = $state(false);
  let nativeValidationError = $state<NativeSearchValidationError | null>(null);
  let validationIdentity = $state("");
  let validationGeneration = 0;
  let disposed = false;
  onDestroy(() => {
    disposed = true;
    validationGeneration++;
  });
  function closeDialog(): void {
    if (disposed) return;
    // Retire pending validation before a caller can defer the actual unmount.
    disposed = true;
    validationGeneration++;
    onclose();
  }
  function draftIdentity(): string {
    return JSON.stringify({
      text,
      tags,
      field,
      multipleFields,
      fields,
      regex,
      matchAllTerms,
      caseSensitive,
      exclude,
      onlyExpired,
      excludeExpired,
      ignoreGroupSearching,
      searchInHistory,
      derefData,
      onlyFavorites,
      requireQualityCheck,
      range,
    });
  }
  const visibleNativeValidationError = $derived(
    validationIdentity === draftIdentity() ? nativeValidationError : null,
  );

  function loadSearch(search: SavedSearch): void {
    saveName = search.name;
    text = search.query.text;
    field = search.query.field;
    const selection = normalizeSearchFieldSelection(search.query.fields);
    multipleFields = selection !== undefined;
    fields = selection ?? [];
    regex = search.query.regex;
    matchAllTerms = search.query.matchAllTerms === true;
    caseSensitive = search.query.caseSensitive ?? false;
    exclude = search.query.exclude;
    onlyExpired = search.query.onlyExpired ?? false;
    excludeExpired = search.query.excludeExpired ?? false;
    ignoreGroupSearching = search.query.ignoreGroupSearching ?? false;
    searchInHistory = search.query.searchInHistory === true;
    derefData = search.query.derefData === true;
    onlyFavorites = search.query.onlyFavorites ?? false;
    tags = search.query.tags ?? "";
    requireQualityCheck = search.query.requireQualityCheck ?? false;
  }

  function saveSearch(): void {
    if (nativeSelected && !nativeAvailable) return;
    const query: AdvancedSearchQuery = {
      text,
      field,
      ...(multipleFields ? { fields: [...fields] } : {}),
      regex,
      matchAllTerms,
      caseSensitive,
      exclude,
      onlyExpired,
      excludeExpired,
      ignoreGroupSearching,
      searchInHistory,
      derefData,
      onlyFavorites,
      tags,
      requireQualityCheck,
    };
    const next = saveSearchProfile(savedSearches, saveName, query);
    if (!next) return;
    appSettings.updateGeneral("savedSearches", next);
    saveName = saveName.trim();
  }

  function deleteSearch(name: string): void {
    appSettings.updateGeneral(
      "savedSearches",
      savedSearches.filter((search) => search.name !== name),
    );
  }

  const FIELD_OPTIONS: { value: SearchFieldScope; labelKey: I18nKey }[] = [
    { value: "all", labelKey: "search.fieldAll" },
    { value: "title", labelKey: "search.fieldTitle" },
    { value: "username", labelKey: "search.fieldUsername" },
    { value: "url", labelKey: "search.fieldUrl" },
    { value: "notes", labelKey: "search.fieldNotes" },
    { value: "tags", labelKey: "search.fieldTags" },
    { value: "custom", labelKey: "search.fieldCustom" },
    { value: "uuid", labelKey: "search.fieldUuid" },
    { value: "groupName", labelKey: "search.fieldGroupName" },
    { value: "groupPath", labelKey: "search.fieldGroupPath" },
    { value: "fieldNames", labelKey: "search.fieldNames" },
    { value: "password", labelKey: "search.fieldPassword" },
  ];

  function toggleMultipleFields(): void {
    multipleFields = !multipleFields;
    if (multipleFields) {
      fields = field === "all" ? [...DEFAULT_PUBLIC_SEARCH_FIELDS] : [field];
    }
  }

  function selectFieldScopes(selection: "all" | "default" | "none"): void {
    fields =
      selection === "all"
        ? SEARCH_FIELD_SCOPES.filter(
            (scope) => scope !== "all" && (nativeAvailable || scope !== "password"),
          )
        : selection === "default"
          ? [...DEFAULT_PUBLIC_SEARCH_FIELDS]
          : [];
  }

  async function apply(): Promise<void> {
    if (disposed || nativeValidating || inputError || (nativeSelected && !nativeAvailable)) return;
    const query: AdvancedSearchQuery = {
      text,
      field,
      ...(multipleFields ? { fields: [...fields] } : {}),
      regex,
      matchAllTerms,
      caseSensitive,
      exclude,
      onlyExpired,
      excludeExpired,
      ignoreGroupSearching,
      searchInHistory,
      derefData,
      onlyFavorites,
      tags,
      requireQualityCheck,
    };
    if (nativeSelected) {
      const generation = ++validationGeneration;
      const identity = draftIdentity();
      validationIdentity = identity;
      nativeValidationError = null;
      nativeValidating = true;
      const error = await validateNativeAdvancedSearch(query);
      if (disposed || generation !== validationGeneration) return;
      nativeValidating = false;
      // Draft edits during the check invalidate both acceptance and feedback.
      if (identity !== draftIdentity()) return;
      nativeValidationError = error;
      if (error) return;
    }
    if (onapply(query, range) === false) return;
    appSettings.updateGeneral("lastUsedSearchOptions", normalizeSearchOptions(query));
    closeDialog();
  }

  function resetOptions(): void {
    field = DEFAULT_SEARCH_OPTIONS.field;
    multipleFields = false;
    fields = [];
    regex = DEFAULT_SEARCH_OPTIONS.regex;
    matchAllTerms = DEFAULT_SEARCH_OPTIONS.matchAllTerms;
    caseSensitive = DEFAULT_SEARCH_OPTIONS.caseSensitive;
    exclude = DEFAULT_SEARCH_OPTIONS.exclude;
    onlyExpired = DEFAULT_SEARCH_OPTIONS.onlyExpired;
    excludeExpired = DEFAULT_SEARCH_OPTIONS.excludeExpired;
    ignoreGroupSearching = DEFAULT_SEARCH_OPTIONS.ignoreGroupSearching;
    searchInHistory = DEFAULT_SEARCH_OPTIONS.searchInHistory;
    derefData = DEFAULT_SEARCH_OPTIONS.derefData;
    onlyFavorites = DEFAULT_SEARCH_OPTIONS.onlyFavorites;
    requireQualityCheck = DEFAULT_SEARCH_OPTIONS.requireQualityCheck;
  }

  function clear(): void {
    if (disposed) return;
    if (onclear() === false) return;
    appSettings.updateGeneral("lastUsedSearchOptions", { ...DEFAULT_SEARCH_OPTIONS });
    closeDialog();
  }
</script>

<ModalShell
  title={t(lang, "search.title")}
  description={t(lang, "search.desc")}
  size="medium"
  scrollable
  closeOnEscape
  onclose={closeDialog}
>
  {#snippet children()}
    <div class="block">
      <span class="label">{t(lang, "search.range")}</span>
      <RadioGroup
        size="compact"
        stretch={false}
        bind:value={range}
        options={[
          { value: "current", label: t(lang, "search.rangeCurrent") },
          { value: "database", label: t(lang, "search.rangeDatabase") },
          ...(selectedGroupName === null
            ? []
            : [{ value: "selectedGroup", label: t(lang, "search.rangeSelectedGroup") }]),
        ]}
        ariaLabel={t(lang, "search.range")}
      />
      {#if range === "selectedGroup" && selectedGroupName !== null}
        <p class="settings-note">{t(lang, "search.rangeGroupName", { name: selectedGroupName })}</p>
      {/if}
      <p class="settings-note">{t(lang, "search.rangeNote")}</p>
    </div>
    <div class="block">
      <span class="label">{t(lang, "search.scope")}</span>
      <RadioGroup
        size="compact"
        stretch={false}
        bind:value={field}
        multiple={multipleFields}
        bind:values={fields}
        options={FIELD_OPTIONS.filter(
          (option) =>
            (!multipleFields || option.value !== "all") &&
            (nativeAvailable || option.value !== "password"),
        ).map((option) => ({
          value: option.value,
          label: t(lang, option.labelKey),
        }))}
        ariaLabel={t(lang, "search.scope")}
      />
      <div class="toggles keyword-options">
        <button
          type="button"
          class="toggle"
          class:active={multipleFields}
          aria-pressed={multipleFields}
          onclick={toggleMultipleFields}
        >
          {t(lang, "search.multipleFields")}
        </button>
      </div>
      {#if multipleFields}
        <div class="toggles keyword-options">
          <Button variant="field" onclick={() => selectFieldScopes("all")}>
            {t(lang, "search.selectAllScopes")}
          </Button>
          <Button variant="field" onclick={() => selectFieldScopes("default")}>
            {t(lang, "search.defaultScopes")}
          </Button>
          <Button variant="field" onclick={() => selectFieldScopes("none")}>
            {t(lang, "search.clearScopes")}
          </Button>
        </div>
        <p class="settings-note">{t(lang, "search.multipleFieldsNote")}</p>
      {/if}
      {#if !nativeSelected && (multipleFields ? fields.includes("custom") : field === "custom")}
        <p class="settings-note">{t(lang, "search.customValuesNote")}</p>
      {/if}
      {#if multipleFields ? fields.includes("tags") : field === "tags"}
        <p class="settings-note">{t(lang, "search.tagValuesNote")}</p>
      {/if}
      {#if multipleFields ? fields.includes("fieldNames") : field === "fieldNames"}
        <p class="settings-note">{t(lang, "search.fieldNamesNote")}</p>
      {/if}
    </div>
    <div class="block">
      <span class="label">{t(lang, "search.keyword")}</span>
      <TextField mono bind:value={text} placeholder={t(lang, "search.keywordPh")} />
      <div class="toggles keyword-options">
        <button type="button" class="toggle" class:active={regex} onclick={() => (regex = !regex)}>
          {t(lang, "search.regex")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={matchAllTerms && !regex}
          aria-pressed={matchAllTerms && !regex}
          disabled={regex}
          onclick={() => (matchAllTerms = !matchAllTerms)}
        >
          {t(lang, "search.matchAllTerms")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={caseSensitive}
          aria-pressed={caseSensitive}
          onclick={() => (caseSensitive = !caseSensitive)}
        >
          {t(lang, "search.caseSensitive")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={exclude}
          onclick={() => (exclude = !exclude)}
        >
          {t(lang, "search.exclude")}
        </button>
      </div>
      {#if matchAllTerms && !regex && inputError !== "limit"}
        <p class="settings-note" class:warn={termsInvalid}>
          {t(lang, termsInvalid ? "search.termsInvalid" : "search.termsNote")}
        </p>
      {/if}
      {#if inputError && inputError !== "terms" && inputError !== "tags"}
        <p class="settings-note warn">
          {t(lang, inputError === "regex" ? "search.regexInvalid" : "search.inputLimitInvalid")}
        </p>
      {/if}
    </div>
    <div class="block">
      <span class="label">{t(lang, "search.tagsLabel")}</span>
      <TextField
        bind:value={tags}
        placeholder={t(lang, "search.tagsPlaceholder")}
        ariaLabel={t(lang, "search.tagsLabel")}
        invalid={inputError === "tags"}
      />
      <p class="settings-note" class:warn={inputError === "tags"}>
        {t(lang, inputError === "tags" ? "search.tagsInvalid" : "search.tagsNote")}
      </p>
    </div>
    <div class="block">
      <div class="toggles">
        <button
          type="button"
          class="toggle"
          class:active={searchInHistory}
          aria-pressed={searchInHistory}
          disabled={!nativeAvailable}
          onclick={() => (searchInHistory = !searchInHistory)}
        >
          {t(lang, "search.searchInHistory")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={derefData}
          aria-pressed={derefData}
          disabled={!nativeAvailable}
          onclick={() => (derefData = !derefData)}
        >
          {t(lang, "search.derefData")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={onlyExpired}
          aria-pressed={onlyExpired}
          onclick={() => {
            onlyExpired = !onlyExpired;
            if (onlyExpired) excludeExpired = false;
          }}
        >
          {t(lang, "search.onlyExpired")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={excludeExpired}
          aria-pressed={excludeExpired}
          onclick={() => {
            excludeExpired = !excludeExpired;
            if (excludeExpired) onlyExpired = false;
          }}
        >
          {t(lang, "search.excludeExpired")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={ignoreGroupSearching}
          aria-pressed={ignoreGroupSearching}
          onclick={() => (ignoreGroupSearching = !ignoreGroupSearching)}
        >
          {t(lang, "search.ignoreGroupSearching")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={onlyFavorites}
          onclick={() => (onlyFavorites = !onlyFavorites)}
        >
          {t(lang, "search.onlyFavorites")}
        </button>
        <button
          type="button"
          class="toggle"
          class:active={requireQualityCheck}
          onclick={() => (requireQualityCheck = !requireQualityCheck)}
        >
          {t(lang, "search.qualityCheck")}
        </button>
      </div>
    </div>
    <div class="block">
      {#if nativeSelected || !nativeAvailable}
        <p class="settings-note">
          {t(lang, nativeAvailable ? "search.nativeValuesNote" : "search.nativeUnavailable")}
        </p>
      {/if}
      {#if visibleNativeValidationError}
        <p class="settings-note warn">
          {t(
            lang,
            visibleNativeValidationError === "regex"
              ? "search.nativeRegexInvalid"
              : "search.nativeAdvancedFailed",
          )}
        </p>
      {/if}
      <p class="settings-note">{t(lang, "search.rememberOptionsNote")}</p>
      <Button variant="field" onclick={resetOptions}>{t(lang, "search.resetOptions")}</Button>
    </div>
    <div class="block">
      <span class="label">{t(lang, "search.savedTitle")}</span>
      <p class="settings-note">{t(lang, "search.profileSaveNote")}</p>
      {#each displayedProfiles as search (search.name)}
        <div class="saved-row">
          <span class="saved-name">{search.name}</span>
          <button type="button" class="saved-action" onclick={() => loadSearch(search)}>
            {t(lang, "search.load")}
          </button>
          <button
            type="button"
            class="saved-action destructive"
            onclick={() => deleteSearch(search.name)}
          >
            {t(lang, "search.delete")}
          </button>
        </div>
      {/each}
      {#if savedSearches.length === 0}
        <p class="saved-empty">{t(lang, "search.noSaved")}</p>
      {/if}
      <div class="save-row">
        <div class="save-field">
          <TextField
            bind:value={saveName}
            placeholder={t(lang, "search.namePh")}
            onkeydown={(event) => {
              if (event.key === "Enter") saveSearch();
            }}
          />
        </div>
        <button
          type="button"
          class="saved-action primary"
          onclick={saveSearch}
          disabled={!saveName.trim() ||
            profileNameInvalid ||
            Boolean(inputError) ||
            (nativeSelected && !nativeAvailable)}
        >
          {t(lang, replacingProfile ? "search.updateCurrent" : "search.saveCurrent")}
        </button>
      </div>
      {#if profileNameInvalid}
        <p class="settings-note warn">{t(lang, "search.profileNameInvalid")}</p>
      {/if}
    </div>
  {/snippet}
  {#snippet actions()}
    <Button onclick={clear}>
      {t(lang, "search.clear")}
    </Button>
    <Button onclick={closeDialog}>{t(lang, "common.cancel")}</Button>
    <Button
      variant="primary"
      busy={nativeValidating}
      disabled={nativeValidating || Boolean(inputError) || (nativeSelected && !nativeAvailable)}
      onclick={apply}>{t(lang, "search.apply")}</Button
    >
  {/snippet}
</ModalShell>

<style>
  .block {
    margin-bottom: 12px;
  }

  .label {
    display: block;
    margin-bottom: 6px;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
  }

  .toggles {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .keyword-options {
    margin-top: 8px;
  }

  .toggle {
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .toggle:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .toggle.active {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .saved-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    border-bottom: 1px solid var(--border-subtle);
  }

  .saved-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--text-primary);
    font-size: var(--font-size-secondary, 11px);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .saved-action {
    height: 26px;
    padding: 0 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-secondary);
    background: transparent;
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .saved-action:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .saved-action.destructive {
    color: var(--danger-color);
  }

  .saved-action.primary {
    border-color: var(--selection-color);
    color: var(--text-primary);
    background: color-mix(in srgb, var(--selection-color) 16%, var(--card-bg));
  }

  .saved-empty {
    margin: 0;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
  }

  .save-row {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
  }

  .save-field {
    flex: 1;
    min-width: 0;
  }

  .save-row .saved-action {
    flex: 0 0 auto;
    white-space: nowrap;
  }
</style>
