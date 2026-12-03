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

## Group-property integration221

The writable native group's Auto-Type section opens a nested sequence editor
from its current local inherit/override draft. The inherited display uses the
source's ancestor sequence, with the official login fallback when there is no
stored ancestor default. Nested Apply updates only the captured local mode/text;
Cancel leaves every group-property field unchanged. The main body is inert while
the icon or sequence editor owns input, and main Save/Close and programmatic
mutation handlers refuse while the sequence editor is open. Read-only sources
cannot open/apply this editor, and permission changes retire it.

The page owns optional sequence loading with a separate request generation,
captured view/session epoch/revision and the existing group-source predicate.
Suggestions are fetched only on explicit editor opening, reused within the same
property draft after success, and retried on reopen after failure. Failed reads
leave local editing available. Losing the property owner clears all its state;
old responses/errors/finally never replace another draft. Final group Save still
uses one existing property patch/candidate for General, Auto-Type, icon and
Custom Data. Source/cancel/read-only and rendered acceptance remain delegated.
