# Settings compact control containment

## Direct source findings

At a 320px settings viewport, the existing 18px scroll padding and 13px card
padding/border leave about 256px inside a full-width card. The database
generator profile row placed name, length and three actions in a flex row
without wrapping. English `Set as default`, `Edit` and `Delete` plus the length
label and gaps could consume that width before the name received any space;
shrinking actions could also wrap labels inside fixed 26px buttons.

Explicit keyboard binding cards inherited the shared non-wrapping toggle row.
Their binding group refused to shrink. A complete chord such as
`Ctrl+Alt+Shift+Meta+ArrowDown`, its chip padding and the 30px add button could
consume almost the entire card width before the heading/icon and 12px gap.
The chip also had a fixed 30px height with no long-text width bound.

These are source findings, not observed browser failures. The existing
`settings-scroll` already owns vertical overflow and has `min-height: 0`;
there is no direct reason to add another short-window scroller or height cap.

## Scoped correction

Generator profile metadata/actions can now wrap in their original DOM order.
The name has a 120px preferred flex basis while keeping its existing ellipsis.
Action buttons keep their content width; the profile editor footer also wraps
complete buttons when needed. Existing 26px button chrome, 8px gaps, colors,
default marker, row separators and handlers remain unchanged.

Only the keyboard panel's explicit cards wrap. Their headings have a 180px
preferred basis, and binding groups can shrink to the available card width.
Chips are bounded by that width, retain a 30px minimum height and allow a very
long chord to wrap instead of overflowing. Add buttons keep their existing
30px size. Floating removal controls stay outside the chip text without an
overflow-clipping container. Ordinary bindings retain their one-line compact
appearance when space permits.

No script, markup, locale, settings value, event handler, persistence/security
behavior, shared primitive or shared CSS file changes. The two panels reuse their
current semantic tokens, font rules and control colors. Root owns the shared
CSS/settings/maintenance reference currency updates during integration.

## Unified acceptance scenarios

The sole verifier should use the complete real SettingsDialog with database
and keyboard panels, plus standalone panels with both `showHeader` values:

| Case                | Width / height | Source fixture and expected observation                                                                                                         |
| ------------------- | -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Ordinary profile    | 1280 / 720     | Short and long synthetic profile names; metadata/actions stay compact when space permits.                                                       |
| Narrow profile      | 320 / 360      | English/Chinese and 20px standard font; full action labels remain reachable, names retain space and the draft footer wraps.                     |
| Desktop sidebar     | 721 / 360      | Actual settings sidebar reduces panel width; wrapping follows the available card width rather than only a viewport breakpoint.                  |
| Long keyboard chord | 320 / 360      | `Ctrl+Alt+Shift+Meta+ArrowDown`; heading and full chord remain contained, Add/Remove are reachable.                                             |
| Recording / unbound | 320 / 240      | Both locales; recording, cancel, remove and new binding controls remain visible through the existing vertical scroller.                         |
| Interaction         | 320 / 360      | Add/edit/default/delete/cancel/save a synthetic profile; record/remove/cancel a synthetic keyboard binding through the unchanged real handlers. |

Run these across dark, light and custom themes. Inspect containment, keyboard
focus, full labels and footer reachability; no screenshot proves native
hotkey execution or real vault behavior.

This independent work starts at Main
`10da1121541a97448f29088047ecc4227d806728`. Only source/Git review and whitespace
diff checks are performed here. Tests, compiler/parser, formatter, build,
native and actual UI execution are deferred to the next latest-Main batch.
No existing test body/oracle or TODO completion is changed.
