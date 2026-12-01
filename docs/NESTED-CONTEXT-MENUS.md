# Nested context menus147/149 (development, unverified)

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
owner before the old rows leave the DOM, or the root's first enabled row when
that owner is disabled. It then clears the old path; numeric positions cannot
open a reordered profile's previous branch. Instance-scoped IDs use index paths
only for rendered ARIA
ownership. Leaf action identity remains the caller's exact action ID.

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
source reordering and delayed focus cancellation. Exercise deep leaf action
and checkable state, one-layer Escape/Left, Tab and outside focus/activation,
long list/labels, scrolling/resizing/clamping and all existing two-level menus.
Light/dark/custom and liquid modes at1280/320px must confirm containment,
focus visibility, reachable rows and no ResizeObserver feedback loop. No
native WebView or platform behavior is inferred from renderer previews.
Root performs development/static review only; no product/format checks run.
No TODO is checked from this development commit.
