//! Vault import/export orchestration shared by the main window: file picking,
//! format conversion, browser-fallback downloads, and the bulk group-resolving
//! import pipeline. Session staleness guards stay with the caller (the page
//! owns the `SessionViewGuard`); this module receives an `IoHost` so every
//! stale-view branch behaves exactly as before while keeping no component
//! state here.

import { invoke } from "@tauri-apps/api/core";
import { open, save, type SaveDialogOptions } from "@tauri-apps/plugin-dialog";
import {
  buildCsv,
  parseCsv,
  parseCsvRows,
  lastPassCsvHasXmlEntities,
  type CsvImportOptions,
  CsvParseError,
  CsvFavoriteError,
  type CsvRow,
} from "$lib/utils/csv";
import { buildKeePassXml, parseKdbxXml, type XmlExportRow } from "$lib/utils/kdbx-xml";
import { resolveImportGroupPath, type ImportGroupResolver } from "$lib/utils/import-groups";
import {
  LatestOperationGuard,
  SessionViewGuard,
  awaitCurrentView,
  type SessionViewToken,
} from "$lib/utils/session-state";
import { buildGroupPathIndex, findGroupIn } from "$lib/utils/tree";
import type {
  BitwardenUriSettings,
  CustomField,
  ImportEntryInput,
  GroupPathImportInput,
  ImportRow,
  VaultState,
  CustomIconFile,
  CustomIconExportDestination,
} from "$lib/types/vault";
import { customIconFileStem } from "$lib/utils/custom-icon-filenames";
import { copyBitwardenUriSettings } from "$lib/utils/bitwarden-uri-settings";
import type { Language } from "$lib/types/settings";
import { get } from "svelte/store";
import { isAndroid, isMobile, isTauriRuntime, appSettings } from "$lib/services/settings";
import { createDocument, openDocument } from "$lib/services/saf";
import { t } from "$lib/i18n";
import type { TipKind } from "$lib/services/tips";
import { vault } from "$lib/services/vault";
import { tick } from "svelte";
import type { NativeImportStatusPhase } from "$lib/utils/native-import-progress";

/** Current UI locale for toasts (read lazily: the language can change at
 *  runtime via settings). */
function lang() {
  return get(appSettings).general.language;
}

/** Component hooks the IO flows need; see `IoHost` docs per method. */
export type IoHost = {
  /** Shared session-staleness guard owned by the page. */
  sessionView: SessionViewGuard;
  /** Busy-token guard invalidated on tab switches. */
  operations: LatestOperationGuard;
  /** Toolbar busy flag (reset by the page when the tab changes). */
  setBusy: (busy: boolean) => void;
  /** Toast feedback. */
  notify: (message: string, kind?: TipKind) => void;
  /** Current vault snapshot (or `null` when closed). */
  currentState: () => VaultState | null;
  /** Native caller may publish the complete group/entry candidate once. */
  importGroupPaths?: (
    sessionId: string,
    inputs: GroupPathImportInput[],
    revision: number,
    whenCurrent: () => boolean,
  ) => Promise<VaultState>;
  requestBitwardenSettings?: (view: SessionViewToken) => Promise<BitwardenUriSettings | null>;
  /** Source-format choice only; no imported values enter the dialog. */
  requestLastPassCsvSettings?: (
    view: SessionViewToken,
    whenCurrent: () => boolean,
  ) => Promise<boolean | null>;
  /** Generic status only. The page admits/clears it by the opaque owner's identity. */
  setImportStatus?: (owner: ImportStatusOwner, phase: ImportStatusPhase | null) => void;
};

export type ImportStatusPhase = "reading" | "parsing" | "groups" | "applying" | "processing";
export type ImportStatusOwner = {
  id: symbol;
  view: SessionViewToken;
  operation: number;
  epoch: unknown;
};

type ImportActivity = {
  current: () => boolean;
  nativeProgress?: (phase: NativeImportStatusPhase) => void;
  show: (phase: ImportStatusPhase) => Promise<boolean>;
  hide: () => void;
  finish: () => void;
};

