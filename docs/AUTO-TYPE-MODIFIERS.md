# Auto-Type modifiers227–228 (development, unverified)

The shared native planner recognizes `^` (Ctrl), `%` (Alt), `+` (Shift),
combined prefixes, nested parentheses, `~` (Enter), and bounded single-character
commands such as `{a}` and `{a 3}`. A prefix affects the following atom;
`^(ab)` retains Ctrl for both characters, while `^ab` retains it only for `a`.
An explicit repeated key such as `^{TAB 3}` retains Ctrl for its repetitions.
Parent scopes are inherited and closing a group clears its parent's pending
prefix, following the pinned official SendInputEx parser. Dangling prefixes,
unbalanced groups and pending prefixes at group close are explicitly refused.
These refusal rules are stricter than some official malformed-input behavior.

Validation and interactive replay now use the same complete planner in
`platform/autotype/syntax.rs`. Character selection no longer splits the source
into independent parsers: enclosing modifier groups survive across a picker.
An ungrouped prefix applies to the first selected scalar, then restores the
surrounding scope. Empty fields and selections do not carry a pending prefix
into a later source atom. The original down-conversion output remains bounded;
its ungrouped prefix applies to the first generated key event.

The terminal value compiler escapes braces using the official `{{}` / `{}}`
spellings and escapes `^+%~()` as single-character literal commands. Returned
fields, references, transforms and OTP values cannot introduce modifier syntax.
Literal escapes neither call the resolver nor consume the configured placeholder
budget on subsequent validation/HOTP passes. Picker source text still expands
its existing read-only value placeholders once; raw modifier/group characters
in that source remain literal. Keys, nested pickers and deferred HOTP in picker
sources retain their rejection policy. Source doubled braces remain accepted;
`{{}` now has its official meaning of one literal opening brace.

Bounds remain256KiB source/output text,1024 configured placeholders,4096 repeats
per command and16384 special keys. New bounds are64 nested groups,65536 token
events and2048 plan steps. Direct token replay repeats the text/event/key bounds
and rejects NUL before constructing a native input device.

`platform/autotype/input.rs` owns only modifiers pressed by this replay. Desired
state changes release obsolete owned keys; a new modifier is pressed only at
an actual nonempty text/key input. Ownership is recorded before the sender call,
so error or unwinding cleanup can attempt release even after a partial press.
Drop attempts each owned release independently without depending on a still
valid source, focus or layout. Existing per-scalar/key pacing, cancellation,
source, focus and layout checks remain in the replay path.

Windows modified text is mapped completely before input using the captured
destination layout's VkKeyScanExW. Only the low-byte virtual key is sent, with
the mapping's required Shift/Ctrl/Alt bits added to the requested modifiers.
This avoids the locked Enigo Unicode-key fallback. Unmappable/non-BMP characters,
unknown shift flags, unavailable target layouts and already pressed modifiers
are refused. The same captured target layout is rechecked before each input.
Ordinary text retains the existing Unicode text path. Other platforms retain
named-key combinations but explicitly refuse modified text until an equivalent
mapping adapter exists; complete platform parity is not claimed.

The replay coordinator adds an input permit held until keyboard cleanup ends.
Ordinary replay/Windows TCATO input may share it, subject to existing admission
policy. A stream containing modifiers requires exclusive input ownership.
Cancellation never resets a live input owner, so a newer stream cannot enter
while an older stream is still releasing its keys. TCATO continues to send
terminal WM_CHAR text; it does not interpret modifier syntax.

This is development evidence only. Root performed source and Git review; all
product checks, format, build, complete fixtures, official vectors and rendered
acceptance belong to the next combined verifier batch. Required cases include
scope nesting/prefix reset, terminal symbol passwords, picker scope/empty and
down conversion, malformed/bounded input, all eight masks, failed/partial
press/release and unwinding, gate cancellation/overlap, captured-layout changes,
platform refusal and existing timing/source/HOTP regression paths. No OS input,
real vault, provider or shared clipboard has been exercised. Native WebView/IME,
physical input races, OS release failures, full SprEngine and platform parity
remain open; a later failure still does not roll back an already consumed HOTP.
