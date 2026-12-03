# Auto-Type terminal budget repair

The three budget failures are retained with the original native 1,473-pass,
12-failure result described in `AUTOTYPE-TERMINAL-ORACLE-REPAIR.md`. Their former
128 KiB brace inputs assumed doubled-brace output. No production limit changes.

With `M = 262144`, each of the eight ASCII syntax symbols uses three terminal
wire bytes. Exactly 87381 symbols plus one ordinary ASCII byte reach `M`;
another ASCII byte yields `M + 1`, and 87382 symbols yield `M + 2`. The values,
conversion and native-entry budget units retain exact acceptance and overflow
refusal for all eight symbols. Adjacent literal escapes merge to one text token
and remain exempt from the 1024 configured-placeholder budget. The original
exact input, decoder input, ordinary output and placeholder assertions remain.

UTF-8 limits count bytes: 87380 braces plus a four-byte emoji reach `M`, and one
additional ASCII byte refuses. Lowercasing 87381 dotted capital I scalars plus
`a` produces 87381 three-byte `i`/combining-dot pairs plus `a`, exactly `M`.
The existing upper/lower multiscalar overflow refusals remain. Hex decoding also
tests exact terminal escape output with a one-byte prefix and refusal with two.

Native token-event limits are independent of source-byte and placeholder limits.
16383 repetitions of `^a+b` contribute 65532 modifier/text events. A modifier
release and three Enter keys reach exactly 65536 events at source length 65535.
The fourth Enter raises events to 65537 while source length is still the allowed 65536. Key and placeholder budgets remain below their limits for both cases.

Interactive plans have their own step budget. 1024 repetitions of
`{PICKCHARS}x` produce exactly 2048 alternating Pick/Tokens steps; one leading
text character creates 2049 and refuses. Compilation uses read-only validation,
which does not obtain selections, so these checks separately invoke the complete
interactive planner without executing input or opening a dialog.

The affected frozen source's newly prepared deferred-HOTP repetition test is
retained byte for byte in its separate preparation parent. All existing HOTP
consumption, rollback, history, protection and persistence assertions remain.
The repair checkout runs no product tests, builds, Cargo commands or formatters.
Only the sole verifier continues the affected existing units and necessary
lint/format checks, preserving the first failure. Shared references and TODO
completion remain the primary integrator's responsibility.
