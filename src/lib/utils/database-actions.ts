import type { VaultState } from "$lib/types/vault";

/** KeePass disables a clean database's Save action only when explicitly requested. */
export function canSaveDatabase(
  state: Pick<VaultState, "dirty" | "readOnly"> | null,
  disableSaveIfNotModified: boolean,
): boolean {
  return state !== null && !state.readOnly && (!disableSaveIfNotModified || state.dirty);
}

/** HideCloseDatabaseButton hides the toolbar action only in the single-database case. */
export function showCloseDatabaseButton(
  sessionCount: number,
  hideCloseDatabaseButton: boolean,
): boolean {
  return (
    Number.isInteger(sessionCount) &&
    sessionCount > 0 &&
    (sessionCount > 1 || !hideCloseDatabaseButton)
  );
}
