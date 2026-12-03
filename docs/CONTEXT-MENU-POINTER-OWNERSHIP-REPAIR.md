# Context menu pointer ownership repair

## Direct failure evidence

The sole verifier's affected group-batch 245–256 UI continuation on
2026-12-03 retained 15 passing scenes and one failing scene: 320×400,
liquid-dark, zh-CN. The original scene input and assertions remain unchanged.
The failure is in the actual ContextMenu component, rather than its emitter.

Archive:
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/group-batch-245-256-affected-20261203-v1`.

- `group-batch-ui-results-v5/receipt.json` SHA-256:
  `213f8613db3ea119629c366e446f6fa45ac2cc2a0fa80f759a19c997f4f866e3`.
- `ui-v5.log` SHA-256:
  `0068e7e35aad0eaf4c4932f9312c090fc43131aecf54ed2e21ed555610566dc1`.
- Frozen `source/src/lib/components/ContextMenu.svelte` SHA-256:
  `f99d50257f671928beabf20b540162297254b955160e12b9276d56009c230aff`.
- Unchanged `group-batch-ui-inputs-v5/Preview.svelte` SHA-256:
  `9a07a467871aac20614a1731a02587022db055248996a429e0e355d5be487906`.
- Unchanged `group-batch-ui-inputs-v5/index.html` SHA-256:
  `483c43cf23271e58812dca6c97f11d1fbc232022bc2c24ad00f69a7c4ed0d342`.

The retained trace at `cases[0].geometries[-1].diagnostic.trace` records
ArrowRight at 5551.5 and first-profile focus at 5582.2. The required nearest
scroll moved the root menu about 70 pixels, placing a disabled rearrangement
row beneath the stationary pointer at (178,133). Pointerover/pointerenter at
5582.8, with no pointermove, transferred focus to the saved-search parent and
closed its child menu. The subsequent scroll event reported scrollTop 70 at
5583.3. These timestamps identify the archived trace; they are not wall time.

## Minimal repair

Both row event bindings now enter the complete `pointerHover` admission helper.
Mouse and pen hover require pointermove. Layout-generated pointerenter therefore
cannot remove keyboard-focused descendants, including focus reached through
ArrowRight, access keys or typeahead. Real movement within the same row resumes
the existing hover behavior without requiring a second boundary crossing.

The closest submenu anchor must own a pointermove. A child's bubbling move
cannot run an ancestor's hover behavior and retire the deeper branch. Touch
pointerenter keeps its existing admission; touch scrolling does not introduce
hover behavior. No new listeners, timers or operation-mode state are added.

The original complete `hoverItem`, keyboard admission/deferred-focus bodies,
exact item/path/source checks, disabled-ancestor and depth limits remain intact.
Nearest scrolling, viewport positioning, resize/scroll cleanup, menu actions,
focus transfer and the source-replacement effect are unchanged. The component's
style block retains its bytes; no token, metric, palette or markup hierarchy
changes. The primary agent owns matching shared reference integration.

## Verification boundary

`tests/context-menu-late-events.test.mjs` extracts the complete new helper and
retains every original case and assertion. Added deterministic cases cover
stationary mouse/pen entry after actual submenu keyboard admission, movement
within that disabled row, enabled sibling focus transfer, bubbling ownership,
touch entry/scrolling, same-ID source replacement and both markup bindings.
The DOM seam is synthetic; it does not establish actual browser rendering or
native WebView behavior.

The repair agent has not run product tests, type/build checks or formatters.
The sole verifier's affected check now has zero errors/warnings; the21-file
ContextMenu closure passes212 cases, including the six new regressions.
The actual320×400 original-input scene passes with real pointer/deep-bubble
controls. The composed actual-component matrix has16 scenes/50 passing PNGs.
Two separate v8 settings-publication timeouts remain archived; only those
scenes rerun after real flush/tick with controlled late-ACK retirement checks.
Their PASS does not establish the exact closing event in each original trace.
See docs/GROUP-BATCH-245-256-VERIFICATION.md for source hashes and limits.
The sole full gate stays RED and the historical build predates this repair;
the final combined build belongs to the next fixed batch. No broad TODO is checked.
