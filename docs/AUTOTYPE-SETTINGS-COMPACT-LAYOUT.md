# Auto-Type settings compact layout (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original preparation history; use that report for
executed layout results and remaining native WebView/platform boundaries.

The abort-window editor previously placed its complete syntax note and both
actions in one non-wrapping shared `setting-row`. The note did not receive the
shrinking heading rules, while the shared action Buttons retain their natural
single-line widths. Long English help or larger configured fonts could therefore
consume the available card width before the actions. This is a source finding;
it has not yet been reproduced in a rendered application for this unit.

The panel now owns a wrapping footer and a separate wrapping action group.
The note has a 200px preferred basis, can shrink below that width and can break
long words. Complete actions move to a following right-aligned row when needed;
the action group can also wrap without shrinking Button contents. Existing
6px action gaps, 12px row gaps and 8px note spacing are reused. The shared
26px action Button, TextField, card chrome, typography, theme colors and main
settings scroll remain their existing owners. No child control internals,
global stylesheet, theme token, native command or saved setting changes.

`showHeader=true` already displays the complete Auto-Type description in its
header, so the repeated footer description is omitted only in that mode.
The composed `SettingsDialog` uses `showHeader=false` and its own description
is the generic Integrations text; it therefore retains the original Auto-Type
footer explanation. The auto-save note remains present in both modes. Setting
order, labels, disabled conditions, event bindings and feedback placement stay
the same.

Static source preservation is reviewed against Main
480944cb16085da26df84a38d6d106eece4cd3ef:

- Original complete component: 6569 bytes, SHA-256
  `0cbd3b04eb8ce5e30c6f4c384a506ffccd445c25620c7be6c3391e72ae77c589`.
- Entire script including its tags: 3780 bytes, SHA-256
  `ba003cfd7b07b845b68e0c76d3202ba2b5e7368ed835c84450c554145fd777e1`;
  retained byte for byte.
- Removing the complete footer wrapper/style additions and reversing the one
  description guard restores the entire original component bytes exactly.
- Both complete Button elements retain all attributes/content apart from
  indentation. All remaining original markup is preserved by the whole-file
  inverse. The three scoped selectors add only layout declarations and no
  color, font, theme variable, control surface or shared primitive rule.

The approved Clipboard reference's `setting-actions-row` wraps complete
nonshrinking actions. SecPivot's shared Button already owns equivalent action
chrome, so this panel adds only layout wrappers. Existing matching/safety
fixtures read the unchanged full script; they are not modified or executed by
the layout agent.

The documentation currency gate requires matching current facts in
`references/settings-panels.md` and `references/css-theming.md` when this unit
is integrated. Shared references and TODO belong to Root and are deliberately
outside this two-file ownership. Root updates them at integration; the focused
source/doc commit remains outside the frozen G4 URL verification composition.

The sole verifier must accept this source with the next assembled feature batch:
standalone and parent-composed panels, Chinese/English, light/dark/custom and
both liquid themes, desktop/320px and the reduced content width above the 720px
sidebar breakpoint, larger configured fonts, short-window scrolling, Tab/Enter
activation, disabled/busy/error/retry states and preservation of the composed
description. Source inspection does not establish final geometry, keyboard
focus visibility, native WebView or actual persistence. No tests, compiler,
formatter, build or product UI are executed by this layout agent; no broad TODO
is closed.
