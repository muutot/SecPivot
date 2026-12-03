# Reorder command fixture result serialization repair

This correction follows independent frozen preparation
`ba277bc87b36fa2dd0c04aa0b3abb9d8f3eaf644`, originally based on
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b`.
GROUP-REORDER-COMMAND-FIXTURE-PREPARATION.md records the exact original
extractor/fixture hashes and retained native failure.

The immutable affected-v2 `remaining-v1/test-custom-icons-command.log`
SHA-256 is
`a15c12d611c0c620cf95a603ecbc7db807fb71eedf8f4a6c516308bb9ae44037`.
It failed E0616 because the new cross-module test read the fixture's private
result field directly. That synthetic `EntryQuickEditResult` declaration
already derives Debug/Serialize and deliberately contains only `changed`.
The actual production DTO is a separate declaration and is not changed here.

The single assertion now serializes the returned fixture result through its
existing Serialize implementation and compares `changed` with the exact JSON
integer 1. This preserves the original four-direction success oracle without
changing field visibility, declaration bodies or command extraction. The full
actual reorder type/command bodies, synthetic domain/result seams and every
request, publication, refusal/panic, queued-abort, stale-lifetime, ABA and worker/
persistence-permit assertion remain unchanged. No production field is made pub.

The verifier already owns the frozen preparation and should apply this repair
only. Root integration should retain preparation as a dependency, then
cherry-pick the correction with `-x`. The repair agent performs static diff and
source review only; no product/native fixture, Cargo, build, UI or formatter
runs here. Original failures and frozen sources remain immutable, and no TODO
or repaired acceptance is claimed before the unified affected continuation.
