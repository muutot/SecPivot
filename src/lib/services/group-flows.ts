//! Group/recycle-bin mutation flows shared with `+page.svelte`, following the
//! `IoHost` seam pattern: session staleness guards, busy tokens, toasts and
//! two-step confirmations behave exactly as before extraction — the page owns
//! every piece of dialog `$state` and hands narrow callbacks in (`closeModal`,
//! `resetSelectedGroup`, …). Do not reorder staleness checks: they decide
//! whether a toast is shown and whether a dialog closes.

import { get } from "svelte/store";
import { appSettings } from "$lib/services/settings";
import { t } from "$lib/i18n";
import type { TipKind } from "$lib/services/tips";
import { vault } from "$lib/services/vault";
import type { EntryIconSelection } from "$lib/types/vault";
import {
  LatestOperationGuard,
  SessionViewGuard,
  type SessionViewToken,
} from "$lib/utils/session-state";

export type GroupFlowHost = {
  sessionView: SessionViewGuard;
  /** Busy token for the create-group dialog. */
  createOperations: LatestOperationGuard;
  /** Busy token for the group-icon dialog. */
  iconOperations: LatestOperationGuard;
  notify: (message: string, kind?: TipKind) => void;
  /** Register a confirmation dialog; `onconfirm` runs only on approval. */
  ask: (message: string, onconfirm: () => Promise<void>) => void;
};

/** Current UI locale for toasts/confirmations (read lazily: the language
 *  can change at runtime via settings). */
function lang() {
  return get(appSettings).general.language;
}

/** Create a group inside the create-group dialog flow.
 *
 * Branch parity with the original page code:
 * - stale view after add → return without closing the dialog or toasting;
 * - failure → toast only when the view is still current, dialog stays open;
 * - busy flag raises at flow start and resets only when the view is current
 *   AND the started operation is still the latest one (`resetBusy` runs
 *   under that exact condition). */
export async function createGroupFlow(
  host: GroupFlowHost,
  params: {
    view: SessionViewToken;
    sessionId: string;
    parentUuid: string | null;
    name: string;
    iconIndex: number | null;
    closeModal: () => void;
    setBusy: (value: boolean) => void;
    resetBusy: () => void;
  },
): Promise<void> {
  const { view, sessionId } = params;
  const operation = host.createOperations.begin();
  params.setBusy(true);
  try {
    await vault.callInSession(sessionId, () =>
      vault.addGroup({
        parentUuid: params.parentUuid,
        name: params.name,
        icon: params.iconIndex ?? undefined,
      }),
    );
    if (!host.sessionView.isCurrent(view)) return;
    params.closeModal();
    host.notify(t(lang(), "groupflow.created"));
  } catch (e) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.createFailed", { e: String(e) }), "error");
  } finally {
    if (host.sessionView.isCurrent(view) && host.createOperations.isCurrent(operation)) {
      params.resetBusy();
    }
  }
}

/** Rename a group; toasts only for the current view. */
export async function renameGroupFlow(
  host: GroupFlowHost,
  params: { view: SessionViewToken; sessionId: string; uuid: string; name: string },
): Promise<void> {
  const { view, sessionId, uuid, name } = params;
  try {
    await vault.callInSession(sessionId, () => vault.renameGroup(uuid, name));
    if (!host.sessionView.isCurrent(view)) return;
    host.notify(t(lang(), "groupflow.renamed"));
  } catch (e) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.renameFailed", { e: String(e) }), "error");
  }
}

/** Persist group meta (notes/tags/search flag).
 *
 * Returns `true` only when the write succeeded AND the view is current AND
 * `stillTarget()` still holds — mirroring the original dialog contract where
 * a stale or re-targeted dialog reports "not saved" without closing. */
export async function saveGroupMetaFlow(
  host: GroupFlowHost,
  params: {
    view: SessionViewToken;
    sessionId: string;
    uuid: string;
    meta: { notes?: string; tags?: string; enableSearching?: boolean };
    stillTarget: () => boolean;
  },
): Promise<boolean> {
  const { view, sessionId, uuid, meta } = params;
  try {
    await vault.callInSession(sessionId, () => vault.updateGroupMeta(uuid, meta));
    if (!host.sessionView.isCurrent(view) || !params.stillTarget()) return false;
    host.notify(t(lang(), "groupflow.metaSaved"));
    return true;
  } catch (e) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.metaFailed", { e: String(e) }), "error");
    return false;
  }
}

/** Apply a picked group icon inside the icon-dialog flow; same branch parity
 *  as {@link createGroupFlow} (close + toast on success only). */