function beginImport(host: IoHost, view: SessionViewToken): ImportActivity {
  const owner: ImportStatusOwner = {
    id: Symbol("import"),
    view,
    operation: host.operations.begin(),
    epoch: vault.getSessionEpoch(view.sessionId),
  };
  const enabled = get(appSettings).general.showImportStatusDialog;
  let finished = false;
  const current = () =>
    !finished &&
    host.sessionView.isCurrent(view) &&
    host.operations.isCurrent(owner.operation) &&
    vault.getSessionEpoch(view.sessionId) === owner.epoch;
  host.setBusy(true);
  return {
    current,
    nativeProgress:
      enabled && host.setImportStatus
        ? (phase) => {
            if (current()) host.setImportStatus?.(owner, phase);
          }
        : undefined,
    show: async (phase) => {
      if (!current()) return false;
      if (enabled && host.setImportStatus) {
        host.setImportStatus(owner, phase);
        await tick();
        // Yield before synchronous browser parsing and initial native feedback.
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
      }
      return current();
    },
    hide: () => {
      host.setImportStatus?.(owner, null);
    },
    finish: () => {
      finished = true;
      host.setImportStatus?.(owner, null);
      if (host.sessionView.isCurrent(view) && host.operations.isCurrent(owner.operation))
        host.setBusy(false);
    },
  };
}

/** Normalized import row shared by the CSV, KeePass-XML, Bitwarden and
 *  1Password importers. */
export type ImportEntry = {
  qualityCheck?: boolean;
  favorite?: boolean;
  group: string;
  /** Source-specific segments override the legacy slash-delimited path. */
  groupParts?: string[];
  title: string;
  username: string;
  password: string;
  url: string;
  notes: string;
  totp?: string;
  /** ISO-8601 expiry; empty/absent disables expiry (only KeePass XML supplies it). */
  expires?: string;
  customFields: CustomField[];
};

/** One flattened export row: entry fields plus its resolved group path. All
 *  entry properties are optional so a full `VaultEntry` is assignable. */
export type ExportSourceRow = {
  entry: {
    title?: string;
    username?: string;
    password?: string | null;
    url?: string;
    notes?: string;
    totp?: string;
    expires?: string;
    customFields?: CustomField[];
    favorite?: boolean | null;
  };
  path: string;
};

/** Map flattened report rows to the CSV exporter input (with the Favorite
 *  column; KeePass XML has no such concept). */
export function toCsvExportRows(source: ExportSourceRow[]): CsvRow[] {
  return source.map(({ entry, path }) => ({
    group: path,
    title: entry.title ?? "",
    username: entry.username ?? "",
    password: entry.password ?? "",
    url: entry.url ?? "",
    notes: entry.notes ?? "",
    totp: entry.totp ?? "",
    favorite: entry.favorite === true,
  }));
}

/** Map flattened report rows to the KeePass XML exporter input. */
export function toXmlExportRows(source: ExportSourceRow[]): XmlExportRow[] {
  return source.map(({ entry, path }) => ({
    group: path,
    title: entry.title ?? "",
    username: entry.username ?? "",
    password: entry.password ?? "",
    url: entry.url ?? "",
    notes: entry.notes ?? "",
    totp: entry.totp ?? "",
    expires: entry.expires,
    customFields: entry.customFields?.map((field) => ({ ...field })),
  }));
}

/** Browser-fallback download used by the demo-mode exporters. */
export function downloadTextFile(content: string, fileName: string, mime: string): void {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  anchor.click();
  // Revoking synchronously aborts the download in Firefox/Safari; Chromium
  // tolerates it, which is why the empty-file failure stayed hidden.
  window.setTimeout(() => URL.revokeObjectURL(url), 4000);
}

export function csvToImportEntries(
  text: string,
  language: Language = lang(),
  options: CsvImportOptions = {},
): ImportEntry[] {
  try {
    return parseCsvRows(parseCsv(text), options).map((row) => ({
      ...row,
      customFields: row.customFields ?? [],
    }));
  } catch (error) {
    if (error instanceof CsvParseError) throw new Error(t(language, "error.invalidCsv"));
    if (error instanceof CsvFavoriteError) throw new Error(t(language, "error.invalidCsvFavorite"));
    throw error;
  }
}

