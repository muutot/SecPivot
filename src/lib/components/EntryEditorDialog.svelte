<script lang="ts">
  import { get } from "svelte/store";
  import { onDestroy, untrack } from "svelte";
  import type {
    EntryInput,
    EntryPatch,
    EntryFlags,
    VaultEntry,
    VaultGroup,
    CustomField,
    AttachmentInput,
    EntryAutoTypeConfig,
    WebsiteRulesChange,
    LinkedFieldsChange,
    EntryIconSelection,
  } from "$lib/types/vault";
  import { entryWindowPasswordHidden } from "$lib/utils/password-hiding";
  import { appSettings, isTauriRuntime } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import {
    vault,
    fileReloadApplying,
    vaultClosePending,
    isVaultClosePending,
  } from "$lib/services/vault";
  import { generatePassword, estimateEntropy, entropyLabel } from "$lib/utils/password";
  import { formatBytes } from "$lib/utils/format";
  import { toDateTimeInput } from "$lib/utils/date";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import { shortestMatchable } from "$lib/utils/match-url";
  import { runExclusiveTask } from "$lib/utils/session-state";
  import { resolveTemplateSecrets, resolveTemplateIcon } from "$lib/utils/templates";
  import { KEEPASS_COLORS, KEEPASS_ICON_CHOICES, keepassIconName } from "$lib/utils/keepass-icons";
  import GroupPicker from "$lib/components/GroupPicker.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import Select from "$lib/components/Select.svelte";
  import TotpQrButtons from "$lib/components/TotpQrButtons.svelte";
  import Toggle from "$lib/components/templates/form/Toggle.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import WebsiteRulesPanel from "$lib/components/WebsiteRulesPanel.svelte";
  import AutoTypeSequenceDialog from "$lib/components/AutoTypeSequenceDialog.svelte";
  import EntryIconDialog from "$lib/components/EntryIconDialog.svelte";
  import { buildVaultTreeIndex } from "$lib/utils/tree";
  import {
    isAutoTypeSequenceLiteral,
    type AutoTypeSequenceEdit,
  } from "$lib/utils/autotype-sequence";
  import { initialWebsiteDraft, WebsiteRulesDraft } from "$lib/utils/website-rule-draft";
  import {
    LinkedFieldsDraft,
    linkedFieldValue,
    copyLinkedFields,
  } from "$lib/utils/linked-field-draft";

  import Button from "$lib/components/templates/action/Button.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  interface Props {
    mode: "create" | "edit" | "edit-multi";
    groups: VaultGroup[];
    groupUuid: string;
    entry: VaultEntry | null;
    /** All selected entries in batch mode (`mode === "edit-multi"`). */
    entries: VaultEntry[];
    /** Entries offered as new-entry templates (create mode only); the direct
     *  children of the database's configured entry-templates group. */
    templates?: VaultEntry[];
    onclose: () => void;
    onsaved: (
      input: EntryInput | null,
      patch: EntryPatch | null,
      autotype: EntryAutoTypeConfig | null,
      flags?: EntryFlags | null,
      websiteRules?: WebsiteRulesChange | null,
      linkedFields?: LinkedFieldsChange | null,
    ) => Promise<void> | void;
  }

  let {
    mode,
    groups,
    groupUuid,
    entry,
    entries,
    onclose,
    onsaved,
    templates = [],
  }: Props = $props();

  let lang = $state($appSettings.general.language);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      lang = value.general.language;
    });
    return unsubscribe;
  });

  // The dialog is mounted per open (editorOpen), so `mode` never changes
  // during an instance's lifetime; capturing it once is intentional.
  // svelte-ignore state_referenced_locally
  const multi = mode === "edit-multi";
  const initialEntry = (() => entry)();
  const initialGroupUuid = (() => groupUuid)();
  const sourceBatchEntryUuids = (() => (multi ? entries.map((item) => item.uuid) : []))();
  /** Images stay with this editor instance's captured vault, like its group draft. */
  const sourceCustomIcons = (() => get(vault)?.customIcons ?? {})();
  const sourceIconRootUuid = (() => get(vault)?.root.uuid)();

  /** Guards against double-submit: the button disables while a save is in
   *  flight, and re-submits are ignored until the previous attempt settles. */
  let saving = $state(false);
  async function runSave(fire: () => Promise<void> | void): Promise<void> {
    await runExclusiveTask(
      () => saving,
      (running) => (saving = running),
      fire,
    );
  }

  /** Shared value of a field across batch targets, or `null` when the values
   * differ (KeePass's "multiple values" case). */
  function sharedValue(pick: (e: VaultEntry) => string): string | null {
    if (!multi) return pick(initialEntry as VaultEntry) ?? "";
    if (entries.length === 0) return "";
    const first = pick(entries[0]) ?? "";
    return entries.every((e) => (pick(e) ?? "") === first) ? first : null;
  }

  let title = $state(multi ? (sharedValue((e) => e.title) ?? "") : (initialEntry?.title ?? ""));
  let username = $state(
    multi ? (sharedValue((e) => e.username) ?? "") : (initialEntry?.username ?? ""),
  );
  let password = $state("");
  let passwordLoading = $state(false);
  /** Whether the current password is known. In single edit mode the value is
   * fetched on demand; saving before it settles would re-encrypt the entry
   * with an empty password (a data-loss wipe). True only once the load
   * succeeds (or there is nothing to preserve, e.g. create mode). */
  let passwordReady = $state(multi);
  let url = $state(multi ? (sharedValue((e) => e.url) ?? "") : (initialEntry?.url ?? ""));
  let notes = $state(multi ? (sharedValue((e) => e.notes) ?? "") : (initialEntry?.notes ?? ""));
  let tags = $state(multi ? (sharedValue((e) => e.tags ?? "") ?? "") : (initialEntry?.tags ?? ""));
  let overrideUrl = $state(multi ? "" : (initialEntry?.overrideUrl ?? ""));
  let qualityCheck = $state(multi ? true : (initialEntry?.qualityCheck ?? true));
  let foregroundHex = $state(multi ? "" : (initialEntry?.foregroundColor ?? ""));
  let website = $state(initialWebsiteDraft(!!initialEntry?.hasWebsiteRules));
  const websiteDraft = new WebsiteRulesDraft(
    !!initialEntry?.hasWebsiteRules,
    (value) => {
      website = value;
    },
    () =>
      templateAlive &&
      vault.getActiveSessionId() === editorSessionId &&
      get(vault)?.path === editorPath,
  );
  let totp = $state("");
  let totpLoading = $state(false);
  /** Whether the current TOTP seed is known. Same data-loss reasoning as
   * `passwordReady`: saving while the seed load is pending sends `totp:
   * undefined`, which the backend interprets as "remove the seed". */
  let totpReady = $state(multi);
  // KeePass "By default, new entries expire in the following number of days":
  // prefill the expiry on create mode (0 = leave empty, i.e. never expire).
  // Templates override this below when one is applied.
  const defaultExpireLocal = (() => {
    if (initialEntry || multi) return "";
    const days = get(appSettings).security.defaultExpireDays;
    if (!days || days <= 0) return "";
    return toDateTimeInput(new Date(Date.now() + days * 86_400_000).toISOString());
  })();
  let expiresLocal = $state(
    multi
      ? (sharedValue((e) => e.expires ?? "") ?? "")
      : initialEntry?.expires
        ? toDateTimeInput(initialEntry.expires)
        : defaultExpireLocal,
  );
  let iconIndex = $state<number | null>(multi ? null : (initialEntry?.icon ?? null));
  /** Whether the single-entry icon draft changed; untouched means the
   * backend keeps the entry's current icon (custom favicons survive
   * content-only edits). */
  let iconTouched = $state(false);
  /** Data URL of the entry's original database custom icon, if any.
   * Only single mode renders it, as the first icon option. */
  const initialCustomIconUrl =
    !multi && initialEntry?.customIcon ? sourceCustomIcons[initialEntry.customIcon] : undefined;
  /** Keep the library action flush with the final 9-column icon row. */
  const iconLibrarySpan = 9 - ((KEEPASS_ICON_CHOICES.length + (initialCustomIconUrl ? 1 : 0)) % 9);
  /** Whether the current draft uses a database custom icon. */
  let customIconSelected = $state(!!initialCustomIconUrl);
  let customIconUuid = $state<string | null>(multi ? null : (initialEntry?.customIcon ?? null));
  /** Explicit template fallback; ordinary custom picks preserve the native current fallback. */
  let templateIconFallback = $state<number | null | undefined>(undefined);
  const customIconUrl = $derived(
    customIconSelected && customIconUuid ? sourceCustomIcons[customIconUuid] : undefined,
  );
  interface EditorIconPicker {
    selection: EntryIconSelection;
    useDefault: boolean;
    revision: number | undefined;
    groupUuid: string;
    templateOperation: number;
  }
  let iconPicker = $state.raw<EditorIconPicker | null>(null);
  /** The header's glyph follows the built-in draft or original fallback;
   * a selected custom image takes precedence in the header snippet. */
  const headerIconName = $derived(keepassIconName(iconIndex ?? initialEntry?.icon ?? -1));
  let colorHex = $state(multi ? "" : (initialEntry?.color ?? ""));
  let targetGroupUuid = $state(initialEntry?.groupUuid ?? initialGroupUuid);
  let activeTab = $state<
    "fields" | "meta" | "autotype" | "keyvault" | "custom" | "attachments" | "websites"
  >("fields");
  let showPassword = $state(
    !entryWindowPasswordHidden(
      get(appSettings).security,
      get(appSettings).general.entryColumns.some(
        (column) => column.id === "password" && column.visible,
      ),
    ),
  );
  let generatorError = $state("");
  let customFields = $state<CustomField[]>(
    initialEntry?.customFields?.map((f) => ({ ...f })) ?? [],
  );
  const linksDraft = new LinkedFieldsDraft(initialEntry?.linkedFields);
  let linkedFields = $state(linksDraft.value);
  function linkedTarget(name: string) {
    return linkedFields?.links.find((link) => link.name === name.trim())?.target;
  }
  const linkedFieldsValid = $derived.by(() => {
    try {
      if (linkedFields) {
        copyLinkedFields(linkedFields);
        for (const link of linkedFields.links) {
          const aliases = customFields.filter((f) => f.name.trim() === link.name);
          if (aliases.length !== 1 || !aliases[0].protected) return false;
        }
      }
      return true;
    } catch {
      return false;
    }
  });
  function currentFieldValue(field: CustomField): string {
    const target = linkedTarget(field.name);
    return target
      ? linkedFieldValue(target, (name) =>
          name === "UserName"
            ? username.trim()
            : name === "Password"
              ? password
              : (customFields.find((f) => f.name.trim() === name)?.value ?? ""),
        )
      : field.value;
  }
  function linkedTargetLabel(name: string): string {
    const target = linkedTarget(name);
    if (!target) return "";
    return target.kind === "bitwardenFullName"
      ? t(lang, "editor.linkedFullName")
      : target.name === "UserName"
        ? t(lang, "columns.username")
        : target.name === "Password"
          ? t(lang, "columns.password")
          : target.name;
  }
  function unlinkCustomField(index: number): void {
    if (!protectedFieldsReady || !passwordReady || templateLoading) return;
    const field = customFields[index];
    if (!field) return;
    const value = currentFieldValue(field);
    linksDraft.unlink(field.name);
    linkedFields = linksDraft.value;
    customFields = customFields.map((f, i) => (i === index ? { ...f, value } : f));
  }
  /** Protected custom-field values are absent from `VaultEntry` snapshots, so
   * editing an existing entry must fetch them on demand. Saving before they
   * settle would overwrite protected values with empty strings (data-loss);
   * the editor gates the save until every protected value is loaded. */
  let protectedFieldsReady = $state(!initialEntry);
  let protectedFieldsLoading = $state(false);
  /** Indices of custom fields whose value input is currently revealed while
   * protected (password-type masking is only a display affordance; the actual
   * value is never part of the snapshot in the Tauri runtime). */
  let revealedCustomFields = $state<Set<number>>(new Set());
  /** Editor-local attachment state: `size` is display-only (shown in the UI)
   * and stripped before sending — the backend contract has no `size`. */
  type EditorAttachment = { name: string; size: number; data?: string };
  let attachments = $state<EditorAttachment[]>(
    initialEntry?.attachments?.map((a) => ({ name: a.name, size: a.size })) ?? [],
  );
  let fileInputEl: HTMLInputElement | undefined = $state();
  /** Entry Auto-Type editor state (single mode only; batch edits never touch it). */
  let autoTypeEnabled = $state(multi ? true : (initialEntry?.autoType?.enabled ?? true));
  let autoTypeDefaultSeq = $state(multi ? "" : (initialEntry?.autoType?.defaultSequence ?? ""));
  type EditorAssociation = { window: string; sequence: string };
  let autoTypeAssociations = $state<EditorAssociation[]>(
    multi ? [] : (initialEntry?.autoType?.associations ?? []).map((a) => ({ ...a })),
  );
  interface EntrySequenceDraft {
    edit: AutoTypeSequenceEdit;
    association: EditorAssociation | null;
    groupUuid: string;
    revision: number;
    templateOperation: number;
    inheritedSequence: string;
    customFieldNames: string[];
    suggestions: string[];
    loading: boolean;
    error: string;
  }
  let sequenceDraft = $state<EntrySequenceDraft | null>(null);

  /** In batch mode every optional field starts "untouched": the displayed
   * placeholder (`多个值`) is not the real value, and a field is applied to
   * all targets only once the user edits it (KeePass multi-edit semantics). */
  const untouched = $state(new Set<string>());
  if (multi) {
    for (const key of [
      "title",
      "username",
      "password",
      "url",
      "notes",
      "totp",
      "expires",
      "icon",
      "color",
      "tags",
    ]) {
      untouched.add(key);
    }
  }
  const titleMulti = $derived(multi && sharedValue((e) => e.title) === null);
  const usernameMulti = $derived(multi && sharedValue((e) => e.username) === null);
  const urlMulti = $derived(multi && sharedValue((e) => e.url) === null);
  const notesMulti = $derived(multi && sharedValue((e) => e.notes) === null);
  const tagsMulti = $derived(multi && sharedValue((e) => e.tags ?? "") === null);
  const expiresMulti = $derived(multi && sharedValue((e) => e.expires ?? "") === null);
  const iconMulti = $derived(multi && new Set(entries.map((e) => e.icon ?? -1)).size > 1);
  const colorMulti = $derived(multi && new Set(entries.map((e) => e.color ?? "")).size > 1);

  function markTouched(key: string): void {
    untouched.delete(key);
  }

  /** In the Tauri runtime the current password must be fetched on demand.
   * Batch mode never loads passwords (KeePass shows `<multiple values>`). */
  $effect(() => {
    if (multi) return;
    const targetUuid = entry?.uuid;
    const sessionId = vault.getActiveSessionId();
    password = "";
    // Create mode (no entry yet): nothing to preserve, so the field is ready.
    if (!targetUuid) {
      passwordReady = true;
      return;
    }
    passwordLoading = true;
    passwordReady = false;
    if (!sessionId) return;
    void vault
      .callInSession(sessionId, () => vault.getEntryPassword(targetUuid))
      .then((value) => {
        if (vault.getActiveSessionId() !== sessionId) return;
        password = value;
        passwordLoading = false;
        passwordReady = true;
      })
      .catch(() => {
        if (vault.getActiveSessionId() !== sessionId) return;
        passwordLoading = false;
        // The value is unknown, so saving must not overwrite it with an empty
        // one; keep the field gated (the save button stays disabled).
        passwordReady = false;
      });
  });

  /** TOTP seeds are not part of the snapshot; fetch on demand when editing.
   * Batch mode never loads seeds. */
  $effect(() => {
    if (multi) return;
    const targetUuid = entry?.uuid;
    const sessionId = vault.getActiveSessionId();
    totp = "";
    // Create mode: no existing seed to preserve; the empty field is the user's
    // intent (no seed). Entry without a seed: nothing to preserve either.
    if (!targetUuid || !entry?.hasTotp) {
      totpReady = true;
      return;
    }
    totpLoading = true;
    totpReady = false;
    if (!sessionId) return;
    void vault
      .callInSession(sessionId, () => vault.getEntryTotp(targetUuid))
      .then((value) => {
        if (vault.getActiveSessionId() !== sessionId) return;
        totp = value ?? "";
        totpLoading = false;
        totpReady = true;
      })
      .catch(() => {
        if (vault.getActiveSessionId() !== sessionId) return;
        totpLoading = false;
        // Unknown seed: keep the save gated so it is not wiped.
        totpReady = false;
      });
  });

  const entropy = $derived(estimateEntropy(password));
  const strength = $derived(entropyLabel(entropy));

  /** Names of protected custom fields carried by the original snapshot. Captured
   * from the immutable `initialEntry` (not the mutable editor state) so the
   * load effect below never re-runs on its own writes. */
  const initialProtectedNames = (
    multi || !initialEntry ? [] : (initialEntry.customFields ?? []).filter((f) => f.protected)
  ).map((f) => f.name);
  /** UUID of the entry the protected fields were already loaded for. */
  let protectedFieldsLoadedFor = $state<string | null>(null);

  /** Protected custom-field values are absent from the snapshot; fetch them on
   * demand when editing an existing entry so saving never overwrites them with
   * empty strings. Create mode starts with fresh fields (no values to keep). */
  $effect(() => {
    if (multi) return;
    const targetUuid = entry?.uuid;
    if (!targetUuid || initialProtectedNames.length === 0) {
      protectedFieldsReady = true;
      return;
    }
    if (protectedFieldsLoadedFor === targetUuid) return;
    const sessionId = vault.getActiveSessionId();
    if (!sessionId) return;
    protectedFieldsLoading = true;
    protectedFieldsReady = false;
    void Promise.all(
      initialProtectedNames.map(async (name) => {
        const value = await vault.callInSession(sessionId, () =>
          vault.getCustomFieldValue(targetUuid, name),
        );
        return { name, value };
      }),
    )
      .then((resolved) => {
        if (vault.getActiveSessionId() !== sessionId) return;
        const values = new Map(resolved.map((r) => [r.name, r.value]));
        customFields = customFields.map((f) => {
          if (!f.protected) return f;
          const value = values.get(f.name);
          return value === undefined ? f : { ...f, value: value ?? "" };
        });
        protectedFieldsLoading = false;
        protectedFieldsReady = true;
        protectedFieldsLoadedFor = targetUuid;
      })
      .catch(() => {
        if (vault.getActiveSessionId() !== sessionId) return;
        protectedFieldsLoading = false;
        // Unknown values: keep the save gated so protected fields are not wiped.
        protectedFieldsReady = false;
      });
  });

  function generate(): void {
    const settings = get(appSettings);
    generatorError = "";
    try {
      password = generatePassword(settings.database.generator, lang);
      showPassword = true;
      markTouched("password");
    } catch (error) {
      generatorError = error instanceof Error ? error.message : String(error);
    }
  }

  function addCustomField(): void {
    customFields = [...customFields, { name: "", value: "", protected: false }];
    revealedCustomFields = new Set();
  }

  function updateCustomField(index: number, patch: Partial<CustomField>): void {
    if (!protectedFieldsReady || !passwordReady || templateLoading) return;
    const field = customFields[index];
    if (!field) return;
    const value = currentFieldValue(field);
    linksDraft.edit(field, patch);
    linkedFields = linksDraft.value;
    // Detaching preserves the current resolved value, including after target edits.
    customFields = customFields.map((f, i) => (i === index ? { ...f, value, ...patch } : f));
  }

  function toggleCustomFieldProtected(index: number): void {
    const field = customFields[index];
    if (!field) return;
    const nowProtected = !field.protected;
    updateCustomField(index, { protected: nowProtected });
    if (!nowProtected) {
      const next = new Set(revealedCustomFields);
      next.delete(index);
      revealedCustomFields = next;
    }
  }

  function toggleCustomFieldReveal(index: number): void {
    const next = new Set(revealedCustomFields);
    if (next.has(index)) next.delete(index);
    else next.add(index);
    revealedCustomFields = next;
  }

  function removeCustomField(index: number): void {
    linksDraft.unlink(customFields[index].name);
    linkedFields = linksDraft.value;
    customFields = customFields.filter((_, i) => i !== index);
    const next = new Set<number>();
    for (const i of revealedCustomFields) {
      if (i < index) next.add(i);
      else if (i > index) next.add(i - 1);
    }
    revealedCustomFields = next;
  }

  // ---------------------------------------------------------------------------
  // KeyVault (KeePassRPC per-entry match config, stored in `KPRPC JSON`)
  // ---------------------------------------------------------------------------

  const KPRPC_FIELD = "KPRPC JSON";
  type KeyVaultAccuracy = "Exact" | "Hostname" | "Domain";
  type KeyVaultRule = { value: string; regex: boolean; block: boolean };
  /** `KPRPC JSON` is managed by the KeyVault tab, so it is hidden from the
   * custom-fields tab (but stays in `customFields` state so both KeyVault and
   * the backend's `sync_custom_fields` still read/write it). */
  const visibleCustomFields = $derived(customFields.filter((f) => f.name !== KPRPC_FIELD));

  let kvAccuracy = $state<KeyVaultAccuracy>("Domain");
  let kvRules = $state<KeyVaultRule[]>([]);
  /** A protected `KPRPC JSON` field's value is absent from the snapshot, so it
   * cannot be edited structurally (would be wiped as empty). */
  let kprpcProtected = $state(
    multi ||
      !initialEntry ||
      !!initialEntry.customFields?.find((f) => f.name === KPRPC_FIELD)?.protected,
  );

  /** Real URL pasted for identification (from Kee's `FindLogins urls=[...]`). */
  let kvIdentifyInput = $state("");
  /** Shortest-matchable suggestion, empty until identified. */
  let kvIdentifySuggestion = $state("");
  /** Explains the suggestion or an error; `urlHost` of the input is appended. */
  let kvIdentifyMessage = $state("");

  function parseKprpcField(): void {
    const field = customFields.find((f) => f.name === KPRPC_FIELD);
    if (!field) {
      kvAccuracy = "Domain";
      kvRules = [];
      return;
    }
    let config: Record<string, unknown> = {};
    try {
      config = JSON.parse(field.value) as Record<string, unknown>;
    } catch {
      kvAccuracy = "Domain";
      kvRules = [];
      return;
    }
    kvAccuracy = config.blockHostnameOnlyMatch
      ? "Exact"
      : config.blockDomainOnlyMatch
        ? "Hostname"
        : "Domain";
    const list = (key: string): string[] =>
      Array.isArray(config[key])
        ? (config[key] as unknown[]).filter((v): v is string => typeof v === "string")
        : [];
    kvRules = [
      ...list("altURLs").map((value) => ({ value, regex: false, block: false })),
      ...list("regExURLs").map((value) => ({ value, regex: true, block: false })),
      ...list("blockedURLs").map((value) => ({ value, regex: false, block: true })),
      ...list("regExBlockedURLs").map((value) => ({ value, regex: true, block: true })),
    ];
  }

  /** Rebuild the `KPRPC JSON` custom field from the structured tab state so the
   * custom-fields tab and the backend stay in sync with the KeyVault UI. */
  function syncKprpcField(): void {
    if (kprpcProtected) return;
    const trimmed = kvRules.map((r) => r.value.trim()).filter(Boolean).length;
    const empty = trimmed === 0 && kvAccuracy === "Domain";
    if (empty) {
      customFields = customFields.filter((f) => f.name !== KPRPC_FIELD);
      return;
    }
    const config = {
      version: 1,
      altURLs: kvRules
        .filter((r) => !r.regex && !r.block)
        .map((r) => r.value.trim())
        .filter(Boolean),
      regExURLs: kvRules
        .filter((r) => r.regex && !r.block)
        .map((r) => r.value.trim())
        .filter(Boolean),
      blockedURLs: kvRules
        .filter((r) => !r.regex && r.block)
        .map((r) => r.value.trim())
        .filter(Boolean),
      regExBlockedURLs: kvRules
        .filter((r) => r.regex && r.block)
        .map((r) => r.value.trim())
        .filter(Boolean),
      blockHostnameOnlyMatch: kvAccuracy === "Exact",
      blockDomainOnlyMatch: kvAccuracy === "Hostname",
    };
    const json = JSON.stringify(config);
    const index = customFields.findIndex((f) => f.name === KPRPC_FIELD);
    customFields =
      index >= 0
        ? customFields.map((f, i) => (i === index ? { ...f, value: json, protected: false } : f))
        : [...customFields, { name: KPRPC_FIELD, value: json, protected: false }];
  }

  function addKeyVaultRule(): void {
    kvRules = [...kvRules, { value: "", regex: false, block: false }];
    syncKprpcField();
  }

  function updateKeyVaultRule(index: number, patch: Partial<KeyVaultRule>): void {
    kvRules = kvRules.map((r, i) => (i === index ? { ...r, ...patch } : r));
    syncKprpcField();
  }

  function removeKeyVaultRule(index: number): void {
    kvRules = kvRules.filter((_, i) => i !== index);
    syncKprpcField();
  }

  /** Identify the shortest URL that matches the pasted real address under the
   * currently selected accuracy, and append it as a "match" rule. */
  function identifyMatchable(): void {
    const raw = kvIdentifyInput.trim();
    if (!raw) return;
    const result = shortestMatchable(raw, kvAccuracy);
    if (!result) {
      kvIdentifyMessage = t(lang, "editor.unrecognizedUrl");
      kvIdentifySuggestion = "";
      return;
    }
    kvIdentifyMessage = t(lang, "editor.suggestUrl");
    kvIdentifySuggestion = result;
  }

  function applyIdentifySuggestion(): void {
    if (!kvIdentifySuggestion) return;
    kvRules = [...kvRules, { value: kvIdentifySuggestion, regex: false, block: false }];
    kvIdentifySuggestion = "";
    kvIdentifyInput = "";
    kvIdentifyMessage = "";
    syncKprpcField();
  }

  function setKeyVaultAccuracy(accuracy: KeyVaultAccuracy): void {
    kvAccuracy = accuracy;
    syncKprpcField();
  }

  /** Switch tabs; re-parse the KeyVault state when entering its tab so raw
   * edits made in the custom-fields tab are reflected structurally. */
  function activateTab(
    tab: "fields" | "meta" | "autotype" | "custom" | "attachments" | "keyvault" | "websites",
  ): void {
    if (sequenceDraft) return;
    activeTab = tab;
    if (tab === "keyvault") {
      // Recompute protection from the live field list (it may have been
      // unprotected in the custom tab after the dialog opened).
      kprpcProtected =
        multi || !initialEntry || !!customFields.find((f) => f.name === KPRPC_FIELD)?.protected;
      parseKprpcField();
    }
  }

  function pickFiles(): void {
    fileInputEl?.click();
  }

  function readFileAsBase64(file: File): Promise<string> {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result).split(",")[1] ?? "");
      reader.onerror = () => reject(new Error(t(lang, "detail.readFileFailed")));
      reader.readAsDataURL(file);
    });
  }

  async function handleFiles(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const files = input.files ? Array.from(input.files) : [];
    input.value = "";
    if (!files.length) return;
    for (const file of files) {
      const data = await readFileAsBase64(file);
      attachments = [...attachments, { name: file.name, size: file.size, data }];
    }
  }

  function removeAttachment(index: number): void {
    attachments = attachments.filter((_, i) => i !== index);
  }

  function pickIcon(index: number): void {
    if (
      !entryIconSourceCurrent() ||
      iconPicker ||
      !Number.isInteger(index) ||
      index < 0 ||
      index > 68
    )
      return;
    markTouched("icon");
    iconTouched = true;
    const reset = !customIconSelected && iconIndex === index;
    templateIconFallback = undefined;
    customIconSelected = false;
    customIconUuid = null;
    iconIndex = reset ? null : index;
  }

  function pickCustomIcon(): void {
    if (!entryIconSourceCurrent() || iconPicker || !initialCustomIconUrl) return;
    markTouched("icon");
    iconTouched = true;
    iconIndex = null;
    customIconUuid = initialEntry?.customIcon ?? null;
    templateIconFallback = undefined;
    customIconSelected = true;
  }

  function entryIconSourceCurrent(): boolean {
    const state = get(vault);
    if (
      multi &&
      (!state ||
        state.revision !== editorSequenceRevision ||
        !sourceBatchEntryUuids.length ||
        sourceBatchEntryUuids.length > 100_000 ||
        new Set(sourceBatchEntryUuids).size !== sourceBatchEntryUuids.length ||
        entries.length !== sourceBatchEntryUuids.length ||
        !sourceBatchEntryUuids.every(
          (uuid, index) =>
            entries[index]?.uuid === uuid && buildVaultTreeIndex(state.root).entryByUuid.has(uuid),
        ))
    )
      return false;
    return (
      templateAlive &&
      editorCurrent &&
      !saving &&
      !templateLoading &&
      !sequenceDraft &&
      passwordReady &&
      totpReady &&
      protectedFieldsReady &&
      !get(fileReloadApplying) &&
      !isVaultClosePending() &&
      vault.getActiveSessionId() === editorSessionId &&
      (editorSessionId ? vault.getSessionEpoch(editorSessionId) : undefined) ===
        editorSequenceEpoch &&
      state?.path === editorPath &&
      !state?.readOnly &&
      !!sourceIconRootUuid &&
      state?.root.uuid === sourceIconRootUuid
    );
  }

  function entryIconPickerCurrent(picker: EditorIconPicker): boolean {
    return (
      iconPicker === picker &&
      entryIconSourceCurrent() &&
      get(vault)?.revision === picker.revision &&
      targetGroupUuid === picker.groupUuid &&
      templateOperation === picker.templateOperation
    );
  }

  function openEntryIconPicker(): void {
    if (iconPicker || !entryIconSourceCurrent()) return;
    const index = iconIndex ?? initialEntry?.icon ?? 48;
    iconPicker = {
      selection:
        customIconSelected && customIconUuid && sourceCustomIcons[customIconUuid]
          ? { kind: "custom", uuid: customIconUuid }
          : {
              kind: "builtIn",
              index: Number.isInteger(index) && index >= 0 && index <= 68 ? index : 48,
            },
      useDefault: iconIndex === null && !customIconSelected,
      revision: get(vault)?.revision,
      groupUuid: targetGroupUuid,
      templateOperation,
    };
  }

  function closeEntryIconPicker(picker: EditorIconPicker): void {
    if (!saving && iconPicker === picker) iconPicker = null;
  }

  function applyEntryIconPicker(
    picker: EditorIconPicker,
    selection: EntryIconSelection | null,
  ): void {
    if (!entryIconPickerCurrent(picker)) return;
    let customUuid: string | null = null;
    if (selection?.kind === "custom") {
      if (!/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(selection.uuid))
        return;
      const matches = Object.keys(sourceCustomIcons).filter(
        (uuid) => uuid.toLowerCase() === selection.uuid.toLowerCase(),
      );
      if (matches.length !== 1) return;
      customUuid = matches[0];
    } else if (
      selection &&
      (selection.kind !== "builtIn" ||
        !Number.isInteger(selection.index) ||
        selection.index < 0 ||
        selection.index > 68)
    ) {
      return;
    }
    markTouched("icon");
    iconTouched = true;
    customIconUuid = customUuid;
    customIconSelected = customUuid !== null;
    if (customUuid === null) templateIconFallback = undefined;
    iconIndex = selection?.kind === "builtIn" ? selection.index : null;
    iconPicker = null;
  }

  function pickColor(color: string): void {
    markTouched("color");
    colorHex = colorHex.toUpperCase() === color ? "" : color;
  }

  function clearColor(): void {
    markTouched("color");
    colorHex = "";
  }

  // ---------------------------------------------------------------------------
  // Template prefill (create mode only)
  // ---------------------------------------------------------------------------

  /** Selected template uuid; `""` = blank entry. */
  let templateUuid = $state("");
  /** True while the template's snapshot-hidden values (password, TOTP seed,
   *  protected custom fields) are being fetched; the save gate stays closed. */
  let templateLoading = $state(false);
  let templateError = $state("");
  let templateOperation = 0;
  let templateAlive = true;
  let editorCurrent = $state(true);
  let appliedTemplateUuid = "";
  const editorSessionId = vault.getActiveSessionId();
  const editorPath = get(vault)?.path;
  const editorSequenceEpoch = editorSessionId ? vault.getSessionEpoch(editorSessionId) : undefined;
  const editorSequenceRevision = get(vault)?.revision;
  const unsubscribeTemplateSession = vault.subscribe((state) => {
    if (iconPicker && !entryIconPickerCurrent(iconPicker)) iconPicker = null;
    const draft = sequenceDraft;
    if (
      draft &&
      (state?.revision !== draft.revision ||
        state?.readOnly ||
        vault.getActiveSessionId() !== editorSessionId ||
        (editorSessionId ? vault.getSessionEpoch(editorSessionId) : undefined) !==
          editorSequenceEpoch)
    ) {
      sequenceDraft = null;
    }
    if (
      vault.getActiveSessionId() !== editorSessionId ||
      state?.path !== editorPath ||
      (editorSessionId ? vault.getSessionEpoch(editorSessionId) : undefined) !==
        editorSequenceEpoch ||
      state?.root.uuid !== sourceIconRootUuid
    ) {
      editorCurrent = false;
      templateOperation += 1;
      templateLoading = false;
      websiteDraft.dispose();
    }
  });
  onDestroy(() => {
    // KeePass remembers the editor choice on close, including Cancel. Only
    // the boolean is stored; a lost source owner cannot publish a stale choice.
    if (
      editorCurrent &&
      vault.getActiveSessionId() === editorSessionId &&
      get(vault)?.path === editorPath
    ) {
      appSettings.updateSecurity("hideInEntryWindow", !showPassword);
    }
    showPassword = false;
    password = "";
    sequenceDraft = null;
    iconPicker = null;
    templateAlive = false;
    templateOperation += 1;
    unsubscribeTemplateSession();
    websiteDraft.dispose();
  });

  $effect(() => {
    void $fileReloadApplying;
    void $vaultClosePending;
    if (iconPicker && !entryIconPickerCurrent(iconPicker)) iconPicker = null;
  });

  function sequenceOwnerCurrent(draft: EntrySequenceDraft): boolean {
    const state = get(vault);
    return (
      sequenceDraft === draft &&
      templateAlive &&
      editorCurrent &&
      !saving &&
      !templateLoading &&
      !get(fileReloadApplying) &&
      !isVaultClosePending() &&
      vault.getActiveSessionId() === editorSessionId &&
      (editorSessionId ? vault.getSessionEpoch(editorSessionId) : undefined) ===
        editorSequenceEpoch &&
      state?.path === editorPath &&
      !state?.readOnly &&
      state?.revision === draft.revision &&
      targetGroupUuid === draft.groupUuid &&
      templateOperation === draft.templateOperation &&
      (draft.association === null || autoTypeAssociations.includes(draft.association))
    );
  }

  function effectiveGroupSequence(): string {
    const root = get(vault)?.root;
    if (!root) return "{USERNAME}{TAB}{PASSWORD}{ENTER}";
    const byId = buildVaultTreeIndex(root).groupByUuid;
    let group = byId.get(targetGroupUuid);
    const seen = new Set<string>();
    while (group && seen.size < 100_000 && !seen.has(group.uuid)) {
      seen.add(group.uuid);
      const sequence = group.autoType?.defaultSequence;
      if (sequence?.length) return sequence;
      group = group.parentUuid === null ? undefined : byId.get(group.parentUuid);
    }
    return "{USERNAME}{TAB}{PASSWORD}{ENTER}";
  }

  function openEntrySequenceEditor(association: EditorAssociation | null = null): void {
    const state = get(vault);
    if (
      multi ||
      saving ||
      templateLoading ||
      get(fileReloadApplying) ||
      isVaultClosePending() ||
      !editorCurrent ||
      sequenceDraft ||
      !state ||
      state.readOnly ||
      state.revision !== editorSequenceRevision ||
      vault.getActiveSessionId() !== editorSessionId ||
      (editorSessionId ? vault.getSessionEpoch(editorSessionId) : undefined) !==
        editorSequenceEpoch ||
      (association && !autoTypeAssociations.includes(association))
    )
      return;
    const sequence = association?.sequence ?? autoTypeDefaultSeq;
    const inherited =
      association && autoTypeDefaultSeq.length ? autoTypeDefaultSeq : effectiveGroupSequence();
    sequenceDraft = {
      edit: { mode: sequence.length ? "override" : "inherit", sequence },
      association,
      groupUuid: targetGroupUuid,
      revision: state.revision,
      templateOperation,
      inheritedSequence: inherited,
      suggestions: [],
      loading: false,
      error: "",
      // Match the editor's existing Save name normalization, without values.
      customFieldNames: visibleCustomFields.map((field) => field.name.trim()),
    };
    if (isTauriRuntime()) void loadEntrySequenceSuggestions(sequenceDraft);
  }

  async function loadEntrySequenceSuggestions(draft: EntrySequenceDraft): Promise<void> {
    if (draft.loading || !sequenceOwnerCurrent(draft) || !editorSessionId) return;
    draft.loading = true;
    try {
      const result = await vault.callInSession(editorSessionId, () =>
        vault.getAutoTypeSequenceSuggestions(draft.groupUuid, draft.revision, () =>
          sequenceOwnerCurrent(draft),
        ),
      );
      if (sequenceOwnerCurrent(draft)) draft.suggestions = result.sequences;
    } catch {
      if (sequenceOwnerCurrent(draft)) draft.error = t(lang, "sequenceEditor.readFailed");
    } finally {
      if (sequenceDraft === draft) draft.loading = false;
    }
  }

  function closeEntrySequenceEditor(draft: EntrySequenceDraft): void {
    if (!saving && sequenceDraft === draft) sequenceDraft = null;
  }

  function applyEntrySequenceEditor(draft: EntrySequenceDraft, edited: AutoTypeSequenceEdit): void {
    if (
      !sequenceOwnerCurrent(draft) ||
      !["inherit", "override"].includes(edited.mode) ||
      (edited.mode === "override" && !isAutoTypeSequenceLiteral(edited.sequence))
    )
      return;
    const sequence = edited.mode === "inherit" ? "" : edited.sequence;
    if (draft.association) draft.association.sequence = sequence;
    else autoTypeDefaultSeq = sequence;
    sequenceDraft = null;
  }

  $effect(() => {
    const draft = sequenceDraft;
    if (draft && ($fileReloadApplying || $vaultClosePending || !sequenceOwnerCurrent(draft)))
      sequenceDraft = null;
  });

  function loadWebsiteRules(): void {
    if (multi || !initialEntry || !editorSessionId || saving || templateLoading) return;
    void websiteDraft.load(() =>
      vault.callInSession(editorSessionId, () => vault.getEntryWebsiteRules(initialEntry.uuid)),
    );
  }
  $effect(() => {
    if (!multi && initialEntry?.hasWebsiteRules) untrack(loadWebsiteRules);
  });
  const websiteConflict = $derived(!multi && website.enabled && !!overrideUrl.trim());
  const websiteUnavailable = $derived(!multi && (!website.ready || website.loading));

  /** Prefill the new entry from the selected template. Values hidden from the
   *  snapshot are fetched on demand (same pattern as the edit-mode effects
   *  above); attachments are not copied — their payloads are not part of the
   *  snapshot and cannot be re-fetched wholesale. The target group stays the
   *  caller's choice, never the template's own group. */
  async function applyTemplate(uuid: string): Promise<void> {
    if (
      mode !== "create" ||
      !templateAlive ||
      !editorCurrent ||
      saving ||
      iconPicker ||
      sequenceDraft ||
      get(fileReloadApplying) ||
      isVaultClosePending()
    )
      return;
    const template: VaultEntry | undefined = uuid
      ? templates.find((t) => t.uuid === uuid)
      : {
          uuid: "",
          groupUuid: targetGroupUuid,
          title: "",
          username: "",
          password: "",
          url: "",
          notes: "",
          hasTotp: false,
          customFields: [],
        };
    if (!template) return;
    const sessionId = vault.getActiveSessionId();
    const sourceState = get(vault);
    const sourceRoot = sourceState?.root;
    const sourceRevision = sourceState?.revision;
    const sourceEpoch = sessionId ? vault.getSessionEpoch(sessionId) : undefined;
    const group = targetGroupUuid;
    const operation = ++templateOperation;
    const current = () => {
      const state = get(vault);
      return (
        templateAlive &&
        editorCurrent &&
        operation === templateOperation &&
        !saving &&
        !iconPicker &&
        !sequenceDraft &&
        !get(fileReloadApplying) &&
        !isVaultClosePending() &&
        sessionId === editorSessionId &&
        vault.getActiveSessionId() === sessionId &&
        (sessionId ? vault.getSessionEpoch(sessionId) : undefined) === sourceEpoch &&
        sourceEpoch === editorSequenceEpoch &&
        state?.path === editorPath &&
        !state?.readOnly &&
        !!sourceRoot &&
        state?.root === sourceRoot &&
        state?.revision === sourceRevision &&
        state?.root.uuid === sourceIconRootUuid &&
        targetGroupUuid === group &&
        (!uuid || templates.find((entry) => entry.uuid === uuid) === template)
      );
    };
    if (!current() || (uuid && !sessionId)) return;
    templateError = "";
    templateUuid = uuid;
    templateLoading = true;
    try {
      const templateIcon = resolveTemplateIcon(template, sourceCustomIcons);
      const resolved =
        uuid && sessionId
          ? await resolveTemplateSecrets(template, {
              password: () => vault.callInSession(sessionId, () => vault.getEntryPassword(uuid)),
              totp: () => vault.callInSession(sessionId, () => vault.getEntryTotp(uuid)),
              field: (name) =>
                vault.callInSession(sessionId, () => vault.getCustomFieldValue(uuid, name)),
              websiteRules: () =>
                vault.callInSession(sessionId, () => vault.getEntryWebsiteRules(uuid)),
            })
          : {
              password: "",
              totp: "",
              customFields: [],
              websiteRules: null,
              linkedFields: undefined,
            };
      if (!current()) return;
      title = template.title;
      username = template.username;
      password = resolved.password;
      url = template.url;
      notes = template.notes;
      tags = template.tags ?? "";
      overrideUrl = template.overrideUrl ?? "";
      qualityCheck = template.qualityCheck ?? true;
      foregroundHex = template.foregroundColor ?? "";
      colorHex = template.color ?? "";
      expiresLocal = template.expires ? toDateTimeInput(template.expires) : "";
      iconIndex = templateIcon.kind === "builtIn" ? templateIcon.index : null;
      iconTouched = true;
      customIconSelected = templateIcon.kind === "custom";
      customIconUuid =
        templateIcon.kind === "custom"
          ? (Object.keys(sourceCustomIcons).find(
              (key) => key.toLowerCase() === templateIcon.uuid,
            ) ?? null)
          : null;
      templateIconFallback = templateIcon.kind === "custom" ? templateIcon.fallback : undefined;
      totp = resolved.totp;
      customFields = resolved.customFields;
      linksDraft.replace(resolved.linkedFields);
      linkedFields = linksDraft.value;
      websiteDraft.replace(resolved.websiteRules);
      revealedCustomFields = new Set();
      autoTypeEnabled = template.autoType?.enabled ?? true;
      autoTypeDefaultSeq = template.autoType?.defaultSequence ?? "";
      autoTypeAssociations = (template.autoType?.associations ?? []).map((a) => ({ ...a }));
      appliedTemplateUuid = uuid;
    } catch {
      if (!current()) return;
      templateUuid = appliedTemplateUuid;
      templateError = t(lang, "editor.templateLoadFailed");
    } finally {
      if (templateAlive && operation === templateOperation) {
        templateUuid = appliedTemplateUuid;
        templateLoading = false;
      }
    }
  }

  function submit(): void {
    if (
      !editorCurrent ||
      sequenceDraft ||
      iconPicker ||
      (iconTouched && !entryIconSourceCurrent()) ||
      !linkedFieldsValid ||
      websiteConflict ||
      (!multi &&
        (!passwordReady ||
          !totpReady ||
          !protectedFieldsReady ||
          templateLoading ||
          websiteUnavailable))
    )
      return;
    if (multi) {
      const patch: EntryPatch = {};
      if (!untouched.has("title")) patch.title = title.trim();
      if (!untouched.has("username")) patch.username = username.trim();
      if (!untouched.has("password")) patch.password = password;
      if (!untouched.has("url")) patch.url = url.trim();
      if (!untouched.has("notes")) patch.notes = notes;
      if (!untouched.has("totp")) patch.totp = totp.trim() || "";
      if (!untouched.has("expires")) {
        if (expiresLocal) patch.expires = new Date(expiresLocal).toISOString();
        else patch.clearExpires = true;
      }
      if (!untouched.has("icon")) {
        if (customIconSelected && customIconUuid) patch.customIcon = customIconUuid;
        else if (iconIndex !== null) patch.icon = iconIndex;
        else patch.clearIcon = true;
      }
      if (!untouched.has("color")) {
        if (colorHex) patch.color = colorHex;
        else patch.clearColor = true;
      }
      if (!untouched.has("tags")) patch.tags = tags.trim() || "";
      if (Object.keys(patch).length === 0) {
        onclose();
        return;
      }
      void runSave(() => onsaved(null, patch, null));
      return;
    }
    if (!title.trim() && !username.trim() && !password) return;
    // Untouched omits all icon keys. A custom draft may include a template fallback;
    // a built-in draft sends its index and `null` resets to default.
    const customIconValue = iconTouched && customIconSelected ? customIconUuid : null;
    const iconValue: number | null | undefined =
      !iconTouched || customIconValue ? undefined : iconIndex !== null ? iconIndex : null;
    // Expiry: the `datetime-local` input only carries minute precision, so an
    // untouched field must resend the original full-precision value instead
    // of a truncated round-trip (which would shave the seconds on every save).
    const initialExpiresLocal = initialEntry?.expires ? toDateTimeInput(initialEntry.expires) : "";
    const expiresValue = !expiresLocal
      ? undefined
      : initialEntry?.expires && expiresLocal === initialExpiresLocal
        ? initialEntry.expires
        : new Date(expiresLocal).toISOString();
    const autotype: EntryAutoTypeConfig = {
      enabled: autoTypeEnabled,
      defaultSequence: autoTypeDefaultSeq.length ? autoTypeDefaultSeq : undefined,
      associations: autoTypeAssociations
        .map((a) => ({ window: a.window.trim(), sequence: a.sequence }))
        .filter((a) => a.window !== ""),
    };
    void runSave(() =>
      onsaved(
        {
          groupUuid: targetGroupUuid,
          title: title.trim(),
          username: username.trim(),
          password,
          url: url.trim(),
          notes,
          totp: totp.trim() || undefined,
          expires: expiresValue,
          ...(iconValue !== undefined ? { icon: iconValue } : {}),
          ...(customIconValue ? { customIcon: customIconValue } : {}),
          ...(customIconValue && templateIconFallback !== undefined
            ? { customIconFallback: templateIconFallback }
            : {}),
          color: colorHex || undefined,
          tags: tags.trim(),
          customFields: customFields
            .map((f) => ({
              name: f.name.trim(),
              value: currentFieldValue(f),
              protected: f.protected ?? false,
            }))
            .filter((f) => f.name !== ""),
          attachments: attachments.map((a) =>
            a.data ? { name: a.name, data: a.data } : { name: a.name },
          ),
        },
        null,
        autotype,
        { overrideUrl: overrideUrl.trim(), qualityCheck, foregroundColor: foregroundHex },
        websiteDraft.change(),
        linksDraft.change(),
      ),
    );
  }