export async function changeGroupIconFlow(
  host: GroupFlowHost,
  params: {
    view: SessionViewToken;
    sessionId: string;
    uuid: string;
    pick: EntryIconSelection | null;
    revision: number;
    stillTarget: () => boolean;
    whenCurrent: () => boolean;
    closeModal: () => void;
    setBusy: (value: boolean) => void;
    resetBusy: () => void;
  },
): Promise<void> {
  const { view, sessionId } = params;
  if (!host.sessionView.isCurrent(view) || !params.whenCurrent()) return;
  const pick = params.pick ? { ...params.pick } : null;
  const operation = host.iconOperations.begin();
  params.setBusy(true);
  try {
    await vault.callInSession(sessionId, () =>
      vault.setGroupIconSelection(params.uuid, pick, params.revision, params.whenCurrent),
    );
    if (!host.sessionView.isCurrent(view) || !params.stillTarget()) return;
    params.closeModal();
    host.notify(t(lang(), "groupflow.iconUpdated"));
  } catch (e) {
    if (host.sessionView.isCurrent(view) && params.stillTarget())
      host.notify(t(lang(), "groupflow.iconFailed", { e: String(e) }), "error");
  } finally {
    if (
      host.sessionView.isCurrent(view) &&
      host.iconOperations.isCurrent(operation) &&
      params.stillTarget()
    ) {
      params.resetBusy();
    }
  }
}

/** Register the delete-group confirmation. `inBin` picks the permanent vs.
 *  recycle-bin wording; approval clears the selected group when it was the
 *  deleted one (`resetSelectedGroup` encapsulates that comparison). */
export function confirmDeleteGroupFlow(
  host: GroupFlowHost,
  params: {
    view: SessionViewToken;
    sessionId: string;
    uuid: string;
    inBin: boolean;
    /** Explicit action, disabled recycling, or a bin/ancestor removal. */
    permanent?: boolean;
    resetSelectedGroup: () => void;
  },
): void {
  const { view, sessionId, uuid, inBin } = params;
  const permanent = inBin || (params.permanent ?? false);
  host.ask(t(lang(), permanent ? "groupflow.deletePermAsk" : "groupflow.deleteAsk"), async () => {
    if (!host.sessionView.isCurrent(view)) return;
    try {
      await vault.callInSession(sessionId, () => vault.deleteGroup(uuid, permanent));
      if (!host.sessionView.isCurrent(view)) return;
      params.resetSelectedGroup();
      host.notify(t(lang(), permanent ? "groupflow.deletedPerm" : "groupflow.deletedBin"));
    } catch (e) {
      if (host.sessionView.isCurrent(view))
        host.notify(t(lang(), "groupflow.deleteFailed", { e: String(e) }), "error");
    }
  });
}

/** Register the empty-recycle-bin confirmation. */
export function confirmEmptyRecycleBinFlow(
  host: GroupFlowHost,
  params: { view: SessionViewToken; sessionId: string },
): void {
  const { view, sessionId } = params;
  host.ask(t(lang(), "groupflow.emptyAsk"), async () => {
    if (!host.sessionView.isCurrent(view)) return;
    try {
      await vault.callInSession(sessionId, () => vault.emptyRecycleBin());
      if (!host.sessionView.isCurrent(view)) return;
      host.notify(t(lang(), "groupflow.emptied"));
    } catch (e) {
      if (host.sessionView.isCurrent(view))
        host.notify(t(lang(), "groupflow.emptyFailed", { e: String(e) }), "error");
    }
  });
}

/** Restore a recycled subtree to its valid previous group, or the root fallback. */
export async function restoreGroupFlow(
  host: GroupFlowHost,
  params: { view: SessionViewToken; sessionId: string; uuid: string },
): Promise<void> {
  const { view, sessionId, uuid } = params;
  try {
    await vault.callInSession(sessionId, () => vault.restoreGroup(uuid));
    if (!host.sessionView.isCurrent(view)) return;
    host.notify(t(lang(), "groupflow.restored"));
  } catch (e) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.restoreFailed", { e: String(e) }), "error");
  }
}

/** Move entries into a group one by one (original semantics: sequential calls,
 *  a mid-run stale view stops further moves without a toast). */
export async function moveEntriesFlow(
  host: GroupFlowHost,
  params: { view: SessionViewToken; sessionId: string; groupUuid: string; uuids: string[] },
): Promise<void> {
  const { view, sessionId, groupUuid, uuids } = params;
  try {
    for (const uuid of uuids) {
      await vault.callInSession(sessionId, () => vault.moveEntry(uuid, groupUuid));
    }
    if (!host.sessionView.isCurrent(view)) return;
    host.notify(t(lang(), "groupflow.moved", { n: uuids.length }));
  } catch (e) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.moveFailed", { e: String(e) }), "error");
  }
}

/** Persist one group's expanded flag (no success toast on purpose). */
export async function setGroupExpandedFlow(
  host: GroupFlowHost,
  params: { view: SessionViewToken; sessionId: string; uuid: string; expanded: boolean },
): Promise<void> {
  const { view, sessionId, uuid, expanded } = params;
  try {
    await vault.callInSession(sessionId, () => vault.setGroupExpanded(uuid, expanded));
  } catch (error) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.expandFailed", { e: String(error) }), "error");
  }
}

/** Persist expanded flags for several groups at once (no success toast). */
export async function setGroupsExpandedFlow(
  host: GroupFlowHost,
  params: { view: SessionViewToken; sessionId: string; uuids: string[]; expanded: boolean },
): Promise<void> {
  const { view, sessionId, uuids, expanded } = params;
  try {
    await vault.callInSession(sessionId, () => vault.setGroupsExpanded(uuids, expanded));
  } catch (error) {
    if (host.sessionView.isCurrent(view))
      host.notify(t(lang(), "groupflow.expandFailed", { e: String(error) }), "error");
  }
}
