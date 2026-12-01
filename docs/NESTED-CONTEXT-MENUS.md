# Nested context menus147/149/156 (development, unverified)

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
and depth limits. Deferred focus additionally requires the same current item
and exact path after the tick. This protects the event interval before the
pre-update effect and DOM replacement, as well as in-place path changes at
activation. Callers should still replace source arrays to retire displayed
expanded paths; arbitrary nested mutation is not a new live-topology contract.

## Surface and theme ownership

Every level reuses the existing viewport-fixed flip/clamp/resize/scroll action,
MenuItem chrome, semantic surface/border/scrollbar tokens and liquidGlass action.
Scrolling moves into a child content wrapper. As in ViewportMenuShell, backdrop
optics move onto a pointer-inert decorative pseudo-element, so a filtered
scroll container cannot become the containing block for its fixed descendants.
Padding, width/height bounds, viewport margin and layer values retain the
existing contract; no new palette, theme token, font or row primitive is added.

## Pending combined evidence

The sole batch verifier owns actual component mounting with three or more
levels, keyboard/Space/Enter, pointer branch changes, disabled/depth refusal,
source reordering and delayed focus cancellation. Before/after-update source
replacements, same-ID new objects, disabled ancestors, in-place reordered paths
and late pointer/click/key focus must also be exercised. Exercise deep leaf
action and checkable state, one-layer Escape/Left, Tab and outside focus/activation,
long list/labels, scrolling/resizing/clamping and all existing two-level menus.
Light/dark/custom and liquid modes at1280/320px must confirm containment,
focus visibility, reachable rows and no ResizeObserver feedback loop. No
native WebView or platform behavior is inferred from renderer previews.
Root performs development/static review only; no product/format checks run.
No TODO is checked from this development commit.
