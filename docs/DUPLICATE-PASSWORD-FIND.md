# Duplicate password find

Development batch 287 adds a separate read-only finder; the existing security report is not reused as the official duplicate-search implementation.

## Native contract

`find_duplicate_passwords({ sessionId, revision, requestId })` returns `{ revision, groups: string[][] }` from the main window. The current database lifetime, revision, active-end watch and caller-owned cancellation permit bracket the blocking worker. It shares `cancel_advanced_search` and the latest-search cancellation slot. It neither changes vault contents nor saves settings.

The complete iterative preorder verifies nonnil unique groups/entries, raw parents, reachability and totals before any password read. Pending history and more than 100,000 groups or entries refuse. The shared budget bounds execution to two seconds, two million steps and 64 MiB processed text. Fields and recursive expansion retain the existing 64 KiB and 32-level bounds. A failure returns no partial groups.

Current entries follow inherited searching, including explicitly enabled descendants and searching-enabled recycle-bin entries. Empty expanded passwords are omitted; TAN titles, quality-check flags and expiry do not remove duplicates. SHA256 of UTF-8 expanded values identifies groups of at least two entries. Groups descend by member count; this client makes equal-size ordering deterministic by first preorder member. Members retain preorder.

Password values stay in zeroizing buffers. Digest keys are boxed in stable zeroizing allocations so map rehashing moves pointers, and the transient hash output is wiped after copying. Only entry IDs leave the worker; hashes and password bodies are not logged, serialized or persisted. This describes owned-buffer cleanup, not a physical whole-process memory-wipe guarantee.

## Official comparison and limits

The local official `KeePass/Util/EntryUtil.cs::FindDuplicatePasswordsEx` directly establishes searching admission, nonempty `SprCompileFlags.NonActive` output, UTF-8 SHA256 grouping, member preorder and descending group size. Its equal-size List.Sort order is not an equality oracle for this deterministic enhancement.

The current shared SecPivot resolver supports standard/custom fields, URL parts, current-entry REF expansion and report-only UUID/raw parent-group/date/native path values (development299–300; see PASSWORD-FIND-PASSIVE-VALUES.md). Its existing safety policy excludes recycle-bin REF targets and does not implement every official NonActive placeholder, environment expansion or plugin transform. Unknown or unsupported tokens retain their literal spelling. No active operation, clipboard read, OTP counter, provider or OS input is invoked by this report. These differences prevent closing a broad official-parity TODO.

## Evidence

Root performed source and contract review only. Native compilation, formatter, boundary/cancellation fixtures, official supported-vector comparison and actual list rendering belong to the next consolidated verification batch after frozen 274–286. No execution result is claimed here.

## List integration (batch 288)

The metadata-only client context captures strict native UUID membership, effective searching and stored preorder. Complete incoming groups must be dense, unique globally, searching-enabled and source-owned; members ascend in preorder, groups descend by size and equal-size first members ascend. Revision and 100,000-total / 50,000-group bounds apply before publication. The service captures the exact raw publication/root, active session, epoch and topology; the Page separately binds its view, proxy root, revision and source/filter owners.

The report is exclusive with expiry, tags, text/advanced filters and ordinary browse scope. It shares report clear/retirement and the exact cancellation slot; pending results show the existing list progress and toolbar filter label. Results are held by a local reactive raw report getter, so replacement updates the list without proxying copied Sets/Maps. A failed or stale reply cannot install IDs. Delayed optional focus additionally checks the current report, selection and focus generation.

Existing DisplayRow group headers show localized number and count without any password body. Native result order controls entries and headers, while entry selection, context actions and Ctrl+G use the existing table. Duplicate reports use ordinary chosen columns; metadata-only temporary columns remain specific to modified/size reports. The report displays no saved column sort arrow. Browser preview disables this native-only operation. The Page style block remains unchanged.

Menu batch 289 is delivered by the existing layout agent and integrated via cherry-pick; its four localization keys and optional capability complete the UI contract. Consolidated compilation, formatter, all-or-nothing/malformed/source/ABA/cancellation fixtures, official supported-vector comparison, virtualization/selection and narrow/theme rendering remain pending.
