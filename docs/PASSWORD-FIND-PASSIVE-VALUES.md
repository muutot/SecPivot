# Password-report passive values — development299

`password_find_values.rs` supplies read-only `UUID`, `GROUP`, `GROUP_PATH`,
legacy `GROUPPATH` and `GROUP_NOTES` to duplicate and quality finders through
an explicit optional `Dereferencer.passive_values` context. Plain Quick Find and
advanced-search Deref mode keep the context absent, preserving their original
field/reference scope. There is no new IPC, setting, UI, password read or mutation.

The UUID is the current entry's uppercase32-digit identity. Group name and notes
are the exact raw parent strings, including empty values. Dot-separated paths
skip the topmost ancestor except when the entry belongs to that root; empty names
and literal dots are not normalized. The path walks raw parent IDs iteratively,
rejecting nil/cyclic/missing identities, more than100000 ancestors and output
above64KiB. Every walk/copy participates in the same cancellation/time/step/text
budget as field expansion. Reports already validate whole topology before reads.

Returned group strings may themselves contain placeholders; expansion uses the
same current-entry context and existing recursion stack/depth limit. A REF target
uses its actual current parent. Existing cyclic-token literal behavior remains;
this is not an assertion of complete official recursive-fill order equivalence.
Group name/notes/path values are zeroizing from their first owned copy; traversal
buffers contain only group IDs. Only final IDs/aggregate estimates leave native
reports. No group notes, paths, matched text or password body is returned or logged.

The local official SprContext/SprEngine and PwGroup.GetFullPath bodies establish
entry-property/Group flags separately from Deref, uppercase UUID, recursive group
fills and raw dot paths with root exclusion. They remain read-only references;
this change does not distribute official code. Full NonActive date/path/env/text/
clipboard/plugin/selected-group semantics and the independent quality model's
official-score difference remain explicit open scope, not completed TODOs.

Root only reviewed source/contracts/owned-buffer bounds and committed the unit.
The sole verifier will exercise exact/raw/empty/root/deep/cyclic/missing/REF/group
recursion and cancellation, plus preserve ordinary Deref vectors in the later
combined287+ batch. No product command or formatter ran on Root; acceptance is
pending outside frozen274–286.

## Date and path values (development300)

The report-only context additionally supports all14 `DT_*`/`DT_UTC_*` components,
`DB_PATH`, `DB_DIR`, legacy `DOCDIR`, `DB_NAME`, `DB_BASENAME`, `DB_EXT`,
`APPDIR`, `ENV_DIRSEP` and Windows `ENV_PROGRAMFILES_X86`. Its database locator
is borrowed from the current native session; filename/directory/extension
projections are purely lexical, preserve raw spelling and separators, and never
open or normalize a file, decode a URL or use the value as an I/O/launch target.
The first owned projected string is zeroizing and bounded64KiB. Empty locators
produce empty database components. Plain Quick Find/advanced Deref still opt out.

Date components reuse the native SequenceTime implementation: one lazily captured
UTC instant and its local offset supply every date value throughout the finder.
This strengthens consistency across entries, while the official method captures
an instant inside each individual compile. Process/system path capture reuses
SequencePaths lazily once per finder; missing/native path failure refuses the
whole report. Windows ProgramFiles(x86) uses its existing named-variable/system
folder fallback; that token remains unavailable on other native platforms and
refuses if explicitly requested. Existing process-path validation/capture limits
remain. There is no arbitrary environment-variable enumeration in this unit.

Path values containing placeholders recurse in the same current-entry context,
with existing cycle/depth/text/cancel guards and zeroizing outputs. Dates, paths
or expanded values are not added to result DTOs, logs, preferences or renderer
state. Native clock/path/platform/recursive/cancellation and exact lexical
comparison evidence is pending in the sole verifier's later combined287+ batch.
Full selected-group/environment/text/clipboard/plugin/NonActive and official
quality-estimator parity remain open; no TODO is checked.

## Environment values (development301)

