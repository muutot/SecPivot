import { get } from "svelte/store";
import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
import { invoke } from "@tauri-apps/api/core";

interface ClipboardOwnership {
  fingerprint: Uint8Array;
}

let clearTimer: ReturnType<typeof setTimeout> | null = null;
let lastCopy: ClipboardOwnership | null = null;
let operationEpoch = 0;
let writeTail: Promise<void> | null = null;

interface NativeCopyReceipt {
  clearSeconds: number;
  windowToken: string | null;
}

/** Hint selects the bridge; only its explicit null response permits fallback. */
function hasNativeClipboardHint(): boolean {
  return (
    isTauriRuntime() &&
    !isMobile() &&
    typeof navigator !== "undefined" &&
    /Windows|Win32|Win64/i.test(`${navigator.userAgent} ${navigator.platform}`)
  );
}

function admitNativeReceipt(source: unknown): NativeCopyReceipt | null {
  if (source === null) return null;
  if (!source || typeof source !== "object" || Array.isArray(source)) {
    throw new Error("Invalid native clipboard receipt");
  }
  const receipt = source as Partial<NativeCopyReceipt>;
  if (
    typeof receipt.clearSeconds !== "number" ||
    !Number.isSafeInteger(receipt.clearSeconds) ||
    receipt.clearSeconds < 0 ||
    !(
      receipt.windowToken === null ||
      (typeof receipt.windowToken === "string" &&
        receipt.windowToken.length > 0 &&
        receipt.windowToken.length <= 128)
    )
  ) {
    throw new Error("Invalid native clipboard receipt");
  }
  return receipt as NativeCopyReceipt;
}

/** Preserve this renderer's write order. Start an idle write synchronously so
 * the caller's visible-view guard still immediately precedes Clipboard API use.
 * A rejected write releases the queue without swallowing the caller's error. */
function serializeWrite<T>(operation: () => Promise<T>): Promise<T> {
  const previous = writeTail;
  let result: Promise<T>;
  try {
    result = previous ? previous.then(operation) : operation();
  } catch (error) {
    result = Promise.reject(error);
  }
  const tail = result.then(
    () => {},
    () => {},
  );
  writeTail = tail;
  void tail.then(() => {
    if (writeTail === tail) writeTail = null;
  });
  return result;
}

function releaseOwnership(owned: ClipboardOwnership | null): void {
  if (!owned) return;
  if (lastCopy === owned) lastCopy = null;
  owned.fingerprint.fill(0);
}

function cancelRendererTimer(): void {
  if (clearTimer) clearTimeout(clearTimer);
  clearTimer = null;
}

async function fingerprintText(text: string): Promise<Uint8Array> {
  const bytes = new TextEncoder().encode(text);
  try {
    return new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  } finally {
    bytes.fill(0);
  }
}

/** `afterCopy` runs only for a completed copy that still owns this operation.
 * It is synchronous at the admission point, before any follow-up promise. */
export async function copyText(
  text: string,
  afterCopy?: (windowToken?: string) => void | Promise<void>,
  windowOrigin?: { token: string; sessionId: string; whenCurrent: () => boolean },
  whenCurrent?: () => boolean,
): Promise<void> {
  const epoch = ++operationEpoch;
  cancelRendererTimer();
  releaseOwnership(lastCopy);
  const current = () => epoch === operationEpoch && (!whenCurrent || whenCurrent());
  let nativeReceipt: NativeCopyReceipt | undefined;
  let copied = false;
  try {
    await serializeWrite(async () => {
      if (!current()) return;
      if (hasNativeClipboardHint()) {
        // Saved native scalars must reflect pending settings. Revalidate the
        // visible source after this await, immediately before publication IPC.
        await appSettings.flush(true);
        if (!current()) return;
        const origin = windowOrigin?.whenCurrent()
          ? { token: windowOrigin.token, sessionId: windowOrigin.sessionId }
          : undefined;
        const receipt = admitNativeReceipt(
          await invoke<unknown>("clipboard_write_text", {
            text,
            ...(origin ? { windowOrigin: origin } : {}),
          }),
        );
        if (receipt !== null) {
          nativeReceipt = receipt;
          copied = true;
          return;
        }
        if (!current()) return;
      }
      await copyRaw(text);
      copied = true;
    });
  } catch (error) {
    if (epoch === operationEpoch) releaseOwnership(lastCopy);
    throw error;
  }
  if (!copied || !current()) return;
  if (nativeReceipt) {
    // Native publication already scheduled its exact sequence and retained no
    // plaintext. Do not re-reserve a legacy renderer wipe or window ticket.
    if (afterCopy && current()) await afterCopy(nativeReceipt.windowToken ?? undefined);
    return;
  }
  const seconds = get(appSettings).security.clipboardClearSeconds;
  let windowToken: string | undefined;
  if (isTauriRuntime()) {
    // Also send zero: it supersedes an earlier backend timer. The backend
    // zeroizes this short-lived input and retains only its fingerprint.
    if (windowOrigin && windowOrigin.whenCurrent()) {
      try {
        await appSettings.flush();
        if (epoch === operationEpoch && windowOrigin.whenCurrent()) {
          // An IPC failure is not permission to close an unbound workspace.
          // Native admission will cancel this token if no ticket was recorded.
          windowToken = windowOrigin.token;
          windowToken =
            (await invoke<string | null>("clipboard_schedule_wipe", {
              text,
              seconds,
              windowOrigin: { token: windowOrigin.token, sessionId: windowOrigin.sessionId },
            })) ?? undefined;
        }
      } catch {
        // A window follow-up is best effort; copying and sensitive locking still work.
        if (epoch === operationEpoch) {
          void invoke("clipboard_schedule_wipe", { text, seconds }).catch(() => {});
        }
      }
    } else {
      void invoke("clipboard_schedule_wipe", { text, seconds }).catch(() => {});
    }
  }
  if (seconds > 0) {
    try {
      const fingerprint = await fingerprintText(text);
      if (epoch !== operationEpoch) {
        fingerprint.fill(0);
        return;
      }
      const owned = { fingerprint };
      lastCopy = owned;
      clearTimer = setTimeout(() => void clearOwnedClipboard(owned), seconds * 1000);
    } catch {
      // No Web Crypto means no renderer baseline, never a retained plaintext
      // fallback. The native scheduled wipe remains available on Windows.
    }
  }
  if (afterCopy && epoch === operationEpoch) await afterCopy(windowToken);
}

