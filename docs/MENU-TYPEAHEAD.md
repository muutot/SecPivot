# Menu typeahead150 (development, unverified)

The shared viewport-menu keyboard owner now accepts printable, unmodified
characters as label prefixes at the current menu level. It focuses the first
enabled matching row without dispatching or opening it. Continued typing within
750ms extends the prefix; repeated identical characters cycle matching rows.
Prefix text is capped at128 UTF-16 units and resets on level/navigation changes,
activation, close or disposal. Space/Enter retain native row activation. IME,
control/whitespace characters, Ctrl/Alt/Meta shortcuts and events already handled
by another control keep the existing boundaries. Shift can type uppercase text.
The153–155 overlay separately consumes matching Alt+ASCII mnemonics at the
current menu level; ordinary unmodified prefix navigation remains unchanged.
See MENU-ACCESS-KEYS.md for allocation and activation boundaries.

Matching uses the visible MenuItem label, trimmed at its start, NFC-normalized
and locale-lowercased. A fresh prefix starts after the focused row and wraps;
an extended nonrepeated prefix first considers the current row. Unmatched
printable input leaves focus in place and remains menu-owned. A submenu's rows,
disabled rows and noninteractive separators never enter a parent's candidate
list. This is label-prefix navigation, not automatic Windows access-key labels
or a complete locale/IME/accessibility claim.

The only new state is the transient typed prefix/deadline/menu owner; labels
stay in their existing DOM. No query, setting, action ID, vault fetch, persistence,
logging or new IPC is added. Existing focus/nearest scrolling/Tab/outside and
one-layer Escape ownership remain shared. CSS, fonts, chrome and theme tokens
stay unchanged. Large-profile menus gain navigation without extra controls.

The designated combined verifier must exercise current-level/disabled/separator
filtering, fresh/continued/repeated prefixes,128-unit and timeout boundaries,
Unicode/NFC/case labels, misses, modifier/IME/control refusal, native activation,
level/close/disposal reset and focus scrolling with actual named-profile menus.
Retain existing menu shortcut/list/dialog regressions. Root runs no product
or formatter checks; real Windows/WebView/IME behavior remains unverified.
