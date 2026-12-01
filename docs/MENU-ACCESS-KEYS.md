# Menu access keys153–155 (development, unverified)

`menu-access-keys.ts` assigns the first unused ASCII letter or digit in each
enabled sibling label, in its displayed order. Letter identity is case
insensitive; digits have their own identities. Each menu level gets a new set.
The helper returns a key and UTF-16 offset into the unchanged label, leaving
literal ampersands, Unicode and action IDs intact. Disabled rows consume no
keys. Labels scan at most4096 UTF-16 units and allocation ends after36 keys.
No fallback character is appended when a label has no available character.

The pinned official `KeePass/UI/AccessKeyManagerEx.cs::CreateText` also uses
first-unused ASCII letters/digits; `MainForm_Functions.UpdateFindProfilesMenu`
uses independent managers for profile names and the four Find/Open commands.
The local representation keeps label text separate from mnemonic metadata
instead of inserting WinForms ampersand markers. The scan bound and disabled
row policy are local choices.

ContextMenu allocates a fresh key set for each displayed level, excluding
disabled rows and parents beyond its eight-level limit. MenuItem verifies the
key/offset against its current label before exposing `data-menu-access-key`
and `aria-keyshortcuts` metadata. One character is underlined with ordinary
text markup; the complete label remains its accessible name and visible text.
Fonts, row metrics, wrapping and theme colors inherit the shared template.
No browser-global `accesskey` attribute or ampersand decoding is introduced.
The shared keyboard owner accepts Alt plus that ASCII key at the focused menu
level. A unique match receives focus and enters its submenu through the same
guarded helper as Right/Enter/Space, or clicks its leaf once. Deferred child
focus retains exact source/path/connection/focused-parent guards. Before leaf
activation, synchronous focus changes must leave the same connected enabled row
under the root with focus. Duplicate custom metadata only cycles matching focus;
held-key repeats do not activate. Ctrl/Meta/AltGraph/IME are excluded. A missing
key leaves existing modifier handling intact. Prefix state clears on a match.

Unmodified printable input retains the existing prefix navigation and never
activates a mnemonic. WinForms can activate an open menu's access key without
Alt; this explicit Alt requirement is a local keyboard choice that preserves
the existing typeahead enhancement. This is not complete Windows menu behavior.

No settings, vault data, IPC or dependencies are added. Root runs no product
checks; the designated verifier will compare literal official allocation cases,
duplicates/case/digits/ampersands, Unicode offsets, disabled rows, exhausted
characters, per-level independence and scan limits on the final combination.
Actual profile/action levels, long labels, literal markup/ampersands, current
label changes, depth/disabled guards and all themes/narrow widths need mounted
component coverage, including unchanged full labels and accessibility metadata.
The verifier also owns unique/ambiguous/missing keys, held repeats, modifier/IME
refusal, active-level isolation, submenu first-child focus and delayed-focus
cancellation, one leaf dispatch, synchronous focus transfer, source replacement,
invocation restoration and continued prefix-navigation regressions.
This development does not close broad platform or official-parity TODOs.