/** Choose legacy spelling conversion without exposing source text to UI. */
export async function chooseLastPassCsvDecoding(
  host: IoHost,
  view: SessionViewToken,
  text: string,
  whenCurrent: () => boolean,
): Promise<boolean | null> {
  const epoch = vault.getSessionEpoch(view.sessionId);
  const current = () =>
    host.sessionView.isCurrent(view) &&
    whenCurrent() &&
    vault.getSessionEpoch(view.sessionId) === epoch;
  if (!current()) return null;
  if (!lastPassCsvHasXmlEntities(text) || !host.requestLastPassCsvSettings) return false;
  const chosen = await host.requestLastPassCsvSettings(view, current);
  return current() && typeof chosen === "boolean" ? chosen : null;
}

export function xmlToImportEntries(text: string, lang: Language): ImportEntry[] {
  return parseKdbxXml(text, lang).map((row) => ({
    ...row,
    totp: row.totp || undefined,
    expires: row.expires || undefined,
  }));
}

/** Shared row mapping for the JSON-based importers (Bitwarden, 1Password). */
export function importRowsToEntries(rows: ImportRow[]): ImportEntry[] {
  return rows.map((row) => ({
    qualityCheck: row.qualityCheck,
    favorite: row.favorite,
    group: row.group,
    title: row.title,
    username: row.username,
    password: row.password,
    url: row.url,
    notes: row.notes,
    totp: row.totp || undefined,
    customFields: row.customFields,
  }));
}

/** Native destination picker shared by plaintext exports and attachment saves.
 *  Callers keep their captured view guard around this promise before reading
 *  secrets or starting backend writes. This never remembers an export as a vault. */
export async function pickSaveFile(
  options: Pick<SaveDialogOptions, "filters"> & { defaultPath: string },
): Promise<string | null> {
  if (isAndroid()) {
    const types: Record<string, string> = {
      csv: "text/csv",
      xml: "application/xml",
      html: "text/html",
      png: "image/png",
      zip: "application/zip",
    };
    const mimeTypes = [
      ...new Set(
        (options.filters ?? [])
          .flatMap((filter) => filter.extensions)
          .map((ext) => types[ext.replace(/^\./, "").toLowerCase()])
          .filter(Boolean),
      ),
    ];
    const document = await createDocument(
      options.defaultPath,
      mimeTypes.length ? mimeTypes : ["application/octet-stream"],
    );
    return document?.uri || null;
  }
  return await save(options);
}

/** Native icon selection only: no FileReader, image bytes or preference changes. */
export async function pickCustomIconFiles(): Promise<CustomIconFile[] | null> {
  if (!isTauriRuntime()) return null;
  if (isAndroid()) {
    const picked = await openDocument(["image/*", "application/octet-stream"]);
    return picked?.uri ? [{ path: picked.uri, name: picked.name ?? null }] : null;
  }
  let metafiles = false;
  try {
    metafiles = (await invoke<unknown>("custom_icon_metafile_supported")) === true;
  } catch {
    // An unavailable native capability keeps the existing raster picker usable.
  }
  const picked = await open({
    multiple: true,
    filters: [
      {
        name: t(lang(), "customIcons.imageFiles"),
        extensions: [
          "png",
          "jpg",
          "jpeg",
          "gif",
          "bmp",
          "ico",
          "tif",
          "tiff",
          "webp",
          ...(metafiles ? ["emf", "wmf"] : []),
        ],
      },
      { name: t(lang(), "customIcons.allFiles"), extensions: ["*"] },
    ],
  });
  if (!picked) return null;
  const paths = Array.isArray(picked) ? [...picked] : [picked];
  return paths.map((path) => ({ path, name: null }));
}