</script>

<ModalShell
  title={mode === "create"
    ? t(lang, "editor.createTitle")
    : multi
      ? t(lang, "editor.batchEdit", { count: entries.length })
      : t(lang, "editor.editTitle")}
  description={mode === "create"
    ? t(lang, "editor.createHint")
    : multi
      ? t(lang, "editor.batchHint")
      : t(lang, "editor.editHint")}
  ariaLabel={mode === "create" ? t(lang, "editor.createTitle") : t(lang, "editor.editTitle")}
  size="large"
  scrollable
  compactTop
  closeOnEscape={!saving && !sequenceDraft && !iconPicker}
  onclose={() => {
    if (!saving && !sequenceDraft && !iconPicker) onclose();
  }}
>
  {#snippet icon()}
    {#if customIconSelected && customIconUrl}
      <img class="modal-icon-img" src={customIconUrl} alt="" draggable="false" />
    {:else}
      <AppIcon name={headerIconName} size={18} />
    {/if}
  {/snippet}
  {#snippet headerActions()}
    <button
      class="icon-btn primary"
      type="button"
      onclick={submit}
      aria-label={t(lang, "common.save")}
      title={t(lang, "common.save")}
      disabled={!editorCurrent ||
        !!sequenceDraft ||
        !!iconPicker ||
        (iconTouched && !entryIconSourceCurrent()) ||
        !linkedFieldsValid ||
        websiteConflict ||
        websiteUnavailable ||
        saving ||
        templateLoading ||
        (!multi && (!passwordReady || !totpReady || !protectedFieldsReady))}
    >
      <AppIcon name="check" size={15} />
    </button>
    <button
      class="icon-btn"
      type="button"
      onclick={onclose}
      aria-label={t(lang, "common.cancel")}
      title={t(lang, "common.cancel")}
      disabled={saving || !!sequenceDraft || !!iconPicker}
    >
      <AppIcon name="x" size={15} />
    </button>
  {/snippet}
  {#snippet children()}
    <div
      class="editor-tabs"
      role="tablist"
      inert={templateLoading || !!sequenceDraft || !!iconPicker}
      aria-label={t(lang, "editor.tabs")}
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
        onclick={() => activateTab("fields")}
      >
        {t(lang, "detail.tabFields")}
      </button>
      <button
        type="button"
        role="tab"
        class="editor-tab"
        class:active={activeTab === "meta"}
        aria-selected={activeTab === "meta"}
        onclick={() => activateTab("meta")}
      >
        {t(lang, "detail.tabMeta")}
      </button>
      {#if !multi}
        <button
          type="button"
          role="tab"
          class="editor-tab"
          class:active={activeTab === "websites"}
          aria-selected={activeTab === "websites"}
          onclick={() => activateTab("websites")}
        >
          {t(lang, "editor.websiteRules")}
        </button>
        <button
          type="button"
          role="tab"
          class="editor-tab"
          class:active={activeTab === "autotype"}
          aria-selected={activeTab === "autotype"}
          onclick={() => activateTab("autotype")}
        >
          {t(lang, "menu.autotype")}
        </button>
        <button
          type="button"
          role="tab"
          class="editor-tab"
          class:active={activeTab === "keyvault"}
          aria-selected={activeTab === "keyvault"}
          onclick={() => activateTab("keyvault")}
        >
          KeyVault
        </button>
        <button
          type="button"
          role="tab"
          class="editor-tab"
          class:active={activeTab === "custom"}
          aria-selected={activeTab === "custom"}
          onclick={() => activateTab("custom")}
        >
          {#if visibleCustomFields.length}{t(lang, "editor.customFieldsCount", {
              count: visibleCustomFields.length,
            })}{:else}{t(lang, "editor.customFields")}{/if}
        </button>
        <button
          type="button"
          role="tab"
          class="editor-tab"
          class:active={activeTab === "attachments"}
          aria-selected={activeTab === "attachments"}
          onclick={() => activateTab("attachments")}
        >
          {#if attachments.length}{t(lang, "editor.attachmentsCount", {
              count: attachments.length,
            })}{:else}{t(lang, "editor.attachmentsTab")}{/if}
        </button>
      {/if}
    </div>

    {#if !editorCurrent}
      <Feedback inline message={t(lang, "error.websiteRulesStale")} />
    {:else if !multi && activeTab !== "websites" && (websiteUnavailable || websiteConflict)}
      <div class="website-notice">
        <Feedback
          inline
          message={t(
            lang,
            websiteConflict
              ? "editor.websiteOverrideConflict"
              : website.error
                ? "editor.websiteLoadFailed"
                : "editor.websiteLoading",
          )}
        />
        <Button variant="action" onclick={() => activateTab("websites")}
          >{t(lang, "editor.websiteRules")}</Button
        >
      </div>
    {/if}
    {#if !linkedFieldsValid}<Feedback inline message={t(lang, "editor.linkedInvalid")} />{/if}

    {#if !multi && activeTab === "websites"}
      <div role="tabpanel" inert={!!iconPicker}>
        <WebsiteRulesPanel
          state={website}
          {lang}
          disabled={saving || templateLoading || !editorCurrent}
          conflict={websiteConflict}
          onretry={loadWebsiteRules}
          onclear={() => websiteDraft.replace(null)}
          onenable={(enabled) => websiteDraft.enable(enabled, url)}
          onadd={() => websiteDraft.add()}
          onedit={(index, patch) => websiteDraft.edit(index, patch)}
          onremove={(index) => websiteDraft.remove(index)}
        />
      </div>
    {/if}

    {#if activeTab === "fields"}
      <div class="form-grid" role="tabpanel" inert={templateLoading || !!iconPicker}>
        {#if mode === "create" && templates.length > 0}
          <label class="field template-row">
            <span>{t(lang, "editor.template")}</span>
            <Select
              value={templateUuid}
              options={[
                { value: "", label: t(lang, "editor.templateNone") },
                ...templates.map((tpl) => ({
                  value: tpl.uuid,
                  label: tpl.title || tpl.username || tpl.uuid,
                })),
              ]}
              onchange={(uuid) => void applyTemplate(uuid)}
              disabled={templateLoading}
              ariaLabel={t(lang, "editor.template")}
            />
          </label>
          {#if templateError}
            <p class="generator-error" role="alert">{templateError}</p>
          {/if}
        {/if}
        <label class="field">
          <span>{t(lang, "editor.title")}</span>
          <TextField
            bind:value={title}
            placeholder={titleMulti ? t(lang, "editor.multiValue") : t(lang, "editor.titleExample")}
            oninput={() => markTouched("title")}
          />
        </label>

        {#if !multi}
          <label class="field">
            <span>{t(lang, "toolbar.groups")}</span>
            <GroupPicker
              {groups}
              customIcons={sourceCustomIcons}
              value={targetGroupUuid}
              onchange={(uuid) => (targetGroupUuid = uuid)}
            />
          </label>
        {/if}

        <label class="field">
          <span>{t(lang, "tcato.username")}</span>
          <TextField
            bind:value={username}
            autocomplete="off"
            placeholder={usernameMulti ? t(lang, "editor.multiValue") : undefined}
            oninput={() => markTouched("username")}
          />
        </label>

        <label class="field">
          <span class="field-header">
            <span>{t(lang, "tcato.password")}</span>
            <span class="strength-row"
              ><span class="strength-bar"
                ><span
                  class:strong={strength.className === "strong"}
                  class:fair={strength.className === "fair"}
                  class:weak={strength.className === "weak"}
                  style:width={`${Math.min(100, entropy)}%`}
                ></span></span
              >
              <span class="strength-label {strength.className}"
                >{strength.level === "weak"
                  ? t(lang, "password.weak")
                  : strength.level === "fair"
                    ? t(lang, "password.fair")
                    : t(lang, "password.strong")} · {entropy} bits</span
              ></span
            >
          </span>
          <div class="input-row">
            <TextField
              mono
              type={showPassword ? "text" : "password"}
              passwordFont
              bind:value={password}
              autocomplete="new-password"
              disabled={passwordLoading}
              placeholder={multi
                ? t(lang, "editor.multiValue")
                : passwordLoading
                  ? t(lang, "editor.loading")
                  : ""}
              oninput={() => {
                generatorError = "";
                markTouched("password");
              }}
            />
            <button class="icon-btn" onclick={generate} title={t(lang, "editor.generatePassword")}>
              <AppIcon name="refresh" size={14} />
            </button>
            <button
              class="icon-btn"
              onclick={() => (showPassword = !showPassword)}
              title={showPassword ? t(lang, "table.hidePassword") : t(lang, "table.showPassword")}
              aria-label={showPassword
                ? t(lang, "table.hidePassword")
                : t(lang, "table.showPassword")}
            >
              <AppIcon name={showPassword ? "eye-off" : "eye"} size={14} />
            </button>
          </div>
          {#if generatorError}
            <p class="generator-error" role="alert">{generatorError}</p>
          {/if}
        </label>

        <label class="field full">
          <span>{t(lang, "detail.url")}</span>
          <TextField
            type="url"
            bind:value={url}
            placeholder={urlMulti ? t(lang, "editor.multiValue") : "https://"}
            oninput={() => markTouched("url")}
          />
        </label>

        <label class="field full">
          <span>{t(lang, "detail.notes")}</span>
          <TextField
            multiline
            rows={4}
            bind:value={notes}
            placeholder={notesMulti ? t(lang, "editor.multiValue") : undefined}
            oninput={() => markTouched("notes")}
          />
        </label>

        <label class="field full">
          <span>{t(lang, "detail.tags")}</span>
          <TextField
            bind:value={tags}
            placeholder={tagsMulti ? t(lang, "editor.multiValue") : t(lang, "editor.tagsExample")}
            oninput={() => markTouched("tags")}
          />
        </label>
      </div>
    {/if}

    {#if activeTab === "meta"}
      <div class="form-grid" role="tabpanel" inert={templateLoading || !!iconPicker}>
        <label class="field">
          <span>{t(lang, "editor.totpSeed")}</span>
          <div class="totp-input-wrap">
            <TextField
              paddingRightPx={60}
              mono
              bind:value={totp}
              placeholder={multi
                ? t(lang, "editor.multiValue")
                : totpLoading
                  ? t(lang, "editor.loading")
                  : t(lang, "editor.totpExample")}
              disabled={totpLoading}
              oninput={() => markTouched("totp")}
            />
            <span class="totp-input-actions">
              <TotpQrButtons
                onpick={(value) => {
                  totp = value;
                  markTouched("totp");
                }}
              />
            </span>
          </div>
          {#if multi}
            <span class="field-hint">{t(lang, "editor.totpReplaceHint")}</span>
          {/if}
        </label>

        <label class="field">
          <span>{t(lang, "detail.expires")}</span>
          <TextField
            type="datetime-local"
            bind:value={expiresLocal}
            placeholder={expiresMulti ? t(lang, "editor.multiValue") : undefined}
            oninput={() => markTouched("expires")}
          />
          {#if multi}
            <span class="field-hint">{t(lang, "editor.expiresClearHint")}</span>
          {/if}
        </label>

        <section class="field full">
          <span class="section-title">{t(lang, "editor.iconSection")}</span>
          <div class="icon-grid">
            {#if !multi && initialCustomIconUrl}
              <button
                type="button"
                class="icon-option"
                class:selected={customIconSelected && customIconUuid === initialEntry?.customIcon}
                onclick={pickCustomIcon}
                title={t(lang, "editor.customIcon")}
                aria-pressed={customIconSelected && customIconUuid === initialEntry?.customIcon}
              >
                <img class="icon-option-img" src={initialCustomIconUrl} alt="" draggable="false" />
              </button>
            {/if}
            {#each KEEPASS_ICON_CHOICES as index}
              <button
                type="button"
                class="icon-option"
                class:selected={(!multi || iconTouched) &&
                  !customIconSelected &&
                  iconIndex === index}
                onclick={() => pickIcon(index)}
                title={multi && iconMulti
                  ? t(lang, "editor.multiIconTarget", { index })
                  : t(lang, "editor.builtinIcon", { index })}
                aria-pressed={!customIconSelected && iconIndex === index}
              >
                <AppIcon name={keepassIconName(index)} size={16} />
              </button>
            {/each}
            <div
              class="icon-library-slot"
              class:icon-library-slot--compact={iconLibrarySpan === 2}
              style={`--icon-library-span: ${iconLibrarySpan}`}
            >
              <Button
                variant="action"
                disabled={!!iconPicker || !entryIconSourceCurrent()}
                onclick={openEntryIconPicker}
              >
                {t(lang, "editor.chooseDatabaseIcon")}
              </Button>
            </div>
          </div>
          {#if multi}
            <span class="field-hint">{t(lang, "editor.iconApplyHint")}</span>
          {/if}
        </section>

        <section class="field full">
          <span class="section-title">{t(lang, "editor.colorSection")}</span>
          <div class="color-row">
            {#each KEEPASS_COLORS as color (color)}
              <button
                type="button"
                class="color-option"
                class:selected={!multi && colorHex.toUpperCase() === color}
                style:background={color}
                onclick={() => pickColor(color)}
                title={color}
                aria-label={t(lang, "editor.colorValue", { color })}
              ></button>
            {/each}
            <input
              class="color-input"
              type="color"
              value={colorHex || "#000000"}
              oninput={(e) => {
                markTouched("color");
                colorHex = e.currentTarget.value.toUpperCase();
              }}
              title={t(lang, "editor.customColor")}
            />
            {#if colorHex}
              <button
                type="button"
                class="icon-btn"
                onclick={clearColor}
                title={t(lang, "editor.clearColor")}
              >
                <AppIcon name="x" size={13} />
              </button>
            {/if}
          </div>
          {#if multi}
            <span class="field-hint">{t(lang, "editor.colorApplyHint")}</span>
          {/if}
        </section>

        {#if !multi}
          <label class="field">
            <span>
              {t(lang, "editor.overrideUrl")}
              <span class="field-help" title={t(lang, "editor.overrideUrlHint")}>
                <AppIcon name="info" size={12} />
              </span>
            </span>
            <TextField
              mono
              bind:value={overrideUrl}
              placeholder="https://real.example"
              oninput={() => markTouched("overrideUrl")}
            />
          </label>

          <div class="autotype-row">
            <span class="autotype-label"
              >{t(lang, "editor.qualityCheck")}
              <span class="field-help" title={t(lang, "editor.qualityCheckHint")}
                ><AppIcon name="info" size={12} /></span
              ></span
            >
            <Toggle bind:checked={qualityCheck} ariaLabel={t(lang, "editor.qualityCheck")} />
          </div>

          <section class="field full">
            <span class="section-title">{t(lang, "editor.foregroundSection")}</span>
            <div class="color-row">
              {#each KEEPASS_COLORS as color (color)}
                <button
                  type="button"
                  class="color-option"
                  class:selected={foregroundHex.toUpperCase() === color}
                  style:background={color}
                  onclick={() =>
                    (foregroundHex = foregroundHex.toUpperCase() === color ? "" : color)}
                  title={color}
                  aria-label={t(lang, "editor.foregroundValue", { color })}
                ></button>
              {/each}
              <input
                class="color-input"
                type="color"
                value={foregroundHex || "#000000"}
                oninput={(e) => (foregroundHex = e.currentTarget.value.toUpperCase())}
                title={t(lang, "editor.customForeground")}
              />
              {#if foregroundHex}
                <button
                  type="button"
                  class="icon-btn"
                  onclick={() => (foregroundHex = "")}
                  title={t(lang, "editor.clearForeground")}
                >
                  <AppIcon name="x" size={13} />
                </button>
              {/if}
            </div>
          </section>
        {/if}
      </div>
    {/if}

    {#if !multi && activeTab === "autotype"}
      <div
        class="autotype-section"
        role="tabpanel"
        inert={templateLoading || !!sequenceDraft || !!iconPicker}
      >
        <div class="autotype-row">
          <span class="autotype-label">{t(lang, "editor.autotypeEnabled")}</span>
          <Toggle bind:checked={autoTypeEnabled} ariaLabel={t(lang, "editor.autotypeEnabled")} />
        </div>
        <label class="field">
          <span>{t(lang, "editor.defaultSequence")}</span>
          <TextField
            mono
            bind:value={autoTypeDefaultSeq}
            placeholder={"{USERNAME}{TAB}{PASSWORD}{ENTER}"}
          />
          <span class="field-hint">{t(lang, "editor.autotypeConversionHint")}</span>
        </label>
        <div class="sequence-editor-actions">
          <Button
            variant="action"
            disabled={saving || templateLoading || !editorCurrent || !!sequenceDraft}
            onclick={() => openEntrySequenceEditor()}
          >
            <AppIcon name="edit" size={14} />{t(lang, "sequenceEditor.title")}
          </Button>
        </div>
        <span class="autotype-label">{t(lang, "editor.windowAssoc")}</span>
        {#each autoTypeAssociations as association, index (index)}
          <div class="association-row">
            <div class="association-window">
              <TextField
                bind:value={association.window}
                placeholder={t(lang, "editor.assocWindowPh")}
              />
            </div>
            <div class="association-sequence">
              <TextField
                mono
                bind:value={association.sequence}
                placeholder={t(lang, "editor.assocSequencePh")}
              />
            </div>
            <Button
              variant="action"
              disabled={saving || templateLoading || !editorCurrent || !!sequenceDraft}
              ariaLabel={t(lang, "sequenceEditor.title")}
              title={t(lang, "sequenceEditor.title")}
              onclick={() => openEntrySequenceEditor(association)}
            >
              <AppIcon name="edit" size={14} />
            </Button>
            <button
              class="association-remove"
              type="button"
              title={t(lang, "editor.deleteAssoc")}
              onclick={() => autoTypeAssociations.splice(index, 1)}
            >
              <AppIcon name="x" size={12} />
            </button>
          </div>
        {/each}
        <button
          class="add-row-btn"
          type="button"
          onclick={() =>
            (autoTypeAssociations = [...autoTypeAssociations, { window: "", sequence: "" }])}
        >
          <AppIcon name="plus" size={12} />{t(lang, "editor.addAssoc")}
        </button>
      </div>
    {/if}

    {#if !multi && activeTab === "keyvault"}
      <div class="form-grid" role="tabpanel" inert={templateLoading || !!iconPicker}>
        {#if kprpcProtected}
          <section class="field full">
            <p class="section-empty">
              {t(lang, "editor.kprpcLocked")}
            </p>
          </section>
        {:else}
          <section class="field full">
            <span class="section-title">{t(lang, "editor.matchPrecision")}</span>
            <div class="kv-accuracy-row">
              <button
                type="button"
                class="kv-accuracy-option"
                class:active={kvAccuracy === "Domain"}
                onclick={() => setKeyVaultAccuracy("Domain")}
                title={t(lang, "editor.accuracyDomainTitle")}
              >
                {t(lang, "editor.accuracyDomain")}
              </button>
              <button
                type="button"
                class="kv-accuracy-option"
                class:active={kvAccuracy === "Hostname"}
                onclick={() => setKeyVaultAccuracy("Hostname")}
                title={t(lang, "editor.accuracyHostTitle")}
              >
                {t(lang, "editor.accuracyHost")}
              </button>
              <button
                type="button"
                class="kv-accuracy-option"
                class:active={kvAccuracy === "Exact"}
                onclick={() => setKeyVaultAccuracy("Exact")}
                title={t(lang, "editor.accuracyExactTitle")}
              >
                {t(lang, "editor.accuracyExact")}
              </button>
            </div>
            <span class="field-hint">{t(lang, "editor.precisionHint")}</span>
          </section>

          <section class="field full">
            <span class="section-title">{t(lang, "editor.matchRules")}</span>
            {#if kvRules.length === 0}
              <p class="section-empty">{t(lang, "editor.noRules")}</p>
            {/if}
            {#each kvRules as rule, i (i)}
              <div class="kv-rule-row">
                <div class="kv-rule-value">
                  <TextField
                    mono
                    placeholder={t(lang, "editor.ruleUrlPh")}
                    value={rule.value}
                    oninput={(e) => updateKeyVaultRule(i, { value: e.currentTarget.value })}
                  />
                </div>
                <button
                  type="button"
                  class="kv-tag"
                  class:active={rule.regex}
                  onclick={() => updateKeyVaultRule(i, { regex: !rule.regex })}
                  title={t(lang, "editor.regex")}
                >
                  .*
                </button>
                <button
                  type="button"
                  class="kv-tag"
                  class:active={!rule.block}
                  class:block={rule.block}
                  onclick={() => updateKeyVaultRule(i, { block: !rule.block })}
                  title={rule.block ? t(lang, "editor.blockUrl") : t(lang, "editor.matchUrl")}
                >
                  {rule.block ? t(lang, "editor.block") : t(lang, "editor.match")}
                </button>
                <button
                  type="button"
                  class="icon-btn"
                  onclick={() => removeKeyVaultRule(i)}
                  aria-label={t(lang, "editor.deleteRule")}
                  title={t(lang, "editor.deleteRule")}
                >
                  <AppIcon name="x" size={13} />
                </button>
              </div>
            {/each}
            <button class="add-row-btn" onclick={addKeyVaultRule}>
              <AppIcon name="plus" size={12} />{t(lang, "editor.addRule")}
            </button>
            <span class="field-hint">{t(lang, "editor.kprpcHint")}</span>
          </section>

          <section class="field full">
            <span class="section-title">{t(lang, "editor.identifySection")}</span>
            <div class="kv-identify-row">
              <div class="kv-identify-input">
                <TextField
                  placeholder={t(lang, "editor.identifyPh")}
                  value={kvIdentifyInput}
                  oninput={(e) => (kvIdentifyInput = e.currentTarget.value)}
                />
              </div>
              <button
                type="button"
                class="kv-identify-btn"
                onclick={identifyMatchable}
                title={t(lang, "editor.identifyTitle")}
              >
                <AppIcon name="search" size={13} />{t(lang, "editor.identify")}
              </button>
            </div>
            {#if kvIdentifyMessage}
              <div class="kv-identify-result">
                <p class="field-hint kv-identify-msg">
                  {kvIdentifyMessage}
                  {#if kvIdentifySuggestion}
                    <code class="kv-identify-code">{kvIdentifySuggestion}</code>
                  {/if}
                </p>
                {#if kvIdentifySuggestion}
                  <button
                    type="button"
                    class="kv-identify-btn"
                    onclick={applyIdentifySuggestion}
                    title={t(lang, "editor.applySuggestion")}
                  >
                    <AppIcon name="check" size={12} />{t(lang, "common.apply")}
                  </button>
                {/if}
              </div>
            {/if}
          </section>
        {/if}
      </div>
    {/if}

    {#if !multi && activeTab === "custom"}
      <div class="form-grid" role="tabpanel" inert={templateLoading || !!iconPicker}>
        <section class="field full">
          {#if visibleCustomFields.length === 0}
            <p class="section-empty">{t(lang, "editor.noCustomFields")}</p>
          {/if}
          {#each customFields as field, i (i)}
            {#if field.name !== KPRPC_FIELD}
              <div class="custom-field-row">
                <div class="cf-name">
                  <TextField
                    placeholder={t(lang, "editor.fieldName")}
                    value={field.name}
                    disabled={!protectedFieldsReady || !passwordReady || templateLoading}
                    oninput={(e) => updateCustomField(i, { name: e.currentTarget.value })}
                  />
                </div>
                <div class="cf-value">
                  <TextField
                    mono
                    type={field.protected && !revealedCustomFields.has(i) ? "password" : "text"}
                    passwordFont={field.protected}
                    placeholder={t(lang, "editor.fieldValue")}
                    value={currentFieldValue(field)}
                    disabled={!!linkedTarget(field.name) ||
                      !protectedFieldsReady ||
                      !passwordReady ||
                      templateLoading}
                    oninput={(e) => updateCustomField(i, { value: e.currentTarget.value })}
                  />
                </div>
                {#if field.protected}
                  <button
                    class="icon-btn"
                    onclick={() => toggleCustomFieldReveal(i)}
                    aria-label={revealedCustomFields.has(i)
                      ? t(lang, "detail.hideField")
                      : t(lang, "detail.showField")}
                    title={revealedCustomFields.has(i)
                      ? t(lang, "detail.hideField")
                      : t(lang, "detail.showField")}
                  >
                    <AppIcon name={revealedCustomFields.has(i) ? "eye-off" : "eye"} size={13} />
                  </button>
                {/if}
                <button
                  class="icon-btn"
                  class:active={field.protected}
                  disabled={!protectedFieldsReady || !passwordReady || templateLoading}
                  onclick={() => toggleCustomFieldProtected(i)}
                  aria-label={field.protected
                    ? t(lang, "editor.unprotectField")
                    : t(lang, "editor.protectField")}
                  title={field.protected
                    ? t(lang, "editor.protectedHint")
                    : t(lang, "editor.protectHint")}
                >
                  <AppIcon name={field.protected ? "lock" : "unlock"} size={13} />
                </button>
                <button
                  class="icon-btn"
                  onclick={() => removeCustomField(i)}
                  aria-label={t(lang, "editor.deleteField")}
                  title={t(lang, "editor.deleteField")}
                >
                  <AppIcon name="x" size={13} />
                </button>
              </div>
              {#if linkedTarget(field.name)}
                <div class="linked-field-hint">
                  <span class="field-hint"
                    ><AppIcon name="link" size={12} />
                    {t(lang, "editor.linkedHint", { target: linkedTargetLabel(field.name) })}</span
                  >
                  <Button
                    variant="field"
                    disabled={!protectedFieldsReady || !passwordReady || templateLoading}
                    onclick={() => unlinkCustomField(i)}>{t(lang, "editor.unlinkField")}</Button
                  >
                </div>
              {/if}
            {/if}
          {/each}
          <button class="add-row-btn" onclick={addCustomField}>
            <AppIcon name="plus" size={12} />{t(lang, "editor.addField")}
          </button>
        </section>
      </div>
    {/if}

    {#if !multi && activeTab === "attachments"}
      <div class="form-grid" role="tabpanel" inert={templateLoading || !!iconPicker}>
        <section class="field full">
          {#if attachments.length === 0}
            <p class="section-empty">{t(lang, "editor.noAttachments")}</p>
          {/if}
          {#each attachments as attachment, i (attachment.name + i)}
            <div class="attachment-row">
              <AppIcon name="file" size={14} />
              <span class="attachment-name" title={attachment.name}>{attachment.name}</span>
              <span class="attachment-size">{formatBytes(attachment.size)}</span>
              <button
                class="icon-btn"
                onclick={() => removeAttachment(i)}
                aria-label={t(lang, "editor.removeAttachment")}
                title={t(lang, "editor.removeAttachment")}
              >
                <AppIcon name="x" size={13} />
              </button>
            </div>
          {/each}
          <button class="add-row-btn" onclick={pickFiles}>
            <AppIcon name="upload" size={12} />{t(lang, "editor.addAttachment")}
          </button>
          <input
            class="file-input"
            type="file"
            multiple
            bind:this={fileInputEl}
            onchange={handleFiles}
            tabindex="-1"
            aria-hidden="true"
          />
        </section>
      </div>
    {/if}
  {/snippet}
</ModalShell>

{#if iconPicker}
  {@const picker = iconPicker}
  {#key picker}
    <EntryIconDialog
      count={multi ? sourceBatchEntryUuids.length : 1}
      initialSelection={picker.selection}
      initialDefault={picker.useDefault}
      customIcons={sourceCustomIcons}
      busy={!entryIconPickerCurrent(picker)}
      title={t(lang, "editor.chooseDatabaseIcon")}
      description={t(lang, "editor.databaseIconHint")}
      onclose={() => closeEntryIconPicker(picker)}
      onreset={() => applyEntryIconPicker(picker, null)}
      onconfirm={(selection) => applyEntryIconPicker(picker, selection)}
    />
  {/key}
{/if}

{#if sequenceDraft}
  {@const draft = sequenceDraft}
  {#key draft}
    <AutoTypeSequenceDialog
      initialMode={draft.edit.mode}
      initialSequence={draft.edit.sequence}
      inheritedSequence={draft.inheritedSequence}
      suggestions={draft.suggestions}
      customFieldNames={draft.customFieldNames}
      loading={draft.loading}
      error={draft.error}
      busy={saving || templateLoading || !editorCurrent}
      onclose={() => closeEntrySequenceEditor(draft)}
      onapply={(edited) => applyEntrySequenceEditor(draft, edited)}
    />
  {/key}
{/if}

<style>
  .sequence-editor-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .linked-field-hint {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-bottom: 8px;
    overflow-wrap: anywhere;
  }
  .modal-icon-img {
    width: 16px;
    height: 16px;
    object-fit: contain;
  }

  .form-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .template-row {
    grid-column: 1 / -1;
  }

  .website-notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
  }

  .editor-tabs {
    display: flex;
    overflow-x: auto;
    gap: 2px;
    margin: -4px 0 12px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-subtle);
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .editor-tab {
    flex: 0 0 auto;
    white-space: nowrap;
    /* Normal line height leaves descender space below the glyphs and the 2px
       underline adds to the bottom gap, so compact labels sit visually high.
       One pixel more top padding than bottom optically centers the ink
       without changing the tab height. */
    padding: 6px 12px 4px;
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

  .editor-tab:focus-visible {
    outline-offset: -2px;
  }

  .editor-tab.active {
    color: var(--text-primary);
    border-bottom-color: var(--selection-color);
  }

  .field {
    display: block;
    min-width: 0;
  }

  .field.full {
    grid-column: 1 / -1;
  }

  .field-hint {
    display: block;
    margin-top: 4px;
    color: var(--text-faint);
    font-size: 10px;
  }

  .totp-input-wrap {
    position: relative;
  }

  /* Center the 24px buttons geometrically, not via transform: a transformed
     ancestor becomes the containing block for position:fixed descendants,
     which traps TotpQrButtons' fullscreen capture overlay and picker modal
     inside this ~50px wrapper (they must cover the whole window). */
  .totp-input-actions {
    position: absolute;
    top: calc(50% - 12px);
    right: 3px;
    display: inline-flex;
  }

  .field-help {
    display: inline-flex;
    align-items: center;
    vertical-align: middle;
    margin-left: 4px;
    color: var(--text-faint);
    cursor: help;
  }

  .field > span {
    display: block;
    margin-bottom: 5px;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
  }

  .input-row {
    display: flex;
    gap: 6px;
  }

  .icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    flex: 0 0 auto;
    padding: 0;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    cursor: pointer;
  }

  .icon-btn:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .icon-btn.active {
    color: var(--selection-color);
    border-color: var(--selection-color);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .field > span.field-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-width: 0;
  }

  .strength-row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .strength-bar {
    width: 56px;
    height: 4px;
    border-radius: 2px;
    background: var(--hover-bg);
    overflow: hidden;
  }

  .strength-bar span {
    display: block;
    height: 100%;
    border-radius: 2px;
    transition: width 120ms ease;
  }

  .strength-bar span.weak {
    background: var(--danger-color);
  }

  .strength-bar span.fair {
    background: var(--warning-color);
  }

  .strength-bar span.strong {
    background: var(--success-color);
  }

  .strength-label {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
  }

  .strength-label.weak {
    color: var(--danger-color);
  }

  .strength-label.fair {
    color: var(--warning-color);
  }

  .strength-label.strong {
    color: var(--success-color);
  }

  .generator-error {
    margin: 4px 0 0;
    color: var(--danger-color);
    font-size: var(--font-size-secondary, 11px);
  }

  .section-title {
    display: block;
    margin-bottom: 5px;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
    font-weight: 560;
  }

  .section-empty {
    margin: 0 0 8px;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
  }

  .custom-field-row {
    display: flex;
    gap: 6px;
    margin-bottom: 6px;
  }

  .custom-field-row .cf-name {
    flex: 0 0 42%;
    min-width: 0;
  }

  .custom-field-row .cf-value {
    flex: 1;
    min-width: 0;
  }

  .attachment-row {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 8px;
    margin-bottom: 6px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--input-bg);
  }

  .kv-accuracy-row {
    display: flex;
    gap: 6px;
  }

  .kv-accuracy-option {
    flex: 1;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .kv-accuracy-option:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .kv-accuracy-option.active {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .kv-rule-row {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 6px;
  }

  .kv-rule-value {
    flex: 1;
    min-width: 0;
  }

  .kv-tag {
    height: 30px;
    padding: 0 10px;
    flex: 0 0 auto;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    font-size: var(--font-size-secondary, 11px);
    font-family: var(--font-mono);
    cursor: pointer;
  }

  .kv-tag:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .kv-tag.active {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .kv-tag.block {
    color: var(--danger-color);
    border-color: color-mix(in srgb, var(--danger-color) 55%, transparent);
    background: color-mix(in srgb, var(--danger-color) 12%, transparent);
  }

  .attachment-name {
    flex: 1;
    min-width: 0;
    color: var(--text-primary);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .attachment-size {
    flex: 0 0 auto;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
  }

  .add-row-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 10px;
    border: 1px dashed var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: transparent;
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .add-row-btn:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .autotype-section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .autotype-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .autotype-label {
    display: block;
    color: var(--text-muted);
    font-size: var(--font-size-secondary, 11px);
  }

  .association-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .association-window {
    flex: 1;
    min-width: 0;
  }

  .association-sequence {
    flex: 1;
    min-width: 0;
  }

  .association-remove {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    flex: 0 0 auto;
    padding: 0;
    border: 0;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-faint);
    background: transparent;
    cursor: pointer;
  }

  .association-remove:hover {
    color: var(--danger-color);
    background: color-mix(in srgb, var(--danger-color) 10%, transparent);
  }

  .file-input {
    display: none;
  }

  .kv-identify-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .kv-identify-input {
    flex: 1;
    min-width: 0;
  }

  .kv-identify-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-primary);
    background: var(--card-bg);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .kv-identify-btn:hover {
    background: var(--hover-bg);
  }

  .kv-identify-code {
    color: var(--text-primary);
    font-family: var(--font-mono, monospace);
  }

  .kv-identify-result {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 6px;
  }

  .kv-identify-msg {
    margin: 0;
  }

  .icon-grid {
    display: grid;
    grid-template-columns: repeat(9, 1fr);
    gap: 4px;
  }

  .icon-library-slot {
    display: flex;
    grid-column: span var(--icon-library-span, 3);
    align-items: center;
    justify-content: flex-end;
    min-width: 0;
  }

  .icon-library-slot :global(.btn) {
    max-width: 100%;
    height: 30px;
    padding-inline: 6px;
    line-height: 1.15;
    white-space: normal;
  }

  .icon-library-slot--compact :global(.btn) {
    padding-inline: 4px;
  }

  @media (max-width: 520px) {
    .icon-grid {
      grid-template-columns: repeat(9, minmax(0, 1fr));
    }

    .icon-option {
      min-width: 0;
    }

    .icon-library-slot {
      grid-column: 1 / -1;
    }
  }

  .icon-option {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 30px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    cursor: pointer;
  }

  .icon-option-img {
    width: 16px;
    height: 16px;
    object-fit: contain;
  }

  .icon-option:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .icon-option.selected {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  .color-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .color-option {
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    cursor: pointer;
  }

  .color-option.selected {
    border-color: var(--text-primary);
    box-shadow: 0 0 0 2px var(--hover-bg) inset;
  }

  .color-input {
    width: 32px;
    height: 24px;
    padding: 1px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--input-bg);
    cursor: pointer;
  }
</style>