/** Clear only the copy owned by this timer. Object identity distinguishes
 * separate copies even when their contents are identical. */
async function clearOwnedClipboard(owned: ClipboardOwnership): Promise<void> {
  if (lastCopy !== owned) return;
  try {
    if (isTauriRuntime()) {
      const cleared = await serializeWrite(async () => {
        if (lastCopy !== owned) return false;
        return invoke<boolean | null>("clipboard_clear_if_matches", {
          fingerprint: Array.from(owned.fingerprint),
        });
      });
      if (cleared !== null) return;
    }
    // The Web Clipboard API has no atomic compare-and-clear. Require a
    // successful read, then revalidate ownership after every async step.
    const read = navigator.clipboard?.readText;
    if (!read) return;
    const current = await read.call(navigator.clipboard);
    if (lastCopy !== owned) return;
    const fingerprint = await fingerprintText(current);
    try {
      if (lastCopy !== owned || !fingerprint.every((byte, i) => byte === owned.fingerprint[i])) {
        return;
      }
      await serializeWrite(() => (lastCopy === owned ? copyRaw("") : Promise.resolve()));
    } finally {
      fingerprint.fill(0);
    }
  } catch {
    // Unreadable clipboard content must never be blindly cleared.
  } finally {
    releaseOwnership(owned);
  }
}

export async function clearClipboardIfUnchanged(): Promise<void> {
  const owned = lastCopy;
  if (owned) await clearOwnedClipboard(owned);
}

/** Serialize entry publication with text and explicit clearing. Retire older
 * renderer ownership before waiting for settings/native IPC. */
export function publishEntryExchange<T>(
  publish: (whenCurrent: () => boolean) => Promise<T>,
): Promise<T> {
  const epoch = ++operationEpoch;
  cancelRendererTimer();
  releaseOwnership(lastCopy);
  return serializeWrite(() => {
    const whenCurrent = () => epoch === operationEpoch;
    if (!whenCurrent()) throw new Error("CLIPBOARD_COPY_REPLACED");
    return publish(whenCurrent);
  });
}

/** Legacy bridge for callers that published binary content separately.
 * Production entry exchange commits its wipe in the native write command. */
export async function scheduleExchangeWipe(): Promise<void> {
  operationEpoch += 1;
  cancelRendererTimer();
  releaseOwnership(lastCopy);
  const seconds = get(appSettings).security.clipboardClearSeconds;
  if (isTauriRuntime()) {
    try {
      await invoke("clipboard_schedule_exchange_wipe", { seconds });
    } catch {
      // best-effort; never fall back to text for a binary payload
    }
  }
}

/** Lock-time clearing invalidates outstanding renderer ownership work. */
export async function clearClipboard(): Promise<void> {
  operationEpoch += 1;
  cancelRendererTimer();
  releaseOwnership(lastCopy);
  // An already-started browser write cannot be cancelled. Drain it before the
  // explicit clear, and invalidate queued copies synchronously above.
  await serializeWrite(clearRawClipboard);
}

async function clearRawClipboard(): Promise<void> {
  if (isTauriRuntime()) {
    try {
      await invoke("clipboard_cancel_scheduled_wipe");
    } catch {
      // Continue with explicit clearing even if cancellation is unavailable.
    }
  }
  try {
    if (isTauriRuntime()) {
      const cleared = await invoke<boolean>("clipboard_clear");
      if (cleared) return;
    }
    await copyRaw("");
  } catch {
    try {
      await copyRaw("");
    } catch {
      // Clipboard access unavailable; locking still closes the vault.
    }
  }
}

async function copyRaw(text: string): Promise<void> {
  if (navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const textarea = document.createElement("textarea");
  textarea.value = text;
  textarea.style.position = "fixed";
  textarea.style.opacity = "0";
  try {
    document.body.appendChild(textarea);
    textarea.select();
    if (!document.execCommand("copy")) throw new Error("复制失败");
  } finally {
    textarea.value = "";
    textarea.remove();
  }
}
