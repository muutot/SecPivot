# Auto-Type special keys

Development217 extends the literal key parser to the complete fixed key-name
catalog in the pinned official `KeePass/Util/SendInputExt/SiCodes.cs`, including
the editor's `EditAutoTypeItemForm.InitPlaceholdersBox` catalog. It retains the
existing PAGEUP/PAGEDOWN spelling alongside official PGUP/PGDN, and accepts
BACKSPACE/BKSP/BS, DELETE/DEL, INSERT/INS and ESC/ESCAPE aliases. WIN and LWIN
refer to the same left key. F1–F24 and CLEAR additionally cover names beyond the
official editor's shorter F1–F16 list. Development223 subsequently adds bounded
fixed-key repetition, documented in AUTO-TYPE-KEY-REPETITIONS.md. Unknown names
and modifier syntax retain their existing behavior; these changes do not
introduce VKEY or general OS commands.

Windows maps the key enum to the locked enigo0.6.1 variants. BREAK maps Cancel,
not Pause; PRTSC maps PrintScr, not Print; SCROLLLOCK maps Scroll. Left/right
Windows keys preserve their side, and APPS maps the application-menu key.
Linux/other Unix except macOS map corresponding enigo keys; right Windows uses
X11 Super_R `0xffec` and APPS uses Menu `0xff67` via Key::Other. The installed
xkeysym0.2.1 constants and enigo Key::Other-to-Keysym conversion are the direct
mapping evidence.

macOS lacks the locked dependency's Insert, Cancel, Clear, Numlock, PrintScr,
ScrollLock and F21–F24 variants, and does not substitute Command for Windows or
Menu keys. These names fail with the static AUTOTYPE_KEY_UNSUPPORTED category.
The pure parser checks this platform support while planning the complete
sequence. Replay independently checks all supplied key tokens before creating
Enigo or sending earlier text. Existing caller, revision, focus, pacing and
layout guards still surround input. Editing a configuration is independent of
execution and may retain platform-specific text.

This is implementation and static mapping evidence. Combined parser, complete
replay and selector-platform acceptance is delegated to the sole verifier.
No user input, native keyboard side effects, OS focus/lock/screenshot behavior
or cross-platform runtime parity has been exercised by the primary agent.
