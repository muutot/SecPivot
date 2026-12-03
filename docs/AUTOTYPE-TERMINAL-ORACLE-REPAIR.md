# Auto-Type terminal oracle repair

The affected batch retained its original native result: 1,473 passes, 12 failures
and three ignored cases. The original native log SHA-256 is
`1badf71848a8a16cf6f359b0aacbb13e0e688321b4c4eab3d65c0af51e5a3312`.
It remains in the primary repository under
`.workbuddy/todo-verification/group-autotype-210-230-affected-20261203-v1/remaining-v1/test-rust.log`.

Nine failures used the former doubled-brace wire spelling or treated `%`, `+`
and `~` as unescaped terminal output. The batch's terminal compiler now emits
the canonical literal spellings `{{}`, `{}}`, `{^}`, `{+}`, `{%}`, `{~}`, `{(}`
and `{)}`. The reference/value and decoder assertions use those exact bytes.
The reference case additionally checks all eight symbols and multibyte text
become one text token, without keys or modifiers.

Conversion comparisons retain all 54 pinned official cases and their 49/5
agreement/difference split. Replacement comparisons retain all 40 pinned cases
and their 35/5 split. A fixed eight-row spelling table supplies the independent
wire oracle; production `escape_value` is not called. Each accepted result also
parses to precisely the raw expected text, with no key, modifier, delay or picker
tokens. The replacement fixture's old doubled-brace representation is decoded
only for comparison; official fixtures, methods and declared differences remain
unchanged. Decoder refusal, resolver ordering and culture assertions remain.

This repair does not change production code or limits and does not claim a
passing continuation. Product checks and formatting are delegated to the sole
verifier. Shared-reference currency and TODO decisions belong to the primary
integrator; the original failure is preserved.
