# Group properties layout (bounded composite acceptance)

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Actual five-theme/two-locale/1280/320 scenes,32/33/4096 CustomData and320x240 boundary scenes pass. This frozen layout uses whole-modal scrolling;213 independent-body scrolling is excluded.

Development descriptions below are historical implementation notes; pending-verifier statements describe the original pre-acceptance state.

GroupPropertiesDialog previously placed each field label and its control in
the shared settings-row two-equal-column grid. This divided the available
width even for long tag labels, multiline notes, three-state choices and the
local date/time input. The generic settings-label top margin also separated
labels from their controls inconsistently when rows or choices wrapped.

The property editor now uses a component-owned field layout. Notes, tags,
search participation, Auto-Type state, sequence source and sequence text each
occupy the full available width. Name, icon, expiry mode and UUID retain a
compact one-to-two label/control arrangement on wider windows, with labels
aligned to the first control line. At the existing 480px breakpoint those
rows stack, so narrow date fields and radio groups have the full content width.
All grid tracks use minmax(0, ...) and their wrappers use min-width: 0. Long
literal icon metadata and localized labels can wrap anywhere in the body.

The editor uses the existing large ModalShell size. Its existing viewport
constraint continues to determine narrow width; widening the desktop form
does not replace the stacked narrow layout. The body uses existing 10px field
gaps and 6px label/control and note gaps. Notes remain beside their owning
field, and the local wrappers reset their inherited outer margins. No field,
explanation or error message is removed.

TextField, RadioGroup, Button, settings-label and settings-note retain shared
control chrome, theme variables, typography and focus styles. Local CSS owns
only the field grid, wrapping, spacing and label alignment; it does not target
the internals of a child component or introduce a token, font, palette, new
control size or modal surface. Shared settings-row remains; the213 shared
ModalShell continuation below updates scroll ownership for all callers.

The initial offer, draft construction, tab retention, patch validation, saving,
source ownership, preview requests, nested icon picker identity and guarded
Apply/Cancel/Escape behavior are unchanged. This layout adds no persistence or
native command. Custom data is a separate contract/UI continuation.

The213 shared ModalShell continuation makes normal long content scroll inside
its marked body, preserving the header and canonical actions' natural height.
The existing outer scroll remains a fallback when chrome/minimum body/actions
cannot fit in a very short window. This editor retains its canonical actions
snippet; no separate footer is added. The sole verifier must confirm ordinary
body scrolling, short-window fallback and Tab reachability on assembled sources;
see MODAL-SHELL-LAYOUT.md. The readonly211 mode and UUID212 views share this body.

Only source review and git diff --check were performed here; no product check,
build, formatter or rendered verification was run. The designated batch verifier
owns acceptance on the final assembled source, including:

- General and Auto-Type in both languages and all five themes, at 1280px and
  320px widths, including enlarged configured UI text.
- Long name/tags/notes/UUID/custom-icon metadata, inherited sequence and errors;
  label association, full-width fields and horizontal containment.
- Tall notes and short viewports; wheel/keyboard scrolling and reachable footer
  actions without losing the modal Tab trap.
- Section switching after edits, combined save/no-op, busy disabling and lazy
  icon previews; nested icon Apply/Cancel/Escape and outer cancellation.

No broad TODO is checked from this development change. Native WebView and
platform rendering remain separate evidence.
