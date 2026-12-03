# Shared Select navigation238 (bounded acceptance231–239)

The shared listbox adds bounded visible-label prefix navigation, using the
existing menu convention: NFC/locale-lowercase matching,750ms continuation,
128 UTF-16 units and repeated-character cycling. Only unmodified printable
characters in an open list participate; IME, Ctrl/Alt/Meta, whitespace/control
input and previously handled events keep their own ownership. A miss stays
list-owned, without dispatching page shortcuts. Highlighting never applies a
setting; Enter/Space or an explicit pointer selection does.

Arrow keys, Home/End, initial selected-row focus and prefix matches reveal the
highlight within the portal's own scrollTop, without scrolling the owning
modal/settings panel. Each existing28px option keeps its height in long lists
instead of shrinking into the capped popover. CSS adds only flex-shrink0 to
the owning option; existing chrome, palette tokens, widths and reduced-motion
rules remain. No extra controls, translated labels or settings are introduced.

Opening retains a request generation and captured focus. A pending frame cannot
steal focus after close/reopen, disposal, disablement or focus transfer. The
trigger routes list keys before the frame lands. Disabled or stale option
callbacks refuse publication; pointer selection verifies the expected value
still belongs to the current index. Tab/Escape restore a live enabled trigger,
and plain list navigation cannot bubble into application shortcuts.

Bounded batch231–239 acceptance on2026-12-03 is recorded in
GROUP-AUTOTYPE-231-239-VERIFICATION.md. The sole full gate retains its original
RED result; all29 canonical stages now have composed PASS evidence, including
only affected/unexecuted continuation, actual compiled component rendering and
bounded complete-method official comparison. Native WebView/IME/real input and
full client parity remain open. No broad TODO has been checked.
