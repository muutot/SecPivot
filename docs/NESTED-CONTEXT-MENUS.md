# Nested context menus147/149 (verified);156 development pending

ContextMenu now renders its children recursively through one shared MenuItem
snippet, with one expanded index path. Each level retains the existing labels,
checked/destructive/disabled state and icons. Parent clicks toggle their own
child level; only leaves dispatch. At the eighth row depth, further child
parents are disabled instead of dispatching an incomplete parent action.
Optional separatorBefore renders a noninteractive separator before any row
except the first at its level. It never enters keyboard row selection or
dispatch, and uses the existing4px compact spacing and semantic border token.

Each open menu remains a descendant of the original ViewportMenuShell, so the
existing capture keyboard handler, outside-click/focus boundaries, Tab behavior
and invocation-focus restoration remain the owner. Up/Down/Home/End scope to
the nearest menu and skip disabled rows. Right/Enter/Space enter enabled child
rows. Left/Escape close one child level and return focus to its owner; an
expanded parent with focus first closes its own child. Root Escape then closes
the whole surface. Deferred child focus checks exact source array, connection,
expanded path identity and the original parent focus before acting.

Pointer entry preserves a currently open descendant branch when entering its
ancestor. Changing branches transfers any focus in the removed descendants to
the enabled sibling, or its previous owner when hovering a disabled sibling.
Source-array replacement uses a pre-update effect to return focus to the top
owner before the old rows leave the DOM, or a surviving enabled root row when
that owner is disabled/removed (the root itself when no row survives). It then
clears the old path; numeric positions cannot open a reordered profile's previous
branch. Keyed row movement can drop that successfully transferred focus to BODY.
A post-update tick restores the same connected, enabled root target only while
the exact source array and retired path identity remain current and focus is
still on BODY. Close/dispatch, another source or branch, unmount and focus moved
elsewhere defeat that recovery; it never reopens the retired branch. The original
pre-update ownership transfer and delayed-child-focus guards remain in place.
Instance-scoped IDs use index paths
only for rendered ARIA
ownership. Leaf action identity remains the caller's exact action ID.

The156 overlay also re-admits every captured click/hover against the current
item object at its full bounded path. Missing/reordered/replaced items and
disabled ancestors cannot use a still-connected old row. Keyboard anchors
must match the current source item ID; parent entry rechecks current disabled
and depth limits. Deferred focus additionally requires the same current item,
exact path and enabled source parent/button after the tick. This protects the
event interval before the pre-update effect and DOM replacement, as well as in-place path changes at
activation. Callers should still replace source arrays to retire displayed
expanded paths; arbitrary nested mutation is not a new live-topology contract.

A static 156 follow-up found that deferred entry rechecked item/path identity
but omitted the disabled checks performed at initial entry. `itemAt` rejects
disabled ancestors, while its terminal item can become disabled without changing
identity/path. The callback now rejects either `latest.item.disabled` or
`button.disabled` before selecting a child. ArrowRight/Enter/Space and scoped Alt
activation share this helper. The existing source/path/focus cancellation and
keyed-root recovery remain unchanged. This is static repair evidence; affected
mounted-component and native WebView checks remain delegated and pending.

## Surface and theme ownership

Every level reuses the existing viewport-fixed flip/clamp/resize/scroll action,
MenuItem chrome, semantic surface/border/scrollbar tokens and liquidGlass action.
Scrolling moves into a child content wrapper. As in ViewportMenuShell, backdrop
optics move onto a pointer-inert decorative pseudo-element, so a filtered
scroll container cannot become the containing block for its fixed descendants.
Padding, width/height bounds, viewport margin and layer values retain the
existing contract; no new palette, theme token, font or row primitive is added.

## Bounded combined evidence

Forty actual-component scenes cover five themes/two locales/1280-320px/native-
browser seams, three levels/four exact leaves/separator/depth8 refusal, keyboard/
Space/Enter/pointer/Left/Escape/Tab/outside focus, long scroll and resize/clamp.
Actual keyed source reorder first stranded focus on BODY. Repair7c2623d2 retains
pre-update transfer and conditionally restores the surviving connected/enabled
root target after tick. Final scenes cover reorder/disabled/missing/all-missing
sources and close/branch/source/unmount/external-focus cancellation.
The first16 successful cases and remaining24 continuation cases share exact
component/dependency bytes; initial red receipts remain intact. Narrow PNGs
confirm compact wrapping/focus without reported ResizeObserver loops. See
SEARCH-MENU-REGEX-VERIFICATION.md. Native WebView/platform/full accessibility/
IME remain open; no broad TODO is checked.

The156 path re-admission overlay above remains unverified. The next batch
adds same-ID new objects, disabled ancestors, in-place reordered paths and
late pointer/click/key focus controls.
