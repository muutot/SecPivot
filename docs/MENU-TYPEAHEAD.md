# Menu typeahead150 (bounded composite verified)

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

Five added groups execute the actual keyboard owner with visible-label DOM
seams: current-level filtering/cycles, NFC/case/Chinese/emoji,750ms/128-unit
limits, resets and modifier/IME/control/miss boundaries. Forty mounted scenes
exercise typeahead/scrolling in actual profile/recursive menus with activation/
Tab/Escape ownership. Existing shortcuts/list/dialog regressions pass in1096
frontend tests. See SEARCH-MENU-REGEX-VERIFICATION.md. Real Windows/WebView/IME
and automatic access-key assignment remain open.