export async function pickCustomIconExportDestination(
  names: readonly (string | null)[],
  fallbackName: string,
): Promise<CustomIconExportDestination | null> {
  if (!isTauriRuntime() || !names.length) return null;
  if (names.length === 1) {
    const path = await pickSaveFile({
      defaultPath: `${customIconFileStem(names[0] ?? "", fallbackName)}.png`,
      filters: [{ name: "PNG", extensions: ["png"] }],
    });
    return path ? { kind: "file", path } : null;
  }
  if (isMobile()) {
    const path = await pickSaveFile({
      defaultPath: `${customIconFileStem("", fallbackName)}.zip`,
      filters: [{ name: "ZIP", extensions: ["zip"] }],
    });
    return path ? { kind: "archive", path, fallbackName } : null;
  }
  const path = await open({
    directory: true,
    multiple: false,
    title: t(lang(), "customIcons.exportFolder"),
  });
  return typeof path === "string" ? { kind: "folder", path, fallbackName } : null;
}

function readPickedFile(
  accept: string,
  onReading?: () => Promise<boolean>,
): Promise<string | null> {
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.oncancel = () => resolve(null);
    input.onchange = async () => {
      const file = input.files?.[0];
      if (!file) {
        resolve(null);
        return;
      }
      try {
        if (onReading && !(await onReading())) {
          resolve(null);
          return;
        }
      } catch {
        resolve(null);
        return;
      }
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result ?? ""));
      reader.onerror = () => resolve(null);
      reader.onabort = () => resolve(null);
      reader.readAsText(file);
    };
    input.click();
  });
}

/** Pick an import file via SAF (Android), the Tauri dialog (desktop), or a hidden file input,
 *  returning its text, or `null` when cancelled / unreadable / stale view. */
export async function pickImportFile(
  host: IoHost,
  view: SessionViewToken,
  filters: { name: string; extensions: string[] }[],
  onReading?: () => Promise<boolean>,
  isCurrent?: () => boolean,
): Promise<string | null> {
  try {
    const result = await awaitCurrentView(host.sessionView, view, async () => {
      if (isTauriRuntime()) {
        if (isAndroid()) {
          // Android providers often report CSV/1PIF as plain text or generic
          // binary. The backend checks DISPLAY_NAME rather than the opaque URI.
          const types: Record<string, string> = {
            csv: "text/csv",
            xml: "application/xml",
            json: "application/json",
            "1pif": "application/octet-stream",
          };
          const mimeTypes = [
            ...new Set([
              ...filters
                .flatMap((filter) => filter.extensions)
                .map((ext) => types[ext.replace(/^\./, "").toLowerCase()])
                .filter(Boolean),
              ...(filters.some((filter) => filter.extensions.some((ext) => /^\.?xml$/i.test(ext)))
                ? ["text/xml"]
                : []),
              "text/plain",
              "application/octet-stream",
            ]),
          ];
          const picked = await openDocument(mimeTypes);
          if (!picked?.uri || !host.sessionView.isCurrent(view)) return null;
          if (onReading && !(await onReading())) return null;
          return await invoke<string>("read_text_file", {
            path: picked.uri,
            fileName: picked.name ?? null,
          });
        }
        const selected = await open({ multiple: false, filters });
        if (!host.sessionView.isCurrent(view)) return null;
        if (!selected || (onReading && !(await onReading()))) return null;
        return selected ? await invoke<string>("read_text_file", { path: String(selected) }) : null;
      }
      // Mirror the native dialog's filters in the hidden input's accept list.
      const accept = filters
        .flatMap((f) => f.extensions)
        .map((ext) => (ext === "*" ? "" : `.${ext.replace(/^\./, "")}`))
        .filter(Boolean)
        .join(",");
      return await readPickedFile(accept, onReading);
    });
    return result.current && (isCurrent?.() ?? true) ? result.value : null;
  } catch {
    if (host.sessionView.isCurrent(view) && (isCurrent?.() ?? true))
      host.notify(t(lang(), "io.readFailedGeneric"), "error");
    return null;
  }
}

