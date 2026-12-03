# Auto-Type key repetitions (development223, unverified)

The pure planner recognizes `{KEY N}` for every fixed special-key name and
alias from development217. Names are case insensitive, surrounding command
whitespace is accepted, and an omitted/empty count means one. Counts use the
existing unsigned32-bit numeric syntax, including an optional leading plus;
zero produces no key events. A key remains subject to platform support checks,
including when its count is zero.

Each command permits at most4096 repetitions and a complete sequence permits
at most16384 special-key events. The planner validates counts and checked totals
before reserving or appending repeated keys. Counts with signs below zero,
fractions, multiple parameters, nonnumbers or unsigned overflow fail with the
static AUTOTYPE_KEY_REPEAT_INVALID category; bounded excess uses
AUTOTYPE_KEY_REPEAT_LIMIT. The pure parser also enforces the existing256KiB
expanded-source and1024-placeholder limits, independently of entry compilation.
No partial plan is returned when a later command fails.

Repeated keys become existing individual Key tokens. Replay therefore retains
the source, cancellation, target, keyboard-layout and delay checks around every
repetition, including the existing additional Tab pacing. Direct token replay
independently checks all keys and the aggregate key limit before constructing
Enigo. There is no new replay token, IPC, setting, KDBX field or input API.

The existing one-pass value compiler preserves source key commands for the
planner, but escapes braces in resolved standard/custom/reference/OTP values.
A field containing `{TAB 3}` consequently stays text. Complete validation still
precedes deferred HOTP consumption and native replay admission handoff; later
selection cancellation retains the existing consumed-counter policy.

The pinned official KeePass SendInputEx.ParseSpecial directly confirms the
special-name/repetition structure and zero-count behavior. Its unsigned count
is unbounded here, and invalid numeric parameters can fall back to one; SecPivot
deliberately imposes bounds and refuses malformed numeric parameters. Official
single-character repetition, modifier/group syntax, VKEY and OS commands remain
outside this unit. Literal doubled-brace escaping retains its existing behavior.

The sole verifier will exercise aliases/case/whitespace/zero/count boundaries,
aggregate refusal, comments/terminal values, HOTP-before-validation ordering and
complete guarded replay with synthetic input seams. Product checks, native input
and cross-platform runtime behavior have not been exercised by Root. This unit
does not close the broad Auto-Type TODO.
