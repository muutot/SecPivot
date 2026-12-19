# Modal body scrolling (development, unverified)

Scrollable ModalShell callers previously scrolled their whole surface. Long
property forms, icon grids and editor content could move the title and actions
outside the visible area. The shared body now owns ordinary content scrolling;
the header and canonical wrapping footer retain their natural height.

The existing viewport maximum, size variants, surface, header spacing, action
spacing and complete action source order remain. The body uses flex: 0 1 auto,
so short content does not stretch a dialog to its maximum height. Eight-pixel
padding and matching negative margins preserve the caller's content coordinates
while reserving room for shared normal and forced-colors focus outlines. The
scrollbar uses the existing thin style and --scrollbar-color token. No palette,
theme variable, typography, child-control styling or surface is introduced.

The body retains a 46px minimum: one existing 30px control plus the existing
eight-pixel reveal space at each end. This prevents a long title or many wrapped
footer actions from reducing the content viewport to zero. It may make a
scrollable dialog containing only one short loading or message line slightly
taller. The outer surface keeps overflow: auto as a fallback when its header,
minimum body and complete footer cannot fit together. In that case users can
scroll or Tab through the outer surface to reach every region; the header and
footer cannot both remain visible in an arbitrarily short viewport. Body scroll
chaining is retained so wheel navigation can reach this outer fallback.

Only a scrollable body carries data-modal-scroll-region. The outer
modal-shell--scrollable class remains the viewport/fallback modifier and is no
longer the ordinary content-scroll target. EntryIconDialog's guarded keyboard
reveal now locates the closest [data-modal-scroll-region] in the assembled
change, retaining its request/busy/connected/source-focus/success guards and
eight-pixel client-border-aware reveal bounds. This is a coordinated Root-owned
change. Static repository search found no other direct consumer of the former
scroll-ancestor class. Existing editor/history tab scrollIntoView calls and
bounded attachment/character grids retain their own scrolling behavior.

Non-scrollable callers retain their prior layout, including the report size's
existing height limit and its caller-owned bounded list. Body scrolling adds no
Tab stop or keyboard handler. Initial/return focus, enabled/rendered Tab wrap,
Escape-stack ownership, caller busy guards and portaled Select menus retain
their current implementations. Nested icon and settings dialogs keep distinct
body scroll regions; a nearest-ancestor lookup selects the owning dialog.

Only source review and git diff --check were performed here. Product checks,
formatting and rendering belong to the sole batch verifier on assembled sources,
including:

- Long group General/Auto-Type/custom-data forms and editor/history tabs at
  desktop and 320px widths, both languages, all five themes and enlarged text;
  title/actions retained during ordinary body wheel and keyboard scrolling.
- Builtin/custom icon Arrow/Home/End reveal above and below the visible body;
  preserve parent/page scroll, modal Tab/Shift+Tab and nested Apply/Cancel/Escape.
- First/last full-width controls, normal/forced-color focus outlines, native Tab
  reveal and no horizontal clipping from the new body scrollbar.
- Short heights, long wrapped titles and all five attachment actions; outer
  fallback must keep content/actions reachable without collapsing the body.
- Short loading/error content, titlebar-only editor actions, independent text
  previews, portaled Select menus and nested data-editor settings.
- Non-scrollable confirmation, Auto-Type pick and report dialogs retain their
  bounded-list and action behavior.

No broad TODO is checked from this development change. Native WebView and
platform rendering remain separate evidence. Group/icon layout notes and the
shared-modal reference document the new body and outer fallback in this same
logical development unit213, queued after the frozen197–209 batch.

## Compact top opt-in

The later entry-editor repair keeps the same visible tab position after finding
that a `-12px` first-row margin extended 4px outside the scrollable body's 8px
focus padding. `ModalShell` accepts an optional `compactTop` prop, default off,
which trims the shell's top inset; the entry editor's compact inset is now
10px, half of the shared 20px surface inset. `EntryEditorDialog` opts in and
uses a `-4px` `.editor-tabs` top margin, so its 10px header-to-tabs gap equals
the 10px compact top inset. Moving 8px from the outer inset into the scrollport
places the tab row and its focus outline fully inside the scrollport; trimming
the inset further moves the header and tab row up together without changing
that 4px scrollport inset. Other dialogs retain the default surface.
See `docs/ENTRY-EDITOR-COMPACT-TOP.md`.
