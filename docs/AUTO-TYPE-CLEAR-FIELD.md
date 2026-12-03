# Auto-Type clear field235 (bounded acceptance231–239)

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

Bounded batch231–239 acceptance on2026-12-03 is recorded in
GROUP-AUTOTYPE-231-239-VERIFICATION.md. The sole full gate retains its original
RED result; all29 canonical stages now have composed PASS evidence, including
only affected/unexecuted continuation, actual compiled component rendering and
bounded complete-method official comparison. Native WebView/IME/real input and
full client parity remain open. No broad TODO has been checked.
