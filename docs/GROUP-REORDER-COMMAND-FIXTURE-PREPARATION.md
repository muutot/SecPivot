# Frozen reorder command fixture preparation

This independent preparation starts from
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b` and retains the
exact two files from the immutable frozen affected-v2 source:

- `tests/fixtures/custom-icons-command.rs` SHA-256:
  `7df23585af182aa5f75338ddd2b5f360030b43b6c03c77d82fd73c4d12d4bd47`
- `scripts/test-custom-icons-command.mjs` SHA-256:
  `f887082924bb3207db15af1349d36786898da7f8f0f48bf1cfbbd8fa5201d160`

The extractor retains the complete actual reorder type declaration and command
body. The fixture retains its existing synthetic result/session boundaries and
adds the original two reorder groups with four-direction, refusal/panic,
queued-abort, stale-lifetime and ABA/permit/publication controls. No production
source or original assertion is changed by this preparation.

The actual failed native fixture log is the immutable affected-v2
`remaining-v1/test-custom-icons-command.log`, SHA-256
`a15c12d611c0c620cf95a603ecbc7db807fb71eedf8f4a6c516308bb9ae44037`.
It reports E0616 at generated fixture line 2632: a cross-module test directly
reads the fixture's private `EntryQuickEditResult.changed` field. The existing
fixture result derives Serialize; the full production result declaration stays
untouched. The independent repair follows this exact preparation.

No product/native fixture, Cargo, build, UI or formatter runs are performed by
the repair agent. The sole verifier already has these source bytes and needs
only the separate repair; Root may integrate preparation before that repair.
No TODO or acceptance is claimed. The skill/reference currency gate requires
no update for retaining the unchanged frozen preparation contract.