Report-only expansion now recognizes `%NAME%` after brace fields/references. Only
actually requested names are read from the native process environment; it never
enumerates all names or values. Missing-variable and empty/invalid-name pairs stay
literal, and a miss advances one percent delimiter so overlapping
`%unknown%KNOWN%` can still resolve the latter pair. A present empty value expands
to empty text. Names containing NUL or equals are rejected before the native API.

A finder privately caches at most128 distinct valid requested names, including
misses. Each owned key and present value is zeroizing; they are neither serialized
nor placed in session/settings/renderer/log state. Native non-Unicode values
refuse the entire report without lossy conversion; the rejected original OsString
allocation is reclaimed as zeroizing encoded bytes. Keys/values/output are
bounded64KiB and participate in shared cancellation, text/step/time admission.
This is a bounded cooperative check, not a hard deadline for an OS environment
lookup or whole-process memory-erasure claim.

Present values recursively use the current entry with the existing depth/stack
limits. Percent-delimited stack identities stay separate from brace identities;
cycles retain their literal token. Windows uses native case-insensitive lookup
and ASCII-insensitive cache/recursion aliases. Other platforms retain exact native
name spelling rather than enumerating unrelated environment data; their case
behavior and Windows non-ASCII cache aliases differ from the official enumerable,
case-insensitive Fill pass. Capture is lazy per key, not an atomic snapshot of an
externally changing environment. Plain Quick Find/advanced Deref still opt out.

The local read-only official SprEngine EnvVars block establishes recursive percent
Fill after References. This implementation adds no copied official code or new
dependency. It does not read the shared clipboard, execute commands, generate
passwords or consume HOTP. Full text/comments/selected-group/BASE/plugin/NonActive
and quality-score parity remain open. Native synthetic environment/overlap/empty/
refusal/cycle/cache/cancellation and ordinary Deref regressions will be exercised
by the sole verifier with287+; Root reviewed source only and no TODO is checked.

## Comments (development302)

The report-only compile path removes balanced case-insensitive `{C:...}` comments
before field, reference, date/path or environment resolution. Nested braces are
counted iteratively with the shared budget; comment content is never compiled
or looked up. Empty comments disappear, adjacent comments preserve surrounding
text, and an unmatched opening retains the remaining original text and stops
comment removal, matching the inspected official RemoveComments stage. Existing
resolver behavior for malformed remaining tokens is unchanged; full SprEngine
fill-order parity is not implied. Plain Quick Find/advanced Deref still keep
comments literal through their absent passive context.

Each compile, including fields/REF targets/metadata/environment recursion, owns
its stripped buffer in Zeroizing; there is no comment collection, persistence,
DTO or extra password read. Input/output stay64KiB, byte scanning checks the
shared cancel/time/step budget and no recursive comment call stack is used.
The local official nested-brace comment method is a read-only behavioral source,
not distributed implementation. Synthetic Unicode/nested/adjacent/unclosed/
secret-token/refusal/cancellation and ordinary Deref vectors remain pending in
the sole verifier287+ batch. Text transforms and the other recorded NonActive
gaps remain open; Root did no product execution and no TODO is checked.

## Text conversion (development304)

Report expansion now parses case-insensitive `{T-CONV:<sep>text<sep>mode<sep>}`
from its original source before ordinary brace scanning. Parameters borrow slices
of the current zeroizing input, so a field value containing the delimiter cannot
inject a new mode or parameter. Each supplied parameter, including extras, compiles
recursively with the current entry and shared budgets; different delimiters allow
nested transformations. Fewer than two complete parameters remove the token after
compiling those supplied parameters, as the official stage does. Malformed or
unclosed delimiter syntax refuses the complete report rather than truncating
the remainder as the official parser does. Scalar Unicode delimiters are accepted;
.NET UTF-16 surrogate delimiter behavior is not claimed.

