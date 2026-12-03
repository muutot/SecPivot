# Shared Select navigation238 (development, unverified)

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

Root performed static source/Git review only. Product/format/build and actual
component checks are delegated to the next combined231+ batch. Required coverage
includes long lists, Home/End/arrow/typeahead reveal, Unicode/cycle/deadline/bound
cases, Enter/Space/Tab/Escape, pointer/typeahead reset, empty/disabled/detached
states, stale frame/index callbacks and focus transfer, actual settings/sequence
guides across themes/locales/narrow/short viewports. Native WebView/IME and
complete accessibility/platform acceptance remain open; no broad TODO is checked.
