# Auto-Type sequence editor (development, unverified)

AutoTypeSequenceDialog is a local draft editor built from the canonical large,
scrollable ModalShell, TextField, RadioGroup, portaled Select and Button. It does
not resolve placeholders, read credentials, execute keys or issue IPC. Apply
returns a mode and custom sequence to the parent's draft callback; Cancel
discards the local edits. Parent source/read-only/busy guards and eventual
persistence remain outside this component.

The initial mode, custom sequence and inherited sequence are captured together
with untrack when the dialog mounts. Later loading, suggestion and error updates
do not reset that draft. One main textarea displays the selected mode's text.
Choosing inheritance reveals its captured original sequence; choosing custom
restores the custom draft. Typing or inserting while viewing inheritance starts
an override from the displayed inherited text, without changing the captured
inheritance preview. Apply validates the displayed mode's literal text and
returns the retained custom draft. A valid inherited sequence can therefore
rescue an invalid custom draft; the parent must ignore custom text in inherit
mode, as the agreed mode/sequence contract requires.

One compact RadioGroup selects among insertions, common recipes and existing
sequence suggestions. Only the active panel is rendered. Insertion categories
and their tokens use two Select controls rather than a full grid of commands.
At the existing 480px breakpoint those controls stack into a single column.
Development225 adds a compact parameter/generated-preview row using the same
responsive grid. Raw invalid numeric text only disables insertion; the main
draft's Apply contract remains unchanged. See
AUTO-TYPE-SEQUENCE-PARAMETER-LAYOUT.md for the complete behavior.
Recipes and suggestions show one Select and one complete readonly textarea.
Selection changes preview text only; an explicit Use action replaces the custom
draft. Suggestions are never automatically appended. Menu labels are shortened
at a Unicode scalar boundary, while preview and applied text retain all bytes,
whitespace and original characters.

The component-owned layout uses minmax(0, 1fr), min-width: 0 and existing 10px
section/6px field gaps. Shared controls retain their chrome, fonts and semantic
tokens. RadioGroup choices wrap naturally, action rows wrap whole Buttons and
metadata can wrap anywhere. Textarea rows use the shared multiline size; passing
the compact single-line variant would override its natural height. This layout
adds no theme token, palette, typography, control metric or child-internal CSS.
The shared body handles long content while the canonical footer remains visible
when its natural header/body/footer fit; ModalShell owns its short-height fallback.

A wrapper action locates only the editable textarea and observes native select,
keyup, input and pointerup events. Insertion also rereads its actual
selectionStart/selectionEnd before calling insertAutoTypeSequence. The shared
utility replaces that UTF-16 selection literally, refuses split surrogate pairs,
NUL, invalid UTF-16, invalid ranges and results beyond 65,536 UTF-8 bytes. Empty
text is valid. The editable TextField also has the existing 65,536-unit UTF-16
maxlength as a coarse browser input ceiling; literal validation still owns the
stricter UTF-8 byte limit. The dialog never trims or interprets syntax and does not try to
validate whether a key can execute on the current platform. Invalid operations
show only the translated generic error and leave the draft intact.

After an insertion or explicit replacement, a tick restores editor focus and
the resulting caret only when the same request still owns a connected, enabled
textarea, the component remains live/not busy, the displayed value still matches
and focus still belongs to the invoking control. Later edits, panel/catalog selection
changes, Apply/Cancel and destruction invalidate earlier requests. Native focus
handles ordinary editor reveal; no global scrollIntoView, animation, credential
fetch or extra timer is added. Wrapper listeners are removed on destruction.
All mutation handlers repeat their busy/liveness checks rather than relying
solely on disabled buttons.

Only static source review and git diff --check were performed here. No product
test, check, build, formatter or rendered verification was run. The sole batch
verifier owns acceptance on the final assembled sources, including:

- Entry/group inherited and custom flows, mode round trips, editable inheritance,
  Apply to parent draft and Cancel without persistence; parent source replacement,
  readonly and busy refusals remain effective.
- Actual textarea selection at start/middle/end, replace-selection and repeated
  insertions; all token categories, recipe replacement and exact suggestion text.
- Invalid/split scalar ranges, NUL, invalid UTF-16 and UTF-8 size boundaries;
  generic failure and inheritance recovery without executing any token.
- Loading/suggestion/error updates retain custom edits, selection previews do not
  mutate the draft, and stale suggestion callbacks cannot apply a different value.
- Superseded requests, focus movement, busy state, disconnected textarea and
  destroyed component refuse delayed focus/caret work; keyboard/IME selection,
  Tab/Shift+Tab, nested Escape and portaled Select interactions retain ownership.
- All five themes, both languages, enlarged text and desktop/320px widths;
  single active panel, stacked selectors, complete readonly previews, no horizontal
  clipping and reachable actions at short heights.

No broad TODO is checked from this development component. Native WebView,
platform key execution and complete official sequence behavior remain separate
evidence. Root owns parent/i18n/utility integration and reference currency in
the logical commit; this change owns only the dialog and this layout note.