Upper/lower aliases, UTF-8 Base64, uppercase hex and URI encoding/decoding share
the existing pure Auto-Type conversion implementation. Base64 and hex decoding
are additional supported modes. Raw and unknown modes return the compiled source
unchanged under official report behavior. Only the pure converter is exposed;
report execution never calls the key parser, terminal escaping, native input,
character picker or OTP consumption. Auto-Type keeps its existing syntax, strict
mode whitelist, terminal-value handling and limits.

The report wraps returned text immediately in Zeroizing, bounds it64KiB and
charges the shared text/cancel/time/step budget. Decoder partial/error buffers
remain zeroizing in the existing converter; invalid UTF-8 refuses without lossy
replacement. Case conversion uses Rust Unicode casing rather than current .NET
culture; URI malformed-input and scalar handling retain the native converter
boundaries. Converter256KiB scratch/output bounds are checked again against the
report64KiB result limit. Full SprEngine transform ordering, regex replacement,
BASE/selected-group/plugin/clipboard/PasswordEnc and quality-score parity remain
open. Sole-verifier287+ will cover synthetic nested/dynamic/extra/malformed/Unicode/
secret/cancel vectors and unchanged Auto-Type/ordinary Deref regressions; Root
reviewed source only and no TODO is checked.

## Regex replacement (development305)

The same source-delimiter parser additionally recognizes case-insensitive
`{T-REPLACE-RX:<sep>text<sep>pattern<sep>replacement<sep>}`. Text, pattern and
replacement compile in the current entry context before replacement; a missing
third parameter means empty replacement, extras compile then are ignored, and
fewer than two complete parameters remove the token after compiling them.
Field values cannot inject separators/parameters. Pattern quantifier and unknown
brace tokens retain the existing resolver behavior. Malformed syntax, unsupported
regex or resource refusal rejects the whole report rather than publishing partial
groups/scores or silently removing failed transformations.

Only the existing pure Rust regex replacement implementation is shared, including
.NET unnamed-before-named group-number translation and its supported dollar
replacement forms. No Auto-Type syntax parser, escaping, picker/input or active
OTP operation runs. A report owns one replacement budget across all entries,
recursive fields and transformations: at most1024 matches and16MiB conservative
work, pattern4096 bytes,64 capture groups, parser nesting32, compiled/DFA limits
256/64KiB, existing output256KiB followed by report64KiB enforcement. The report
checks its shared cancel/time/step budget before regex compilation and each
capture step; OS/scheduler/regex compilation latency is not a hard deadline.
Auto-Type retains its original per-sequence aggregate budget and terminal rules.

Inputs/replacements and generated text use zeroizing owned buffers; borrowed
parameters and capture indices introduce no owned plaintext copies. The regex
engine has its own compiled internal allocations; this change does not claim
whole-process erasure of them. Full .NET regex behavior (including lookaround,
backreferences, balancing groups, culture and UTF-16 scalar differences), official
transform stage ordering, BASE/selected-group/plugin/clipboard/PasswordEnc and
quality-score equivalence remain open. Sole-verifier287+ owns synthetic replacement/
numbering/nesting/refusal/aggregate/cancel and unchanged Auto-Type/Deref vectors.
Root reviewed source/Git only; no TODO is closed.

## Parent-string BASE context (development308; outside frozen287–307)

Known `{BASE}` and its nine URL component tokens now expand to empty in password
reports. The inspected official duplicate/quality methods construct SprContext
with entry/database/NonActive flags only; the constructor leaves its parent
string Base null. BASE therefore refers to an absent URL-override parent string,
not the entry URL, password, database path or selected group. Unsupported BASE
components remain literal. Ordinary Deref continues to opt out.

This adds no secret read, context DTO, setting, navigation, provider lookup or
mutation. Empty outputs are zeroizing and pass existing recursive/shared budget
checks. Exact BASE/empty component, field/REF/environment/transform nesting and
ordinary Deref regression evidence will join the next sole-verifier batch; the
already frozen287–307 product inputs remain unchanged. Complete overrides/selected
group/plugin/clipboard/PasswordEnc/NonActive and quality estimator alignment stay
open. Root reviewed source only and no TODO is checked.
