/** Native user cancellation is not a failed master-key submission. */
export function isVaultOpenCancelled(failure: unknown): boolean {
  const message =
    failure instanceof Error ? failure.message : typeof failure === "string" ? failure : "";
  return message.startsWith("VAULT_OPEN_CANCELLED:");
}
