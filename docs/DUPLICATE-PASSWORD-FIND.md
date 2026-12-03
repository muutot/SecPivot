# Duplicate password find

Development batch 287 adds a separate read-only finder; the existing security report is not reused as the official duplicate-search implementation.

## Native contract

`find_duplicate_passwords({ sessionId, revision, requestId })` returns `{ revision, groups: string[][] }` from the main window. The current database lifetime, revision, active-end watch and caller-owned cancellation permit bracket the blocking worker. It shares `cancel_advanced_search` and the latest-search cancellation slot. It neither changes vault contents nor saves settings.

The complete iterative preorder verifies nonnil unique groups/entries, raw parents, reachability and totals before any password read. Pending history and more than 100,000 groups or entries refuse. The shared budget bounds execution to two seconds, two million steps and 64 MiB processed text. Fields and recursive expansion retain the existing 64 KiB and 32-level bounds. A failure returns no partial groups.

Current entries follow inherited searching, including explicitly enabled descendants and searching-enabled recycle-bin entries. Empty expanded passwords are omitted; TAN titles, quality-check flags and expiry do not remove duplicates. SHA256 of UTF-8 expanded values identifies groups of at least two entries. Groups descend by member count; this client makes equal-size ordering deterministic by first preorder member. Members retain preorder.

Password values stay in zeroizing buffers. Digest keys are boxed in stable zeroizing allocations so map rehashing moves pointers, and the transient hash output is wiped after copying. Only entry IDs leave the worker; hashes and password bodies are not logged, serialized or persisted. This describes owned-buffer cleanup, not a physical whole-process memory-wipe guarantee.

## Official comparison and limits

The local official `KeePass/Util/EntryUtil.cs::FindDuplicatePasswordsEx` directly establishes searching admission, nonempty `SprCompileFlags.NonActive` output, UTF-8 SHA256 grouping, member preorder and descending group size. Its equal-size List.Sort order is not an equality oracle for this deterministic enhancement.

The current shared SecPivot resolver supports standard/custom fields, URL parts and current-entry REF expansion. Its existing safety policy excludes recycle-bin REF targets and does not implement every official NonActive placeholder, environment expansion or plugin transform. Unknown or unsupported tokens retain their literal spelling. No active operation, clipboard read, OTP counter, provider or OS input is invoked by this report. These differences prevent closing a broad official-parity TODO.

## Evidence

Root performed source and contract review only. Native compilation, formatter, boundary/cancellation fixtures, official supported-vector comparison and actual list rendering belong to the next consolidated verification batch after frozen 274–286. No execution result is claimed here.
