# Security report secret lifetime

## Scope and observed ownership

This 2026-12-04 change repairs temporary password ownership in
`src-tauri/src/vault/security.rs`, based on
`aee1fdecaee2a8faeb41309ce259194f5d3e6071`. The primary checkout's reported main
baseline is `d3b91da95708edf6a33c4f925391313a0fd1fc15`.

The existing `security_report` copied each password into an ordinary local
`String`, cloned it into a `HashMap<String, Vec<String>>` key and freed both
without clearing their owned bytes. `similar_passwords` collected ordinary
password strings in its fourth tuple field. `levenshtein_at_most` converted
both compared passwords into ordinary character vectors. Returning, rejecting
a distance early, dropping an unused hash key or truncating collected entries
released those buffers without explicit secret cleanup.

## Owned-buffer cleanup

The report loop now borrows the current password from the loaded database.
Its index receives one owned copy inside a private `SecurityReportPassword`
key containing `Zeroizing<String>`. Equality compares the same string content,
and hashing delegates to `str::hash`, preserving the original `String` key
behavior. The wrapper exposes no `Debug`, `Clone` or serialization trait.

Each unused duplicate lookup key and every retained index key clears its owned
string when dropped. Index iteration still creates the same metadata-only
duplicate DTOs; dropping the keys releases the owned password copies. The
borrowed database value remains under the existing open-session lifecycle.

The fourth `similar_passwords` tuple field is now `Zeroizing<String>`. Dropping
truncated entries, returning the report or unwinding clears each owned password
buffer. UUID, title and username ownership and all report projection remain.
The two Levenshtein input vectors use `Zeroizing<Vec<char>>`; both normal return
and each existing early return clear their owned character buffers.

The existing locked dependency is `zeroize` 1.9.0. Its `Zeroizing` destructor
invokes `Zeroize`; the `String` implementation delegates to its byte vector,
and vector cleanup clears initialized elements and the remaining capacity.
`char` implements zeroization. This change adds no dependency or manual cleanup
path. It covers these owned final allocations on ordinary drop/unwind; previous
allocator reallocations, process abort and whole-process memory erasure are
outside this evidence.

## Preserved report behavior

The report retains raw current-password comparison, total counting before the
quality flag, empty/missing-password duplicate grouping, quality opt-out for
empty/weak findings and quality-independent reuse detection. Its recycle-bin
subtree exclusion, entropy estimator and `<72` weak threshold are unchanged.
Weak findings retain ascending-bit sorting. Duplicate groups retain descending
count sorting and member traversal order, including existing unordered ties.

Similar-password analysis retains empty exclusion, exact-pair exclusion with
transitive clustering, byte-length prefilter, character edit-distance algorithm,
two-edit threshold and `MAX_ANALYZED = 2000`. Collection order, truncation,
union/find clustering, title sorting and descending group-size sorting remain.
The dynamic-programming integer rows and distance/early-return expressions are
unchanged. No new report invocation, resolver or official duplicate-finder path
is introduced.

`SecurityReport`, `WeakEntry`, `DuplicatePasswords`, `SimilarEntry` and
`SimilarPasswordGroup` remain unchanged. Passwords are not added to report DTOs,
logging, configuration, persistence, IPC or UI. No vault field, history, dirty
state or revision is mutated by this change.

## Static evidence and pending unified acceptance

Removing the two new imports/private key wrapper and reversing only the
owned-buffer replacements reconstructs every original production source byte.
This confirms preservation of the complete report control flow and all other
methods in the file; it does not execute Rust or observe freed memory.

- Baseline `security.rs`: 66,414 bytes, SHA-256
  `12359d11438e77be36978b5dae65892d3cd076731fdc4edb9ef819f7332261bb`.
- Repaired `security.rs`: 66,986 bytes, SHA-256
  `77b14ad720c42b21c516ada80f02732414887bb315833f3bc5fae92dd45db64a`.
- Unchanged `dto.rs` SHA-256:
  `ca3211c10efc5924a482d5b5ac686394e44b54a9aa61389a54e5592e5ae8a4bb`.
- Unchanged `tests.rs` SHA-256:
  `3cc8a69e42e0d6e0659bde1a327c35efd498d8c1ad797ac9966b901e9b4a033e`.

Existing native regressions include
`security_report_flags_empty_weak_and_duplicate_passwords`,
`security_report_skips_entries_with_quality_check_disabled` and
`similar_passwords_clusters_edits_and_skips_recycle_bin`. Their complete bodies
remain unchanged and have not run in this repair checkout. Direct synthetic
owned-buffer cleanup evidence and affected report equivalence remain for the
designated verifier's next unified batch.

The ignored static patch is
`C:/Users/admin/.codex/worktrees/bitwarden-uri-worker-guard/SecPivot/.workbuddy/security-report-secret-lifetime-20261204-v1.patch`,
SHA-256 `bd706f4ceb540c90a3b52f3de0c73fb552b94be90a2b3c56cf16d22af56a5046`.
Its matching receipt and `prepare-security-report-secret-lifetime.py` record
the exact reconstruction and unchanged DTO/test/estimator/dependency hashes.
The primary agent owns matching shared-reference currency integration.

Only static source, artifact and whitespace review ran here. No product check,
build, formatter, test or Cargo command ran. This repair belongs to the 287+
continuation and is excluded from frozen 274–286 acceptance. No TODO is closed
and no verification pass or complete native-client parity is claimed. No real
vault, password, credential provider, clipboard or OS input was accessed.
