# Atomic group-path imports

Development source, December 5, 2026; combined verification is pending.

The native Page import host submits frontend-prepared CSV and other rows to
`import_entries_with_group_paths`. Each row carries `{groupParts, entry}`;
`entry.groupUuid` is the captured destination base. Explicit LastPass source
segments preserve padded/whitespace-only names and literal slashes, omit only
empty strings and reuse the first exact existing child, matching the inspected
KeePass `PwGroup.FindCreateSubTree` lookup. The LastPass CSV mapper splits
backslashes and omits only empty segments; it does not trim the source names.
Generic slash paths retain existing trim/empty normalization. Browser/legacy
hosts retain the local group resolver and its existing name trimming.
No setting or ordinary group-editing behavior changes.

The service copies complete entries and segments before awaiting a native source
offer. Raw source, session/epoch, active selection, revision, read-only state and
caller activity guard admission and replies. The main-window-only native command
rechecks source lifetime/revision inside its single worker, holding the shared
persistence permit. One database candidate contains all groups and entries;
one masked snapshot increments the revision once. A bad row, missing base or
failed snapshot restores database, dirty/revision/modified state, cache and
pending reload. No automatic save occurs. Cancellation before dispatch makes
no mutation; an already admitted atomic worker may finish on its originating
session while old-view feedback/publication is refused.

Paths admit 8,192 rows, 64 segments per row, 65,536 segments, 4,096 UTF-8 bytes
per name and 8 MiB of names. Control characters refuse. Entry text admits 8 MiB
per field, 64 MiB total, 4,096 custom fields/attachments per row and 65,536 total.
The target admits 100,000 groups and 200,000 child-index observations. Refusals
never echo values. New payload Drop zeroizes standard/OTP/custom/attachment
text and source segments; existing frontend CSV/transport/whole-process limits
remain. This is neither native-only CSV parsing nor complete memory erasure.

Six native groups prepare exact-name/duplicate-child/repeated-path behavior,
one publication and synthetic KDBX save/reopen, invalid final-row/base refusal,
full snapshot rollback, revision/lifetime/read-only refusal, limits and empty
no-op. Five frontend groups prepare the actual Page callback and real
service/CSV/IO, copied cells, canceled/malformed offers, native errors/closed
replies, one wire and browser fallback. Existing fixture bodies remain intact.
The existing CSV empty/root-path group retains its inputs and protected-note
assertion, with only the title and padded-name expectations updated for the
source-preserving mapper. This correction awaits the same combined acceptance.
Root performs source/Git review only; the sole verifier formats and accepts the
next assembled composition, and independent repair handles failures. No broad
TODO is checked.
