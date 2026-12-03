# Group menu long press199 (bounded composite acceptance)

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Actual tracker/component functions cover primary/mouse, tap/move/cancel/leave/destroy and captured-source guards; headless Page covers a normal primary-touch hold. Real OS/WebView input remains open.

Development descriptions below are historical implementation notes; pending-verifier statements describe the original pre-acceptance state.

The All entries row and every ordinary group row now reuse the existing
createLongPressTracker defaults: a500ms non-mouse hold opens that row's context
menu, and movement beyond12px cancels it. Only the primary left-button gesture
arms a row. Mouse pointerdown invalidates old click suppression without arming a
timer. Pointer up/cancel/leave and component destruction cancel pending work.
No timer is added to the native input system or application configuration.

Each gesture captures the exact raw root/group source, permission or session
identity, active-menu owner and row element. Replacement, permission change,
menu takeover, group rename or a disconnected row refuses a delayed callback.
Parent session-epoch remounts destroy the old tracker. The root's read-only row
does not arm an icon action; ordinary readonly menus retain disabled mutation
rows. Opening a menu changes only navigation/selection until an explicit action.

The tracker consumes the trailing click of a fired long press once, preventing
that click from changing selection or toggling a chevron after a menu opens.
Ordinary taps retain existing selection and chevron behavior. No pointer event
is cancelled merely to block scrolling, and movement uses the shared tolerance.
Native contextmenu cancels the pending timer. Zero-coordinate native events
retain an already-open menu's point or fall back to the row rectangle, avoiding
a jump to the viewport corner. Keyboard opening retains its row anchor.

Theme gate: existing row, ContextMenu/MenuItem and viewport placement are reused;
no CSS/token/glyph/dimension or menu item is added. Root reviewed current tracker,
row handlers and Git sources only. Sole-verifier evidence is queued after the
frozen183–196 batch for tap/hold/movement/release/cancel/leave, trailing-click
consumption, mouse/primary guards, source/permission/takeover/destruction,
native-zero coordinates, keyboard and actual theme/locale/320px scenes.
Android/native WebView input remains unverified; no broad TODO is checked.
