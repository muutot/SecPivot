# Existing Auto-Type sequence suggestions

Development219 adds `get_auto_type_sequence_suggestions`, taking the explicit
sessionId, groupUuid and expectedRevision. It reuses the existing caller-owned
origin, bounded worker and persistence queue. The native read validates source
lifetime/revision before and after projection. No mutation token, settings,
KDBX field, save, field expansion, counter or input operation is added.

The result is `{ revision, groupUuid, groupSequence, sequences }`. groupUuid is
the actual canonical group UUID, including the root; groupSequence is the first
nonempty sequence on the selected group or its ancestors, or the official login
fallback. The complete parent walk rejects cycles/missing sources and is bounded.

Suggestions include the official login and TAN/password defaults, root and all
reachable descendant groups' defaults, current entries' defaults and every
current window-association sequence. Recycle-bin groups and disabled entries
contribute configuration as in the official collection method. History, entry
field values, URLs/window names and unrelated metadata are not read. Empty
strings are excluded; whitespace, newlines, braces, case differences and exact
literal text survive. Exact strings are deduplicated. Native sorting uses Unicode
lowercase followed by original ordinal text; full .NET current-culture ordering
remains a difference from `PwGroup.GetAutoTypeSequences(true)`.

Projection permits100000 reachable groups/current entries and100000 candidate
sequences,4096 distinct sequences,65536 UTF-8 bytes per sequence,1MiB total unique
text and16MiB examined text including duplicates. It refuses the whole collection
at a bound rather than truncating or publishing a partial list. The iterative
tree walk validates parent links, missing nodes and duplicate references; the
selected group must be reachable. These bounds describe this implementation,
not unrestricted official-library or whole-process performance parity.

The frontend copies exactly four fields and rejects unknown/missing/sparse/
duplicate/invalid UUID/invalid Unicode/NUL/over-limit values. Both official
defaults and the returned groupSequence must be members of the collection.
The service captures session epoch/revision and the caller's view predicate,
rejects stale responses before copying, and checks the returned source again.
All error text is a fixed category or localized explanation without sequence
payloads. Suggestions are session-owned literal configuration and are not
persisted or added to diagnostics.

UI selection and draft-only application follow in the same batch. Complete
command, real disposable KDBX, malformed/boundary DTO, source-cancellation and
official collection comparisons are delegated to the sole verifier. Native
WebView, providers, OS/input effects and full client/.NET parity remain open.
