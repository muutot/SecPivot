import { Channel } from "@tauri-apps/api/core";

export type NativeImportStatusPhase = "reading" | "parsing" | "applying";

/** One request owns one channel; only fixed phase strings may reach its view. */
export function openNativeImportProgress(
  onPhase: ((phase: NativeImportStatusPhase) => void) | undefined,
  whenCurrent: () => boolean,
): { channel: Channel<unknown> | null; close: () => void } {
  if (!onPhase || !whenCurrent()) return { channel: null, close: () => {} };
  let closed = false;
  let lastPhase = 0;
  const channel = new Channel<unknown>((phase) => {
    if (closed) return;
    if (!whenCurrent()) {
      closed = true;
      return;
    }
    const order = phase === "reading" ? 1 : phase === "parsing" ? 2 : phase === "applying" ? 3 : 0;
    if (!order || order <= lastPhase) return;
    lastPhase = order;
    try {
      onPhase(phase as NativeImportStatusPhase);
    } catch {
      // Display feedback cannot alter mutation or channel delivery semantics.
    }
  });
  return {
    channel,
    close: () => {
      closed = true;
      // Release the view callback even if native argument admission failed.
      channel.onmessage = () => {};
    },
  };
}
