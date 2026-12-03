<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Select from "$lib/components/Select.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import RadioGroup from "$lib/components/templates/form/RadioGroup.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import {
    AUTO_TYPE_SEQUENCE_CATEGORIES,
    AUTO_TYPE_SEQUENCE_INSERTIONS,
    AUTO_TYPE_SEQUENCE_MODIFIERS,
    AUTO_TYPE_SEQUENCE_RECIPES,
    AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS,
    MAX_AUTO_TYPE_DELAY_MILLISECONDS,
    MAX_AUTO_TYPE_KEY_REPETITIONS,
    buildAutoTypeCustomFieldInsertions,
    buildAutoTypeSequenceInsertion,
    buildAutoTypeSequenceTransformInsertion,
    insertAutoTypeSequence,
    isAutoTypeSequenceLiteral,
    type AutoTypeSequenceEdit,
    type AutoTypeSequenceMode,
  } from "$lib/utils/autotype-sequence";

  interface Props {
    initialMode?: AutoTypeSequenceMode;
    initialSequence: string;
    inheritedSequence?: string;
    customFieldNames?: readonly string[];
    suggestions?: readonly string[];
    loading?: boolean;
    error?: string;
    busy?: boolean;
    onapply: (edit: AutoTypeSequenceEdit) => void;
    onclose: () => void;
  }

  let {
    initialMode = "override",
    initialSequence,
    inheritedSequence = "",
    customFieldNames = [],
    suggestions = [],
    loading = false,
    error = "",
    busy = false,
    onapply,
    onclose,
  }: Props = $props();

  const original = untrack(() => ({
    mode: initialMode,
    sequence: initialSequence,
    inheritedSequence,
    customInsertions: buildAutoTypeCustomFieldInsertions(customFieldNames),
  }));
  const fieldId = $props.id();
  const lang = $derived($appSettings.general.language);
  let mode = $state<AutoTypeSequenceMode>(original.mode);
  let customDraft = $state(original.sequence);
  const displayedSequence = $derived(mode === "inherit" ? original.inheritedSequence : customDraft);
  const valid = $derived(isAutoTypeSequenceLiteral(displayedSequence));
  let operationInvalid = $state(false);

  type Panel = "insert" | "recipes" | "suggestions";
  type Category = (typeof AUTO_TYPE_SEQUENCE_CATEGORIES)[number] | "customFields";
  const insertionCatalog = [...AUTO_TYPE_SEQUENCE_INSERTIONS, ...original.customInsertions];
  type InsertionItem = (typeof insertionCatalog)[number];
  type ParameterKind = InsertionItem["parameterKind"];
  type ModifierId = (typeof AUTO_TYPE_SEQUENCE_MODIFIERS)[number]["id"];
  type TransformId = (typeof AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS)[number]["id"];
  const transformSources = insertionCatalog.filter(
    (token) => token.category === "fields" || token.category === "customFields",
  );
  const transformSourceOptions = transformSources.map((token) => ({
    value: token.id,
    label: token.sequence,
  }));
  const categories: readonly Category[] =
    original.customInsertions.length > 0
      ? [
          AUTO_TYPE_SEQUENCE_CATEGORIES[0],
          "customFields",
          ...AUTO_TYPE_SEQUENCE_CATEGORIES.slice(1),
        ]
      : AUTO_TYPE_SEQUENCE_CATEGORIES;
  let panel = $state<Panel>("insert");
  let category = $state<Category>("fields");
  let tokenId = $state(AUTO_TYPE_SEQUENCE_INSERTIONS[0]?.id ?? "");
  let parameterDraft = $state("1");
  let modifierMask = $state(0);
  let modifierCursor = $state<ModifierId>("control");
  let transformSourceId = $state("USERNAME");
  let transformId = $state<TransformId>("u");
  let recipeId = $state<string>(AUTO_TYPE_SEQUENCE_RECIPES[0]?.id ?? "");
  let suggestionIndex = $state(0);
  const categoryOptions = $derived(
    categories.map((value) => ({
      value,
      label: t(lang, `sequenceEditor.${value}`),
    })),
  );
  const tokens = $derived(insertionCatalog.filter((token) => token.category === category));
  const selectedToken = $derived(tokens.find((token) => token.id === tokenId) ?? tokens[0] ?? null);
  const tokenOptions = $derived(
    tokens.map((token) => ({
      value: token.id,
      label: token.category === "transforms" ? token.id : token.sequence,
    })),
  );
  const transformOptions = $derived(
    AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS.map((transform) => ({
      value: transform.id,
      label: t(lang, transform.label),
    })),
  );
  const modifierOptions = $derived(
    AUTO_TYPE_SEQUENCE_MODIFIERS.map((modifier) => ({
      value: modifier.id,
      label: t(lang, modifier.label),
    })),
  );
  const selectedModifiers = $derived(
    AUTO_TYPE_SEQUENCE_MODIFIERS.filter((modifier) => (modifierMask & modifier.flag) !== 0).map(
      (modifier) => modifier.id,
    ),
  );
  const insertionParameter = $derived(
    selectedToken ? parseInsertionParameter(parameterDraft, selectedToken.parameterKind) : null,
  );
  const insertionPreview = $derived.by(() => {
    if (!selectedToken || insertionParameter === null) return null;
    try {
      return insertionLiteral(selectedToken, insertionParameter);
    } catch {
      return null;
    }
  });
  const selectedRecipe = $derived(
    AUTO_TYPE_SEQUENCE_RECIPES.find((recipe) => recipe.id === recipeId) ??
      AUTO_TYPE_SEQUENCE_RECIPES[0] ??
      null,
  );
  const recipeOptions = $derived(
    AUTO_TYPE_SEQUENCE_RECIPES.map((recipe) => ({
      value: recipe.id,
      label: t(lang, recipe.label),
    })),
  );
  const activeSuggestionIndex = $derived(
    suggestionIndex < suggestions.length ? suggestionIndex : 0,
  );
  const selectedSuggestion = $derived(suggestions[activeSuggestionIndex] ?? null);
  const suggestionOptions = $derived(
    suggestions.map((sequence, index) => ({
      value: index,
      label: `${index + 1}. ${preview(sequence)}`,
    })),
  );

  let editor: HTMLTextAreaElement | null = null;
  let selectionStart = original.sequence.length;
  let selectionEnd = original.sequence.length;
  let request = 0;
  let disposed = false;
  onDestroy(() => {
    disposed = true;
    request += 1;
  });

  function preview(value: string): string {
    if (value.length <= 96) return value;
    // A shortened menu label must not split a Unicode scalar. The readonly
    // preview and applied draft always retain the complete original string.
    const unit = value.charCodeAt(95);
    return `${value.slice(0, unit >= 0xd800 && unit <= 0xdbff ? 95 : 96)}…`;
  }

  function captureSelection(target: HTMLTextAreaElement): void {
    if (disposed || busy || target !== editor) return;
    selectionStart = target.selectionStart;
    selectionEnd = target.selectionEnd;
  }

  function trackSelection(node: HTMLDivElement): { destroy: () => void } {
    const target = node.querySelector("textarea");
    if (!target) return { destroy: () => {} };
    editor = target;
    target.setSelectionRange(target.value.length, target.value.length);
    captureSelection(target);
    const capture = (): void => captureSelection(target);
    const events = ["select", "keyup", "input", "pointerup"] as const;
    for (const event of events) target.addEventListener(event, capture);
    return {
      destroy: () => {
        for (const event of events) target.removeEventListener(event, capture);
        if (editor === target) editor = null;
        request += 1;
      },
    };
  }

  function edit(event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement }): void {
    if (busy || disposed || !editor || event.currentTarget !== editor) return;
    request += 1;
    customDraft = event.currentTarget.value;
    mode = "override";
    operationInvalid = false;
    captureSelection(editor);
  }

  function selectMode(value: AutoTypeSequenceMode): void {
    if (busy || disposed || (value !== "inherit" && value !== "override")) return;
    request += 1;
    mode = value;
    operationInvalid = false;
  }

  function selectPanel(value: Panel): void {
    if (busy || disposed || !["insert", "recipes", "suggestions"].includes(value)) return;
    request += 1;
    panel = value;
  }

  function selectCategory(value: Category): void {
    if (busy || disposed || panel !== "insert" || !categories.includes(value)) return;
    request += 1;
    category = value;
    tokenId = insertionCatalog.find((token) => token.category === value)?.id ?? "";
    parameterDraft = defaultInsertionParameter(tokenId);
  }

  function selectToken(value: string): void {
    if (busy || disposed || panel !== "insert" || !tokens.some((token) => token.id === value))
      return;
    request += 1;
    tokenId = value;
    parameterDraft = defaultInsertionParameter(value);
  }

  function defaultInsertionParameter(id: string): string {
    if (id === "DELAY 1000") return "1000";
    if (id === "DELAY=200") return "200";
    return "1";
  }

  function selectTransformSource(value: string): void {
    if (
      busy ||
      disposed ||
      panel !== "insert" ||
      selectedToken?.category !== "transforms" ||
      !transformSources.some((source) => source.id === value)
    )
      return;
    request += 1;
    transformSourceId = value;
  }

  function selectTransformMode(value: TransformId): void {
    if (
      busy ||
      disposed ||
      panel !== "insert" ||
      selectedToken?.category !== "transforms" ||
      !AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS.some((transform) => transform.id === value)
    )
      return;
    request += 1;
    transformId = value;
  }

  function insertionLiteral(token: InsertionItem, parameter: number | undefined): string {
    // Custom items have already been admitted by the names-only snapshot
    // helper. Their dynamic identifiers must never enter the fixed builder.
    if (token.category === "customFields") return token.sequence;
    if (token.category === "transforms") {
      if (!transformSources.some((source) => source.id === transformSourceId)) {
        throw new Error("AUTOTYPE_SEQUENCE_TRANSFORM_INVALID");
      }
      return buildAutoTypeSequenceTransformInsertion(transformSourceId, transformId);
    }
    return token.parameterKind === "repeat"
      ? buildAutoTypeSequenceInsertion(token.id, parameter, modifierMask)
      : buildAutoTypeSequenceInsertion(token.id, parameter);
  }

  function parseInsertionParameter(
    value: string,
    parameterKind: ParameterKind,
  ): number | undefined | null {
    if (parameterKind === "none") return undefined;
    // Preserve the user's raw text. Empty, fractional, signed, exponential
    // or whitespace-padded input must never become an implicit integer.
    if (!/^[0-9]+$/.test(value)) return null;
    const parameter = Number(value);
    const maximum =
      parameterKind === "milliseconds"
        ? MAX_AUTO_TYPE_DELAY_MILLISECONDS
        : MAX_AUTO_TYPE_KEY_REPETITIONS;
    return Number.isSafeInteger(parameter) && parameter >= 0 && parameter <= maximum
      ? parameter
      : null;
  }

  function editParameter(
    event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement },
  ): void {
    if (
      busy ||
      disposed ||
      panel !== "insert" ||
      !selectedToken ||
      selectedToken.parameterKind === "none" ||
      !event.currentTarget.isConnected
    )
      return;
    request += 1;
    parameterDraft = event.currentTarget.value;
  }

  function selectModifiers(values: ModifierId[]): void {
    if (
      busy ||
      disposed ||
      panel !== "insert" ||
      selectedToken?.parameterKind !== "repeat" ||
      !Array.isArray(values)
    )
      return;
    let nextMask = 0;
    for (const id of values) {
      const modifier = AUTO_TYPE_SEQUENCE_MODIFIERS.find((candidate) => candidate.id === id);
      if (!modifier) return;
      nextMask |= modifier.flag;
    }
    if (!Number.isSafeInteger(nextMask) || nextMask < 0 || nextMask > 7) return;
    request += 1;
    modifierMask = nextMask;
  }

  function selectRecipe(value: string): void {
    if (
      busy ||
      disposed ||
      panel !== "recipes" ||
      !AUTO_TYPE_SEQUENCE_RECIPES.some((recipe) => recipe.id === value)
    )
      return;
    request += 1;
    recipeId = value;
  }

  function selectSuggestion(value: number): void {
    if (
      busy ||
      disposed ||
      loading ||
      panel !== "suggestions" ||
      !Number.isSafeInteger(value) ||
      value < 0 ||
      value >= suggestions.length
    )
      return;
    request += 1;
    suggestionIndex = value;
  }

  async function replaceDraft(value: string, caret: number): Promise<void> {
    if (busy || disposed) return;
    if (!isAutoTypeSequenceLiteral(value)) {
      request += 1;
      operationInvalid = true;
      return;
    }
    const target = editor;
    const sourceFocus = document.activeElement;
    const ownRequest = ++request;
    customDraft = value;
    mode = "override";
    operationInvalid = false;
    await tick();
    if (
      busy ||
      disposed ||
      ownRequest !== request ||
      !target ||
      editor !== target ||
      !target.isConnected ||
      target.disabled ||
      displayedSequence !== value ||
      document.activeElement !== sourceFocus
    )
      return;
    target.focus();
    if (document.activeElement !== target) return;
    target.setSelectionRange(caret, caret);
    captureSelection(target);
  }

  function insertToken(): void {
    if (
      busy ||
      disposed ||
      panel !== "insert" ||
      !selectedToken ||
      !editor ||
      !editor.isConnected ||
      editor.disabled
    )
      return;
    const parameter = parseInsertionParameter(parameterDraft, selectedToken.parameterKind);
    if (parameter === null || insertionPreview === null) return;
    captureSelection(editor);
    try {
      const insertion = insertionLiteral(selectedToken, parameter);
      const result = insertAutoTypeSequence(
        displayedSequence,
        insertion,
        selectionStart,
        selectionEnd,
      );
      void replaceDraft(result.value, result.caret);
    } catch {
      request += 1;
      operationInvalid = true;
    }
  }

  function useRecipe(id: string): void {
    if (busy || disposed || panel !== "recipes" || selectedRecipe?.id !== id) return;
    void replaceDraft(selectedRecipe.sequence, selectedRecipe.sequence.length);
  }

  function useSuggestion(value: string): void {
    if (busy || disposed || loading || panel !== "suggestions" || selectedSuggestion !== value)
      return;
    void replaceDraft(value, value.length);
  }

  function apply(): void {
    if (busy || disposed) return;
    if (!isAutoTypeSequenceLiteral(displayedSequence)) {
      request += 1;
      operationInvalid = true;
      return;
    }
    request += 1;
    onapply({ mode, sequence: customDraft });
  }

  function close(): void {
    if (busy || disposed) return;
    request += 1;
    onclose();
  }