/** Native Bitwarden import retains folders/collections without plaintext IPC. */
export async function importBitwarden(
  host: IoHost,
  view: SessionViewToken,
  baseGroupUuid: string | null,
): Promise<void> {
  if (!host.sessionView.isCurrent(view)) return;
  if (!isTauriRuntime()) {
    host.notify(
      t(lang(), "browser.unsupported", { feature: t(lang(), "browser.featBitwardenImport") }),
      "error",
    );
    return;
  }
  const activity = beginImport(host, view);
  try {
    const picked = isAndroid()
      ? await openDocument(["application/json", "text/plain", "application/octet-stream"])
      : await open({
          multiple: false,
          filters: [{ name: t(lang(), "page.filterJson"), extensions: ["json"] }],
        });
    if (!activity.current() || !picked) return;
    const selection =
      typeof picked === "string"
        ? { uri: picked, name: null }
        : Array.isArray(picked)
          ? null
          : picked;
    if (!selection?.uri) return;
    if (!activity.current()) return;
    if (!host.requestBitwardenSettings) throw new Error(t(lang(), "io.bitwardenSettingsInvalid"));
    const chosen = await host.requestBitwardenSettings(view);
    if (!chosen || !activity.current()) return;
    const uriSettings = copyBitwardenUriSettings(chosen);
    if (!(await activity.show("processing"))) return;
    const counts = await vault.callInSession(view.sessionId, () =>
      vault.importBitwarden(
        selection.uri,
        selection.name ?? null,
        baseGroupUuid,
        uriSettings,
        activity.nativeProgress,
      ),
    );
    if (!activity.current()) return;
    host.notify(
      counts.unresolvedMemberships
        ? t(lang(), "io.bitwardenImported", {
            n: counts.items,
            memberships: counts.unresolvedMemberships,
          })
        : t(lang(), "io.imported", { n: counts.items }),
    );
  } catch {
    if (activity.current()) host.notify(t(lang(), "io.importFailedGeneric"), "error");
  } finally {
    activity.finish();
  }
}

/** Complete native XML import: only selection identity and masked state cross IPC. */
export async function importKeePassXml(
  host: IoHost,
  view: SessionViewToken,
  baseGroupUuid: string | null,
): Promise<void> {
  if (!host.sessionView.isCurrent(view)) return;
  if (!isTauriRuntime()) {
    host.notify(
      t(lang(), "browser.unsupported", { feature: t(lang(), "page.filterXml") }),
      "error",
    );
    return;
  }
  const activity = beginImport(host, view);
  try {
    const picked = isAndroid()
      ? await openDocument(["application/xml", "text/xml", "application/octet-stream"])
      : await open({
          multiple: false,
          filters: [{ name: t(lang(), "page.filterXml"), extensions: ["xml"] }],
        });
    if (!activity.current() || !picked) return;
    const selection =
      typeof picked === "string"
        ? { uri: picked, name: null }
        : Array.isArray(picked)
          ? null
          : picked;
    if (!selection?.uri) return;
    if (!(await activity.show("processing"))) return;
    const counts = await vault.callInSession(view.sessionId, () =>
      vault.importKeePassXml(
        selection.uri,
        selection.name ?? null,
        baseGroupUuid,
        activity.nativeProgress,
      ),
    );
    if (!activity.current()) return;
    host.notify(t(lang(), "io.imported", { n: counts.items }));
  } catch {
    if (activity.current()) host.notify(t(lang(), "io.importFailedGeneric"), "error");
  } finally {
    activity.finish();
  }
}

