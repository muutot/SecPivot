# 1PUX lifetime, worker and reload fixtures

Preparation only, 2026-12-04. No product, import parser, build, test or formatter was
executed by this repair agent. The sole verifier owns the next combined batch;
these prepared tests close no TODO and do not establish accepted behavior.

## Committed production basis

The fixture worktree starts at
`eb1f918d9598296b31cc7378bed2962eece9676d`, including the native lifetime/worker
change `9299f3ec0220b6199ca2511be787fd7e67b08e6b`, pending-reload rollback change
`cabb64e85c37713f5eca0309589e5adab69599e4` and Root's current ownership references.
Only `commands/import_tests.rs`, `vault/import/onepux_tests.rs` and this
independent note change. The complete production command, transaction, native
lifetime helper, progress observations, session registry and reload bodies
remain unchanged. The synchronous `import_1pux` production adapter is still
`cfg(test)` only.

## Original fixture preservation

All five original command groups and their 20 original assertion lines remain.
Both direct completion tests capture the actual native lifetime before plan
preparation or switching and pass it to the current complete command. The
existing parked-origin success and closed-origin refusal assertions remain.
The two original orchestration tests acquire a test-only serial guard at test
entry, before synthetic files, sessions or plans are prepared.

Removing exactly the guard helper, the two entry guards, the two lifetime
captures and their two completion arguments reconstructs the complete original
command file byte for byte. The complete original vault fixture, including all
ten groups and 71 assertion lines, is a byte-identical prefix; one independent
rollback group is appended. No original assertion or function is removed.

## Added complete-path oracles

- A registered session closes and reopens the same disposable encrypted KDBX
  inside the same registry slot. The actual session ID stays unchanged while
  the actual native lifetime changes. Completing the previously prepared plan
  with its captured old lifetime returns the exact lifetime refusal, preserving
  complete database equality, serialized session state, lifetime, base hash,
  registry identity and file bytes. A newly captured lifetime completes once
  with one revision advance and the expected masked import counts.
- A busy check owns a permit from the actual production `import_worker()` and
  invokes the actual orchestration with a nonexistent `.1pux` input. It must
  return the exact busy error before input I/O, preserve complete database/state
  and disk bytes, and leave the held permit occupied. Dropping that permit
  permits a real synthetic import retry and releases the worker afterward.
- An actual orchestration parse failure for synthetic invalid bytes returns
  the same content-free error as native preparation, preserves database/state
  and disk bytes, and releases the production permit. A subsequent valid
  synthetic import completes with one revision advance and the expected counts.
- The appended vault group stages a real external encrypted KDBX through the
  existing file-check, preparation, reload and staging bodies. A missing-path
  snapshot seam forces the actual 1PUX transaction to refuse after insertion.
  Complete database, dirty/revision/status/failure/time/warning/base-hash/lifetime
  and cached snapshot are restored. Restoring the path lets the original real
  token apply the complete captured external database, update its ciphertext
  base hash, renew the reload lifetime and consume the token once. The success
  branch publishes the import once, invalidates that old candidate, and refuses
  the old token without changing the accepted database, cache or metadata.

The shared test guard is a `cfg(test)` mutex in `import_tests.rs`. All four
groups that call the actual orchestration or production worker acquire it as
their first statement. Direct `complete` and synchronous native preparation
tests do not contend for that semaphore and remain independent. Production
admission, semaphore capacity, limits, cancellation and error semantics do not
change. Test serialization is not evidence about production queue/CPU behavior.

All input, credentials and attachments are synthetic, and KDBX files are inside
independent temporary directories. These fixtures use no real vault, document
provider, shared clipboard, desktop input or 1Password client. The checks do not
prove native IPC, provider I/O latency, started-worker cancellation or complete
process-memory erasure.

## Static source hashes

SHA-256 of LF-normalized source; these are preparation identities before the
sole verifier's formatting and execution composition:

| Object                                            | SHA-256                                                            |
| ------------------------------------------------- | ------------------------------------------------------------------ |
| Original/reconstructed complete command fixture   | `29ee3613e2c50b9fb3fac1361c0659f1bdfb33ca490d91e5e1aea12169fbcf31` |
| Prepared command fixture                          | `fb1a8cf02c3ea2197e83ecc6d98883ceec90fa36eb577a631dc492c8b0db094f` |
| Original/unchanged complete vault fixture prefix  | `da258beeda4da4e4e633681178b7d25f7d08b93758dcf113996604eb96da5352` |
| Prepared vault fixture                            | `d86c4124f0f0541979aedc0bf2958bb598bd31f3210f507f00746609e45285f8` |
| Unchanged command                                 | `d24750790fda87f346f2524557583261586fd385c4748b846769c6760974f900` |
| Unchanged progress observations                   | `fef95f745b84a60f5b30a0de062692edd3e83e015ecb917b09aa0a4c04f1acf3` |
| Unchanged 1PUX transaction                        | `b928977c69701638d15d22e3b7dc907bafbcf2a32fcab8c8f84b3c34b755bc26` |
| Unchanged native lifetime/shared import publisher | `b88431eff427fd25638326395a73e7a52f7ec595c9cd6b1b1275995d5ddba205` |
| Unchanged reload module                           | `9f86f5c75b5611a7c751668afdd0946f1f0a449b00fbfee7d885ad0b34b5fc6c` |
| Unchanged session module                          | `d7f20f0c0686d7dfe15628cbde2373b926e95b9ad1dae7fd2cc12d9a879a2695` |
| Unchanged session registry                        | `6242ae7902290bbbb1eb89510a3cace8cb674c5d3d502457f4a598f2bac26842` |

## Documentation currency and handoff

Root's matching 1PUX ownership sections were inspected; the large shared
security/data-contract references were not represented as completely read.
This fixture commit adds no production contract or theme change. The
independent note records the complete test boundary and unchanged production
hashes. Root owns the final shared-reference currency review, including future
tests' use of the same entry guard, and the assembled acceptance record.

The next combined verifier batch must execute the complete eight command
groups and eleven vault 1PUX groups, check formatting and Rust linting, and use
the batch's unified gate when appropriate. Preserve any original failure
artifacts separately; never label static preparation as a passed continuation.
Integrate this independently reviewable commit by `git cherry-pick -x`.
