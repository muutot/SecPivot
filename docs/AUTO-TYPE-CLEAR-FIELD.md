# Auto-Type clear field235 (development, unverified)

The native planner accepts the case-insensitive configured token `{CLEARFIELD}`.
It plans the same fixed sequence as the pinned official KeePass SprEngine:
`{HOME}+({END}){BKSP}{DELAY 50}`. Home moves to the field start, Shift+End selects
to its end, Backspace removes the selection, then a one-shot50ms delay follows.
The pinned source is KeePass/Util/Spr/SprEngine.cs:231–236 in the existing
`xml-official-source/KeePass2.x-VS2022` verification archive. The official comment
chooses Backspace to avoid introducing a Ctrl+Alt+Delete combination.

The fixed expansion runs inside the existing complete planner, so pending
prefixes and enclosing groups have the same effect as writing that sequence
explicitly. Its Home, End, Backspace and Delay consume four configured-placeholder
slots; the three keys, modifier events and temporary group use existing budgets.
It preserves subsequent pacing, source/focus/layout/cancellation guards and
owned modifier cleanup. Unsupported parameters and repetition spellings remain
unknown tokens. No general macro registry, new token, configuration or IPC shape
is introduced. Pure validation and interactive picking share this planning path.

The value compiler passes this exact configured command to the planner without
calling the field resolver. Returned entry fields, REF/transform results and OTP
remain terminal escaped text: a field containing `{CLEARFIELD}` cannot clear a
destination. A picker source refuses this command rather than executing it or
resolving it as a field; an escaped literal spelling stays literal. Comments are
removed before preparation, so a command inside a comment has no effect.

This development unit has static source/Git review only. The sole verifier will
cover it in the next combined batch after210–230, including all eight outer
masks, nested/pending scopes, exact canonical-token equality, mixed-case syntax,
parameter refusal, source/REF/transform terminal handling, picker source refusal,
placeholder/key/group limits, pacing and HOTP validation-before-consumption.
Actual native input/IME/WebView and full official client parity remain open; no
broad TODO is checked.