/** Complete native 1PIF import: only selection identity and masked state cross IPC. */
export async function importOnePif(
  host: IoHost,
  view: SessionViewToken,
  baseGroupUuid: string | null,
): Promise<void> {
  if (!host.sessionView.isCurrent(view)) return;
  if (!isTauriRuntime()) {
    host.notify(
      t(lang(), "browser.unsupported", { feature: t(lang(), "page.filter1pif") }),
      "error",
    );
    return;
  }
  const activity = beginImport(host, view);
  try {
    const picked = isAndroid()
      ? await openDocument(["text/plain", "application/octet-stream"])
      : await open({
          multiple: false,
          filters: [{ name: t(lang(), "page.filter1pif"), extensions: ["1pif"] }],
        });
    if (!activity.current() || !picked) return;
    const selection =
      typeof picked === "string"
        ? { uri: picked, name: null }
        : Array.isArray(picked)
          ? null
          : picked;
    if (!selection?.uri) return;
    if (!(await activity.show("processing"))) return;
    const counts = await vault.callInSession(view.sessionId, () =>
      vault.importOnePif(
        selection.uri,
        selection.name ?? null,
        baseGroupUuid,
        activity.nativeProgress,
      ),
    );
    if (!activity.current()) return;
    host.notify(
      counts.items === 0
        ? t(lang(), "page.no1pEntries")
        : t(lang(), "io.imported", { n: counts.items }),
    );
  } catch {
    if (activity.current()) host.notify(t(lang(), "io.importFailedGeneric"), "error");
  } finally {
    activity.finish();
  }
}

/** Native ZIP import: the renderer handles a selection and masked result only. */
export async function importOnePux(
  host: IoHost,
  view: SessionViewToken,
  baseGroupUuid: string | null,
): Promise<void> {
  if (!host.sessionView.isCurrent(view)) return;
  if (!isTauriRuntime()) {
    host.notify(
      t(lang(), "browser.unsupported", { feature: t(lang(), "browser.feat1pImport") }),
      "error",
    );
    return;
  }
  const activity = beginImport(host, view);
  try {
    const picked = isAndroid()
      ? await openDocument(["application/zip", "application/octet-stream"])
      : await open({
          multiple: false,
          filters: [{ name: t(lang(), "page.filter1pux"), extensions: ["1pux"] }],
        });
    if (!activity.current() || !picked) return;
    const selection =
      typeof picked === "string"
        ? { uri: picked, name: null }
        : Array.isArray(picked)
          ? null
          : picked;
    if (!selection?.uri) return;
    if (!(await activity.show("processing"))) return;
    const counts = await vault.callInSession(view.sessionId, () =>
      vault.importOnePux(
        selection.uri,
        selection.name ?? null,
        baseGroupUuid,
        activity.nativeProgress,
      ),
    );
    if (!activity.current()) return;
    host.notify(
      counts.unreferencedFiles
        ? t(lang(), "io.onepuxImported", { n: counts.items, files: counts.unreferencedFiles })
        : t(lang(), "io.imported", { n: counts.items }),
    );
  } catch {
    if (activity.current()) host.notify(t(lang(), "io.importFailedGeneric"), "error");
  } finally {
    activity.finish();
  }
}

/** Resolve each row's group and add it as an entry; reports a one-shot summary.
 *  Every unique group path is resolved once (creating missing groups), then all
 *  entries are bulk-inserted in a single IPC call instead of one `add_entry`
 *  round-trip per row. */
export async function importEntries(
  host: IoHost,
  entries: ImportEntry[],
  view: SessionViewToken,
  baseGroupUuid: string | null,
): Promise<void> {
  if (!host.sessionView.isCurrent(view)) return;
  const activity = beginImport(host, view);
  try {
    if (await applyImportEntries(host, entries, view, baseGroupUuid, activity))
      host.notify(t(lang(), "io.imported", { n: entries.length }));
  } catch {
    if (activity.current()) host.notify(t(lang(), "io.importFailedGeneric"), "error");
  } finally {
    activity.finish();
  }
}

/** One activity spans the picker, read, parser and bulk import; the picker itself
 * is never covered by a status modal. Parser data remains in this local flow. */