</script>

<ModalShell
  title={t(lang, "sequenceEditor.title")}
  size="large"
  scrollable
  closeOnEscape={!busy}
  onclose={close}
>
  <div class="sequence-editor">
    <div class="sequence-field">
      <p class="settings-label">{t(lang, "sequenceEditor.mode")}</p>
      <RadioGroup
        value={mode}
        disabled={busy}
        size="compact"
        onchange={selectMode}
        ariaLabel={t(lang, "sequenceEditor.mode")}
        options={[
          { value: "inherit", label: t(lang, "sequenceEditor.inherit") },
          { value: "override", label: t(lang, "sequenceEditor.override") },
        ]}
      />
    </div>
    <div class="sequence-field">
      <label class="settings-label" for={`${fieldId}-sequence`}
        >{t(lang, "sequenceEditor.sequence")}</label
      >
      <div class="sequence-input" use:trackSelection>
        <TextField
          id={`${fieldId}-sequence`}
          value={displayedSequence}
          multiline
          rows={4}
          mono
          spellcheck={false}
          maxlength={65_536}
          disabled={busy}
          oninput={edit}
        />
      </div>
      <p class="settings-note">{t(lang, "sequenceEditor.hint")}</p>
      {#if !valid || operationInvalid}
        <p class="settings-note warn" role="alert">{t(lang, "sequenceEditor.invalid")}</p>
      {/if}
    </div>
    <RadioGroup
      value={panel}
      disabled={busy}
      size="compact"
      onchange={selectPanel}
      ariaLabel={t(lang, "sequenceEditor.title")}
      options={[
        { value: "insert", label: t(lang, "sequenceEditor.insert") },
        { value: "recipes", label: t(lang, "sequenceEditor.recipes") },
        { value: "suggestions", label: t(lang, "sequenceEditor.suggestions") },
      ]}
    />

    {#if panel === "insert"}
      <div class="sequence-panel">
        <div class="sequence-selectors">
          <div class="sequence-field">
            <label class="settings-label" for={`${fieldId}-category`}
              >{t(lang, "sequenceEditor.category")}</label
            >
            <Select
              id={`${fieldId}-category`}
              value={category}
              options={categoryOptions}
              disabled={busy}
              onchange={selectCategory}
            />
          </div>
          <div class="sequence-field">
            <label class="settings-label" for={`${fieldId}-token`}
              >{t(lang, "sequenceEditor.token")}</label
            >
            <Select
              id={`${fieldId}-token`}
              value={selectedToken?.id ?? ""}
              options={tokenOptions}
              disabled={busy || !selectedToken}
              onchange={selectToken}
            />
          </div>
        </div>
        {#if selectedToken?.parameterKind === "repeat"}
          <div class="sequence-selectors sequence-selectors--parameters">
            <div class="sequence-field">
              <p class="settings-label">{t(lang, "sequenceEditor.modifiers")}</p>
              <RadioGroup
                multiple
                bind:value={modifierCursor}
                values={selectedModifiers}
                options={modifierOptions}
                disabled={busy}
                size="compact"
                stretch={false}
                ariaLabel={t(lang, "sequenceEditor.modifiers")}
                onvalueschange={selectModifiers}
              />
            </div>
            <div class="sequence-field">
              <label class="settings-label" for={`${fieldId}-parameter`}
                >{t(lang, "sequenceEditor.repeatCount")}</label
              >
              <TextField
                id={`${fieldId}-parameter`}
                value={parameterDraft}
                numeric
                size="control"
                spellcheck={false}
                disabled={busy}
                invalid={insertionParameter === null}
                oninput={editParameter}
              />
            </div>
          </div>
          <div class="sequence-field">
            <p class="settings-note">{t(lang, "sequenceEditor.modifierHint")}</p>
            <p class="settings-note">{t(lang, "sequenceEditor.repeatHint")}</p>
          </div>
        {/if}
        {#if selectedToken?.category === "transforms"}
          <div class="sequence-selectors">
            <div class="sequence-field">
              <label class="settings-label" for={`${fieldId}-transform-source`}
                >{t(lang, "sequenceEditor.transformSource")}</label
              >
              <Select
                id={`${fieldId}-transform-source`}
                value={transformSourceId}
                options={transformSourceOptions}
                ariaLabel={t(lang, "sequenceEditor.transformSource")}
                disabled={busy}
                onchange={selectTransformSource}
              />
            </div>
            <div class="sequence-field">
              <label class="settings-label" for={`${fieldId}-transform-mode`}
                >{t(lang, "sequenceEditor.transformMode")}</label
              >
              <Select
                id={`${fieldId}-transform-mode`}
                value={transformId}
                options={transformOptions}
                ariaLabel={t(lang, "sequenceEditor.transformMode")}
                disabled={busy}
                onchange={selectTransformMode}
              />
            </div>
          </div>
        {/if}
        <div
          class="sequence-insertion"
          class:sequence-insertion--timed={selectedToken?.parameterKind === "milliseconds"}
        >
          {#if selectedToken?.parameterKind === "milliseconds"}
            <div class="sequence-field">
              <label class="settings-label" for={`${fieldId}-parameter`}
                >{t(lang, "sequenceEditor.milliseconds")}</label
              >
              <TextField
                id={`${fieldId}-parameter`}
                value={parameterDraft}
                numeric
                size="control"
                spellcheck={false}
                disabled={busy}
                invalid={insertionParameter === null}
                oninput={editParameter}
              />
            </div>
          {/if}
          <div class="sequence-field">
            <label class="settings-label" for={`${fieldId}-insertion-preview`}
              >{t(lang, "sequenceEditor.insertionPreview")}</label
            >
            <TextField
              id={`${fieldId}-insertion-preview`}
              value={insertionPreview ?? ""}
              readonly
              mono
              size="control"
              spellcheck={false}
            />
          </div>
          <div class="sequence-actions">
            <Button
              variant="field"
              disabled={busy || !valid || !selectedToken || insertionPreview === null}
              onclick={insertToken}
            >
              {t(lang, "sequenceEditor.insertToken")}
            </Button>
          </div>
        </div>
        {#if selectedToken?.parameterKind === "milliseconds"}
          <p class="settings-note">{t(lang, "sequenceEditor.delayHint")}</p>
        {/if}
        {#if selectedToken?.category === "otp"}
          <p class="settings-note">{t(lang, "sequenceEditor.otpHint")}</p>
        {/if}
        {#if selectedToken?.category === "selection"}
          <p class="settings-note">{t(lang, "sequenceEditor.selectionHint")}</p>
        {/if}
        {#if selectedToken?.category === "customFields"}
          <p class="settings-note">{t(lang, "sequenceEditor.customFieldsHint")}</p>
        {/if}
        {#if selectedToken?.category === "transforms"}
          <p class="settings-note">{t(lang, "sequenceEditor.transformHint")}</p>
        {/if}
        {#if insertionPreview === null}
          <p class="settings-note warn" role="alert">
            {t(
              lang,
              selectedToken?.category === "transforms"
                ? "sequenceEditor.transformInvalid"
                : "sequenceEditor.parameterInvalid",
            )}
          </p>
        {/if}
      </div>
    {:else if panel === "recipes" && selectedRecipe}
      {@const recipe = selectedRecipe}
      <div class="sequence-panel">
        <div class="sequence-field">
          <label class="settings-label" for={`${fieldId}-recipe`}
            >{t(lang, "sequenceEditor.recipes")}</label
          >
          <Select
            id={`${fieldId}-recipe`}
            value={recipe.id}
            options={recipeOptions}
            disabled={busy}
            onchange={selectRecipe}
          />
          <TextField
            value={recipe.sequence}
            readonly
            multiline
            rows={2}
            mono
            spellcheck={false}
            ariaLabel={t(lang, "sequenceEditor.sequence")}
          />
        </div>
        <div class="sequence-actions">
          <Button variant="field" disabled={busy} onclick={() => useRecipe(recipe.id)}>
            {t(lang, "sequenceEditor.useRecipe")}
          </Button>
        </div>
      </div>
    {:else if panel === "suggestions"}
      <div class="sequence-panel">
        {#if loading}<p class="settings-note" role="status">
            {t(lang, "sequenceEditor.loading")}
          </p>{/if}
        {#if error}<p class="settings-note warn" role="alert">{error}</p>{/if}
        {#if selectedSuggestion !== null}
          {@const suggestion = selectedSuggestion}
          <div class="sequence-field">
            <label class="settings-label" for={`${fieldId}-suggestion`}
              >{t(lang, "sequenceEditor.suggestions")}</label
            >
            <Select
              id={`${fieldId}-suggestion`}
              value={activeSuggestionIndex}
              options={suggestionOptions}
              disabled={busy || loading}
              onchange={selectSuggestion}
            />
            <TextField
              value={suggestion}
              readonly
              multiline
              rows={3}
              mono
              spellcheck={false}
              ariaLabel={t(lang, "sequenceEditor.sequence")}
            />
            <p class="settings-note" role="status">
              {t(lang, "sequenceEditor.suggestionCount", { count: suggestions.length })}
            </p>
          </div>
          <div class="sequence-actions">
            <Button
              variant="field"
              disabled={busy || loading || !isAutoTypeSequenceLiteral(suggestion)}
              onclick={() => useSuggestion(suggestion)}
              >{t(lang, "sequenceEditor.useSuggestion")}</Button
            >
          </div>
        {:else if !loading}
          <p class="settings-note">{t(lang, "sequenceEditor.emptySuggestions")}</p>
        {/if}
      </div>
    {/if}
  </div>
  {#snippet actions()}
    <Button disabled={busy} onclick={close}>{t(lang, "common.cancel")}</Button>
    <Button variant="primary" disabled={busy || !valid} onclick={apply}
      >{t(lang, "sequenceEditor.apply")}</Button
    >
  {/snippet}
</ModalShell>

<style>
  .sequence-editor,
  .sequence-panel {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .sequence-field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    min-width: 0;
  }

  .sequence-input {
    min-width: 0;
  }

  .sequence-selectors {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 10px;
    min-width: 0;
  }

  .sequence-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    min-width: 0;
  }

  .sequence-selectors--parameters {
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
  }

  .sequence-insertion {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: end;
    gap: 10px;
    min-width: 0;
  }

  .sequence-insertion--timed {
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr) auto;
  }

  .settings-label,
  .settings-note {
    margin: 0;
  }

  @media (max-width: 480px) {
    .sequence-selectors,
    .sequence-selectors--parameters,
    .sequence-insertion,
    .sequence-insertion--timed {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
