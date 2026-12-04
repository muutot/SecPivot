import { get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { appSettings, isTauriRuntime } from "$lib/services/settings";
import { vault, isVaultClosePending } from "$lib/services/vault";
import { clearClipboard, copyText } from "$lib/utils/clipboard";
import { ActivityLeaseGuard, KeyedViewGuard } from "$lib/utils/session-state";
import { closeErrorKind, reportCloseError } from "$lib/services/vault-close";
import { installNativeApplicationIdle } from "$lib/services/application-idle-lock";

/**
 * Single lock path shared by the manual lock button, idle auto-lock, and
 * `lockAfterAction`. Clears the clipboard when `clearOnLock` is enabled and
 * closes every open session without waiting for clipboard I/O; `remembered`
 * stays so the lock screen can offer a quick reopen. When
 * `minimizeAfterLocking` is on (KeePass default), the main window minimizes
 * after the sessions closed — best-effort, never blocks or fails the lock.
 */
export async function lockVault(options?: {
  preserveClipboard?: boolean;
  whenCurrent?: () => boolean;
  copyWindowToken?: string;
  systemLockToken?: string;
  globalIdleToken?: string;
  timedIdle?: boolean;
}): Promise<void> {
  // `lockAfterAction` copies first and then locks: clearing here would wipe the
  // value that was just copied (the timed `clipboardClearSeconds` wipe stays
  // armed via `copyText`). All other lock paths clear as before.
  const clearing =
    !options?.preserveClipboard && get(appSettings).security.clearOnLock
      ? clearClipboard()
      : Promise.resolve();
  const [, exiting] = await Promise.all([
    clearing,
    vault.closeAll(
      options?.whenCurrent,
      options?.copyWindowToken,
      options?.systemLockToken,
      options?.globalIdleToken,
      options?.timedIdle,
    ),
  ]);
  if (
    !exiting &&
    !vault.get() &&
    !vault.getActiveSessionId() &&
    isTauriRuntime() &&
    get(appSettings).security.minimizeAfterLocking
  ) {
    try {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      void getCurrentWindow().minimize();
    } catch {
      // Minimizing is cosmetic; a failure must not affect the lock outcome.
    }
  }
}

/** Event handlers own their failures; cancelling a native prompt keeps the
 * workspace open, and a concurrent close never opens a second prompt. */
export async function lockVaultAutomatically(timedIdle = false): Promise<void> {
  try {
    await lockVault({ timedIdle });
  } catch (error) {
    reportCloseError(error, true);
  }
}

/**
 * Persist the master password in the OS credential store (Windows Hello)
 * after a successful password unlock, when the setting is enabled.
 * Non-fatal: a storage failure must never block unlocking.
 */
export async function rememberCredential(path: string, password: string): Promise<void> {
  if (!isTauriRuntime()) return;
  if (!get(appSettings).security.rememberPassword) return;
  try {
    await invoke("remember_credential", { path, password });
  } catch {
    // best-effort only
  }
}

/** Lock after a completed password copy only in its original visible lifetime.
 * Keep the nonsecret owner observers until queued lock admission finishes. */
export async function copySensitive(value: string): Promise<void> {
  await copyValue(value, true);
}

/** Entry copies share visible-lifetime guards. RPC pairing copies deliberately
 * stay on copyText and never move the main window. */
export async function copyValue(value: string, sensitive: boolean): Promise<void> {
  const locking = sensitive && get(appSettings).security.lockAfterAction;
  const copyAction = () => {
    const general = get(appSettings).general;
    return general.minimizeAfterClipboardCopy
      ? "minimize"
      : general.dropToBackAfterClipboardCopy
        ? "drop"
        : null;
  };
  const capturedAction = copyAction();
  const handoff = isTauriRuntime() && capturedAction !== null;
  if (!locking && !handoff) {
    await copyText(value);
    return;
  }
  const owner = new KeyedViewGuard();
  const syncOwner = () => {
    const id = get(vault.activeId);
    const state = vault.get();
    owner.activate(id && state ? JSON.stringify([id, state.path]) : null);
  };
  const stopActive = vault.activeId.subscribe(syncOwner);
  const stopState = vault.subscribe(syncOwner);
  const view = owner.capture();
  const sessionId = get(vault.activeId);
  const vaultEpoch = sessionId ? vault.getSessionEpoch(sessionId) : undefined;
  const revision = vault.get()?.revision;
  const whenCurrent = () =>
    view !== null &&
    owner.isCurrent(view) &&
    vault.getActiveSessionId() === sessionId &&
    (sessionId ? vault.getSessionEpoch(sessionId) : undefined) === vaultEpoch &&
    vault.get()?.revision === revision &&
    (locking ? get(appSettings).security.lockAfterAction : copyAction() === capturedAction);
  let origin: { token: string; sessionId: string; whenCurrent: () => boolean } | undefined;
  if (handoff && sessionId && typeof crypto.randomUUID === "function") {
    origin = { token: crypto.randomUUID(), sessionId, whenCurrent };
  }
  try {
    await copyText(
      value,
      async (windowToken) => {
        if (!whenCurrent()) return;
        if (locking) {
          return lockVault({
            preserveClipboard: true,
            whenCurrent,
            copyWindowToken: windowToken,
          }).catch((error) => {
            if (closeErrorKind(error) !== "cancelled" && closeErrorKind(error) !== "busy")
              throw error;
          });
        }
        if (windowToken && copyAction() === capturedAction) {
          await invoke("finish_copy_window_action", { token: windowToken }).catch(() => {});
        }
      },
      origin,
      whenCurrent,
    );
  } finally {
    stopActive();
    stopState();
  }
}

let idleTimer: ReturnType<typeof setTimeout> | null = null;
let idleDeadline = 0;
let idleLockAttempt: object | null = null;
let nativeIdleMode = false;
let nativeFallbackDeadline = 0;

function clearIdleTimer(): void {
  if (idleTimer) clearTimeout(idleTimer);
  idleTimer = null;
}

function lockIdleVault(): void {
  clearIdleTimer();
  if (nativeIdleMode) {
    idleDeadline = 0;
    return;
  }
  if (idleLockAttempt) return;
  const attempt = {};
  idleLockAttempt = attempt;
  void lockVaultAutomatically(true).finally(() => {
    // A completed close can publish null and start a new idle lifetime before
    // this promise settles (clipboard clearing runs independently).
    if (idleLockAttempt === attempt) {
      idleLockAttempt = null;
      // Cancellation/failure gets a fresh idle period instead of prompting on
      // every movement. Cleanup sets deadline=0 and must not re-arm on return.
      if (vault.get() && idleDeadline > 0) {
        idleDeadline = 0;
        armIdleLock();
      }
    }
  });
}

/** Check the old period before activity or resume can replace its deadline. */
function checkIdleDeadline(): boolean {
  if (idleLockAttempt) return true;
  if (
    idleDeadline > 0 &&
    Date.now() >= idleDeadline &&
    get(appSettings).security.autoLockMinutes > 0 &&
    vault.get()
  ) {
    lockIdleVault();
    return true;
  }
  return false;
}

/** (Re)arm the idle auto-lock timer from `autoLockMinutes` (0 disables). */
export function armIdleLock(): void {
  clearIdleTimer();
  if (nativeIdleMode) {
    idleDeadline = 0;
    if (!vault.get() || get(appSettings).security.autoLockMinutes <= 0) nativeFallbackDeadline = 0;
    return;
  }
  const minutes = get(appSettings).security.autoLockMinutes;
  const open = !!vault.get();
  if (minutes <= 0 || !open) {
    idleDeadline = 0;
    // Published closure ends this period; a later open needs its own timer.
    if (!open) idleLockAttempt = null;
    return;
  }
  if (checkIdleDeadline()) return;
  idleDeadline = Date.now() + minutes * 60_000;
  idleTimer = setTimeout(() => {
    idleTimer = null;
    lockIdleVault();
  }, minutes * 60_000);
}

/**
 * Activity handler shared by all idle-watch events. Discrete user actions
 * (`pointerdown`/`keydown`) re-arm before expiry: a key press 20 s before
 * the deadline is still real activity. High-frequency events
 * (`mousemove`/`wheel`/`scroll`) only re-arm when less than 15 s of the
 * timeout remain, so the timer is not churned on every fire.
 */
function onActivity(discrete: boolean): void {
  if (checkIdleDeadline()) return;
  if (discrete || Date.now() >= idleDeadline - 15_000) armIdleLock();
}

/** Install user-activity listeners that keep the idle timer fresh. Returns a cleanup. */
export function installAutoLock(): () => void {
  nativeIdleMode = false;
  const nativeIdle = installNativeApplicationIdle(
    (available) => {
      if (available) {
        const remaining =
          idleDeadline > 0
            ? Math.max(0, idleDeadline - Date.now())
            : get(appSettings).security.autoLockMinutes * 60_000;
        nativeFallbackDeadline = performance.now() + remaining;
        nativeIdleMode = true;
        clearIdleTimer();
        idleDeadline = 0;
        return;
      }
      nativeIdleMode = false;
      clearIdleTimer();
      if (!vault.get() || get(appSettings).security.autoLockMinutes <= 0) {
        idleDeadline = 0;
        return;
      }
      // Worker/IPC failure does not grant another complete idle period. This
      // shadow advances only for accepted real activity or explicit topology/policy changes.
      const remaining = Math.max(0, nativeFallbackDeadline - performance.now());
      idleDeadline = Date.now() + remaining;
      if (!checkIdleDeadline()) idleTimer = setTimeout(lockIdleVault, remaining);
    },
    (startedAt) => {
      if (nativeIdleMode)
        nativeFallbackDeadline = startedAt + get(appSettings).security.autoLockMinutes * 60_000;
    },
    () => {
      if (nativeIdleMode)
        nativeFallbackDeadline =
          performance.now() + get(appSettings).security.autoLockMinutes * 60_000;
    },
  );
  const onDiscrete = (event: Event): void => {
    nativeIdle.activity(event);
    if (!nativeIdleMode) onActivity(true);
  };
  const onContinuous = (event: Event): void => {
    nativeIdle.activity(event);
    if (!nativeIdleMode) onActivity(false);
  };
  const onResume = (): void => {
    checkIdleDeadline();
  };
  const onVisibility = (): void => {
    if (document.visibilityState === "visible") onResume();
  };
  window.addEventListener("pointerdown", onDiscrete);
  // Menus and child controls consume navigation before the bubble phase.
  window.addEventListener("keydown", onDiscrete, true);
  window.addEventListener("mousemove", onContinuous);
  window.addEventListener("wheel", onContinuous, { capture: true, passive: true });
  window.addEventListener("scroll", onContinuous, { capture: true, passive: true });
  window.addEventListener("focus", onResume);
  document.addEventListener("visibilitychange", onVisibility);
  armIdleLock();
  // Re-arm an unexpired period when `autoLockMinutes` changes instead of waiting for
  // the next user activity or vault transition. Guard on the actual value so
  // unrelated settings emissions (theme, clipboard, …) do not reset the idle
  // deadline or churn the timer on every write.
  let lastAutoLockMinutes = get(appSettings).security.autoLockMinutes;
  const unsubSettings = appSettings.subscribe((settings) => {
    if (settings.security.autoLockMinutes !== lastAutoLockMinutes) {
      lastAutoLockMinutes = settings.security.autoLockMinutes;
      armIdleLock();
    }
  });
  return () => {
    window.removeEventListener("pointerdown", onDiscrete);
    window.removeEventListener("keydown", onDiscrete, true);
    window.removeEventListener("mousemove", onContinuous);
    window.removeEventListener("wheel", onContinuous, true);
    window.removeEventListener("scroll", onContinuous, true);
    window.removeEventListener("focus", onResume);
    document.removeEventListener("visibilitychange", onVisibility);
    unsubSettings();
    nativeIdle.dispose();
    nativeIdleMode = false;
    nativeFallbackDeadline = 0;
    clearIdleTimer();
    idleDeadline = 0;
  };
}

/** True while the TCATO overlay owns focus. Set synchronously before the
 *  overlay is opened (the blur it causes would otherwise trip the focus-loss
 *  lock) and cleared by the backend's open/close events. */
const tcatoOverlayActivity = new ActivityLeaseGuard();

/** Suppress focus-loss locking while one TCATO open attempt is pending.
 * Releasing this lease never clears an overlay confirmed by another attempt
 * or by the backend open event. */
export function beginTcatoOverlayOpen(): { confirm: () => void; release: () => void } {
  return tcatoOverlayActivity.acquire();
}

export function setTcatoOverlayOpen(open: boolean): void {
  tcatoOverlayActivity.setConfirmed(open);
}

/** True while the app hides its own window for a screen capture (TOTP QR
 *  pick): the hide blurs the window and would otherwise trip the focus-loss
 *  lock in the middle of the capture. */
const screenCaptureActivity = new ActivityLeaseGuard();
const nativeCloseDialogActivity = new ActivityLeaseGuard();

/** Suppress focus-loss locking for one self-hide capture attempt. */
export function beginScreenCapture(): { release: () => void } {
  return screenCaptureActivity.acquire();
}

/**
 * Install the focus-loss lock: when `lockOnFocusLoss` is enabled and a vault
 * is open, losing window focus locks immediately. Returns a cleanup.
 */
export function installFocusLock(): () => void {
  let disposed = false;
  let blurred = false;
  let generation = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const cancelQuery = () => {
    generation++;
    if (timer !== undefined) clearTimeout(timer);
    timer = undefined;
  };
  const protectedActivity = () =>
    isVaultClosePending() ||
    tcatoOverlayActivity.isActive() ||
    screenCaptureActivity.isActive() ||
    nativeCloseDialogActivity.isActive();
  const checkBlur = () => {
    cancelQuery();
    if (disposed || !blurred || protectedActivity()) return;
    if (!get(appSettings).security.lockOnFocusLoss || !vault.get()) return;
    const sessionId = vault.getActiveSessionId();
    if (!isTauriRuntime() || !sessionId) {
      void lockVaultAutomatically();
      return;
    }
    const epoch = vault.getSessionEpoch(sessionId);
    const query = generation;
    const current = () =>
      !disposed &&
      blurred &&
      generation === query &&
      vault.getActiveSessionId() === sessionId &&
      vault.getSessionEpoch(sessionId) === epoch &&
      !!vault.get() &&
      get(appSettings).security.lockOnFocusLoss &&
      !protectedActivity();
    // A stalled IPC cannot grant an unbounded focus-lock exemption.
    timer = setTimeout(() => {
      timer = undefined;
      if (!current()) return;
      generation++;
      void lockVaultAutomatically();
    }, 1000);
    void Promise.all([
      invoke<{ id: string; remainingMs: number } | null>("entry_menu_focus_lease", {
        sessionId,
      }).catch(() => null),
      invoke<{ id: string; remainingMs: number } | null>("autotype_focus_lease", {
        sessionId,
      }).catch(() => null),
      invoke<{ id: string; remainingMs: number } | null>("char_picker_focus_lease").catch(
        () => null,
      ),
    ])
      .then(
        (leases) =>
          leases.find(
            (lease) =>
              lease &&
              typeof lease.id === "string" &&
              lease.id.length > 0 &&
              Number.isFinite(lease.remainingMs) &&
              lease.remainingMs > 0 &&
              lease.remainingMs <= 120_000,
          ) ?? null,
      )
      .then((lease) => {
        if (!current()) return;
        if (timer !== undefined) clearTimeout(timer);
        timer = undefined;
        if (
          lease &&
          typeof lease.id === "string" &&
          lease.id.length > 0 &&
          Number.isFinite(lease.remainingMs) &&
          lease.remainingMs > 0 &&
          lease.remainingMs <= 120_000
        ) {
          // Revalidate native foreground while main stays blurred: switching
          // from the captured target to another app need not emit a new blur.
          timer = setTimeout(checkBlur, Math.min(lease.remainingMs, 250));
        } else {
          void lockVaultAutomatically();
        }
      });
  };
  const onBlur = () => {
    blurred = true;
    checkBlur();
  };
  const onFocus = () => {
    blurred = false;
    cancelQuery();
  };
  window.addEventListener("blur", onBlur);
  window.addEventListener("focus", onFocus);
  // Keep the promises: if the cleanup runs before listen() resolves, the
  // then-callback still unregisters, closing the unmount race.
  let stopOpen: Promise<UnlistenFn> | undefined;
  let stopClose: Promise<UnlistenFn> | undefined;
  let stopCloseDialog: Promise<UnlistenFn> | undefined;
  let stopEntryMenu: Promise<UnlistenFn> | undefined;
  let stopAutoType: Promise<UnlistenFn> | undefined;
  if (isTauriRuntime()) {
    stopOpen = listen("tcato-overlay-open", () => {
      setTcatoOverlayOpen(true);
    });
    stopClose = listen("tcato-overlay-close", () => {
      setTcatoOverlayOpen(false);
    });
    stopCloseDialog = listen<boolean>("vault-close-dialog", (event) => {
      nativeCloseDialogActivity.setConfirmed(event.payload);
    });
    stopAutoType = listen<{ id: string; active: boolean }>("autotype-focus-lease", () => {
      // Events invalidate stale replies; only the native query grants a lease.
      checkBlur();
    });
    stopEntryMenu = listen<{ id: string; active: boolean }>("entry-menu-focus-lease", () => {
      // Both start and release invalidate an older in-flight reply. Events are
      // hints; only the native query can admit a bounded, owner-scoped lease.
      checkBlur();
    });
  }
  const stopActive = vault.activeId.subscribe(() => {
    if (blurred) checkBlur();
  });
  return () => {
    disposed = true;
    cancelQuery();
    window.removeEventListener("blur", onBlur);
    window.removeEventListener("focus", onFocus);
    stopActive();
    void stopOpen?.then((fn) => fn());
    void stopClose?.then((fn) => fn());
    void stopCloseDialog?.then((fn) => fn());
    void stopEntryMenu?.then((fn) => fn());
    void stopAutoType?.then((fn) => fn());
    nativeCloseDialogActivity.setConfirmed(false);
  };
}
