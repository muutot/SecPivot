# Entry-exchange KeePass provenance repair

Prepared on 2026-12-05 from frozen Main
`c109c561cc2109127e65ebdbd45526d05d4cf66f`. The formatter composition
`a9a9d9d21ba82cbcd679518a07b6a7158786c7c1` has identical vendor bytes.
This is a provenance and formatting repair for the complete exchange batch;
later 1PIF website-field development is outside this freeze.

## Original failure and source provenance

The sole full verification attempt stopped at its first
`verify:keepass-patch` source-hash assertion. No product build or runtime test
stage executed in that attempt. The expected hash identified the preceding
reviewed module; the actual hash identified the added entry-selection helper.

- Previous reviewed module SHA-256:
  `3525de636cfc9d781e748f9211877d1564093268b62089c6e1a3bf019f637bae`.
- Frozen module SHA-256:
  `754287d4986ae2c25927cf8e0ad4fdc05651e4f3be1376ec3204ab76ef3a0e8b`.
- Formatted repaired module SHA-256:
  `3046912a9bde78619388f46d956ae1bf2125fbe088c75fc9a2fd36517aa9c96a`.

Main commit `7785df66c75063a9b7d663eddfa0b1b04d16d934`, cherry-picked from
`97e84f42c5a9b29c0d82aeec9ad999f2905980bc`, added the complete 53-line
`Database::import_entry_selection` helper without updating its existing vendor
patch, hash or description. Removing precisely that insertion reproduces the
preceding module byte for byte and its recorded expected hash. There are no
additional source changes hidden by the hash update.

The helper's flat-source admission, complete fresh-ID/resource import map,
selection order, current/history reparenting, wrapper removal and protected
OriginalGroup bookkeeping follow the already documented PlainXml paste contract.
The native caller continues to own bounds, source admission, candidate rollback
and publication. This repair preserves the complete implementation and every
existing fixture/oracle; it does not broaden that contract or claim live clipboard
or full-client interoperability.

## Static reconstruction and formatting

The retained original zero-context patch was reversed on a disposable copy of
the preceding reviewed package. All 60 reconstructed files matched their
original `upstream_sha256` records, including the MIT license and the published
Cargo locks. The unchanged archive identity is
`a845a36b656474a0e73e71bfb7dec34250244df364815b77abe1067f17e59e8e`.
This review used local recorded source and hashes; it did not fetch a replacement
package or change any upstream record.

The sole verifier supplied an independently formatted candidate of this one
already patched module using `--edition 2021 --config skip_children=true`.
Direct complete-file comparison found that removing the resulting 70-line
helper restores the same preceding source exactly. Within the helper, formatting
changes only whitespace and one optional trailing call-argument comma.

The repaired zero-context section was generated against the reconstructed
upstream module. All twelve other complete patch sections remain byte-identical.
Applying the entire repaired patch to the reconstructed package reproduces all
60 current package SHA-256 records: thirteen patched and 47 untouched. The only
changed package file is `src/db/types/mod.rs`; the other 59 retain their bytes.
The manifest changes exactly this one patched hash. Cargo wiring, upstream
hashes, test bodies and test oracles are unchanged.

## Immutable evidence and handoff

Evidence root:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-exchange-verification-gate-20261205-v1`

The original `verify.log` SHA-256 is
`8afed996f5baad5083ea8129d712460b4cc8b61fd1e2967710ed0a1f46b80c1a`.
Its `verify-receipt.json` records the sole attempt from
`2026-12-04T22:16:17.453Z` to `2026-12-04T22:16:18.606Z`, exit code 1.
The frozen source index `freeze.json` SHA-256 is
`8aa5842d54e8978d7a2edc21e86585cf0ffee1e49f604f5f3817330d1e114891`.
This repair agent independently verified both recorded artifact hashes.

The separate `vendor-mod-format-candidate-v1/` directory retains the original
module, formatted candidate, runner, log and `format-receipt.json`. The receipt
SHA-256 is
`eeee107bcd665a72dbf5bf8a583a265604106145d006cacc24b45a1309fda95`.
The repair agent verified the candidate and receipt hashes, then inspected the
complete diff. The direct single-comma comparison described above is the
supporting fact; earlier token-normalization receipts are not needed to establish
source preservation.

The verifier's corrected `punctuation-proof-correction.json` has SHA-256
`d3f4dd6f952eb078413053f92b8d3074729d81f02f1c0bc04189954704f5ca97`.
Its unnormalized comparison records 21,595 original and 21,596 formatted tokens;
removing only the added comma after `wrapper` restores exact token/literal
equality. The earlier overbroad token-proof statement was withdrawn, with all
historical artifacts retained and no repeated formatter execution.

This agent ran source/Git/filesystem/cryptographic comparisons only. It ran no
tests, gate, formatter, compiler, build or UI. The formatter execution belongs
exclusively to the sole verifier. Following integration by `git cherry-pick -x`,
that verifier owns the repaired provenance stage and all previously unexecuted
stages. The original failed attempt remains immutable and is not relabeled as a
passing full gate. Shared references and TODO remain with the integration owner.