export async function importTextFile(
  host: IoHost,
  view: SessionViewToken,
  baseGroupUuid: string | null,
  options: {
    filters: { name: string; extensions: string[] }[];
    parse: (text: string) => ImportEntry[] | Promise<ImportEntry[]>;
    /** Optional source choice precedes parsing; status is suspended during it. */
    prepare?: (text: string, whenCurrent: () => boolean) => Promise<boolean>;
    emptyMessage: string;
  },
): Promise<void> {
  if (!host.sessionView.isCurrent(view)) return;
  const activity = beginImport(host, view);
  try {
    const text = await pickImportFile(
      host,
      view,
      options.filters,
      () => activity.show("reading"),
      activity.current,
    );
    if (text === null || !activity.current()) return;
    if (options.prepare) {
      activity.hide();
      // Unmount the progress shell before any interactive source dialog opens.
      await tick();
      if (
        !activity.current() ||
        !(await options.prepare(text, activity.current)) ||
        !activity.current()
      )
        return;
    }
    if (!(await activity.show("parsing"))) return;
    const entries = await options.parse(text);
    if (!activity.current()) return;
    if (entries.length === 0) {
      host.notify(options.emptyMessage);
      return;
    }
    if (await applyImportEntries(host, entries, view, baseGroupUuid, activity))
      host.notify(t(lang(), "io.imported", { n: entries.length }));
  } catch {
    if (activity.current()) host.notify(t(lang(), "io.importFailedGeneric"), "error");
  } finally {
    activity.finish();
  }
}

async function applyImportEntries(
  host: IoHost,
  entries: ImportEntry[],
  view: SessionViewToken,
  baseGroupUuid: string | null,
  activity: ImportActivity,
): Promise<boolean> {
  if (!(await activity.show("groups"))) return false;
  const startState = host.currentState();
  if (!startState) return false;
  const { sessionId } = view;
  if (host.importGroupPaths) {
    const inputs: GroupPathImportInput[] = entries.map((entry) => ({
      groupParts: entry.groupParts
        ? [...entry.groupParts]
        : entry.group
            .split("/")
            .map((part) => part.trim())
            .filter(Boolean),
      entry: {
        qualityCheck: entry.qualityCheck,
        favorite: entry.favorite,
        groupUuid: baseGroupUuid ?? startState.root.uuid,
        title: entry.title,
        username: entry.username,
        password: entry.password,
        url: entry.url,
        notes: entry.notes,
        totp: entry.totp || undefined,
        expires: entry.expires || undefined,
        customFields: entry.customFields,
        attachments: [],
      },
    }));
    // Capture complete cells as well as paths before the status transition.
    const copied = structuredClone(inputs);
    if (!(await activity.show("applying"))) return false;
    await host.importGroupPaths(sessionId, copied, startState.revision, activity.current);
    return activity.current();
  }
  const groupCache = new Map<string, string>();
  const paths = entries.map((entry) => ({
    key: JSON.stringify(entry.groupParts ?? entry.group),
    path: entry.group,
    parts: entry.groupParts ? [...entry.groupParts] : undefined,
  }));
  const resolver: ImportGroupResolver<VaultState> = {
    state: startState,
    baseUuid: baseGroupUuid ?? startState.root.uuid,
    groups: buildGroupPathIndex(startState.root),
  };
  for (const path of paths) {
    if (!activity.current()) return false;
    const { key } = path;
    if (!groupCache.has(key)) {
      const groupUuid = await resolveImportGroupPath({
        path: path.path,
        parts: path.parts,
        sessionId,
        lang: lang(),
        resolver,
        createGroup: (ownerId, parentUuid, name) => {
          if (!activity.current()) throw new Error("Import view changed");
          return vault.callInSession(ownerId, () => vault.addGroup({ parentUuid, name }));
        },
        findCreatedUuid: (state, parentUuid, name) => {
          const parent = findGroupIn(state.root, parentUuid);
          return parent?.children.find((group) => group.name === name)?.uuid ?? null;
        },
      });
      if (!activity.current()) return false;
      groupCache.set(key, groupUuid);
    }
  }
  const inputs: ImportEntryInput[] = entries.map((entry, index) => ({
    qualityCheck: entry.qualityCheck,
    favorite: entry.favorite,
    groupUuid: groupCache.get(paths[index].key)!,
    title: entry.title,
    username: entry.username,
    password: entry.password,
    url: entry.url,
    notes: entry.notes,
    totp: entry.totp || undefined,
    expires: entry.expires || undefined,
    customFields: entry.customFields,
    attachments: [],
  }));
  if (!(await activity.show("applying"))) return false;
  await vault.callInSession(sessionId, () => vault.addEntries(inputs));
  return activity.current();
}
