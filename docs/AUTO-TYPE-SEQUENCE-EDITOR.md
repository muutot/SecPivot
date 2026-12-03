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
Development224 adds a fixed-ID parameter builder for bounded special-key counts
and the two distinct delay commands; see AUTO-TYPE-SEQUENCE-PARAMETERS.md. It
builds literal configuration without coercing invalid numeric values.
Development226 expands the fixed value catalog to43 already implemented entry,
identity, group, local/UTC date, URL, path and OTP placeholders, using compact
categories and parameterKind metadata. It does not add native resolution or
expose resolved values; see AUTO-TYPE-SEQUENCE-VALUE-CATALOG.md.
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

## Entry-default and association integration222

Single-entry creation/editing opens the same nested guide for either the default
sequence or one exact local association object. An empty default inherits the
selected group's nearest nonempty sequence or the official login fallback; an
empty association inherits the current local entry default first. The existing
snapshot tree index supplies only group configuration to this display. Selecting
inheritance applies an empty stored sequence; selecting custom applies exact
literal text. Main entry Save now preserves leading/trailing whitespace in its
default sequence rather than trimming it. Existing window-name handling and
association ordering retain their behavior.

The sequence owner captures the original editor session epoch/revision, selected
group, template-operation generation and association identity. Apply/loading
require the same owner, live writable source, selected group/template generation,
current revision and association membership. Source/revision/permission changes,
reload application, close pending, template work or dialog destruction retire the
nested state; delayed reads/errors/finally cannot affect another owner. Main
Save/Close/tab switching and underlying Auto-Type controls refuse while nested
editing. Suggestion reads occur only for native explicit opening and failures
leave the local draft editable. Browser mode retains literal guide behavior and
does not claim native suggestion/persistence evidence. Batch editing has no
sequence editor and keeps its existing Auto-Type omission.

The extra default action uses the shared Button/edit glyph and a wrapping6px
action row. Association editing adds one compact named action beside its existing
two fields and remove action. Final entry persistence still uses the one existing
save_entry transaction. Complete production-script/default/association/template/
source/raw-whitespace and rendered acceptance remain delegated to the sole
verifier on the final210–222 assembled snapshot.
