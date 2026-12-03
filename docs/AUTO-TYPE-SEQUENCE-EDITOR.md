# Auto-Type sequence editor

Development218 provides a literal editor contract independent of vault or input
APIs. `isAutoTypeSequenceLiteral` accepts empty strings and validates at most
65536 UTF-8 bytes, rejecting NUL and unpaired UTF-16 surrogates. Validation
counts scalars without allocating encoded copies. It does not parse placeholders,
read fields, change counters or send input.

`insertAutoTypeSequence(sequence, insertion, start, end)` replaces exactly the
textarea's UTF-16 selection and returns the resulting string and insertion-end
caret. Safe integer/range checks reject reversed/outside selections and cuts
inside a surrogate pair. Original text, inserted text and the complete result
must pass the same literal bound. There is no trimming or escape interpretation;
invalid input produces a fixed error category without including source text.

The insertion catalog is fixed source configuration: standard entry placeholders,
official keys plus CLEAR/F1–F24, keypad keys and the existing two delay commands.
The common-sequence catalog reuses the eight existing advanced Auto-Type recipes
and their bilingual labels. It contains no entry-derived values. The bilingual
editor copy distinguishes applying a draft from execution and explains platform
key restrictions and the literal text limit.

Shared UI and source-owned parent integration follow in the same assembled
batch. Utility, caret/Unicode and actual-component acceptance are delegated to
the sole verifier; this unit is not product acceptance or complete official
Auto-Type/SprEngine parity.
