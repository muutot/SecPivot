# Complete protected 1PIF source records

Development source, 2026-12-05. This unit joins the later 1PIF/1PUX/icon
composition, outside the frozen complete entry-exchange verification.

Every accepted active 1PIF record now appends a protected `1Password Source Item`
custom field. It contains the original validated JSON object text after the
existing surrounding-line trim. Internal whitespace, member order, escape
spelling and number spelling remain exact; BOM, separator lines, surrounding
line whitespace and line endings are outside this per-record archive.

This retains unknown top-level and nested attributes, source identities,
original type/protection descriptors and source-only history that mapped
credential fields cannot represent. The standard and Windows variants share
the same behavior. Trashed records still follow the existing skip policy;
unsupported folders/attachments and malformed records still refuse the whole
input. An archive does not enable an unsupported import.

The archive is appended after all existing mapped and website fields using the
same field-name allocator. User fields keep their names and values; collisions
give the new archive the next free suffix. It is protected even when no mapped
password exists. No matching policy, full native historical entry or plugin
control is inferred from unknown source attributes.

The existing 8 MiB input cap and duplicate-key refusal apply before creating
the archive. The extra raw-record strings total no more than the admitted input
bytes because each accepted line is copied once. Existing row/field drop guards
clear owned values. The legacy 1PIF row IPC still carries values in memory to
the bulk mapper at this development source. The later menu migration in
`docs/ONEPIF-NATIVE-IMPORT.md` uses native file transport; the compatibility
parser command remains. This raw-archive unit does not claim complete
framework/process memory erasure. Vault snapshots mask the protected archive,
and explicit field access uses the existing secret-value command.

Three complete synthetic native groups are prepared for exact raw retention
across both schemas and skipped records, collision ownership/literal websites,
and masked snapshots plus encrypted KDBX save/reopen and explicit protected
reads. All ten previous test bodies remain; four field-count expectations add
the single new archive, retaining website counts, order and every other oracle.
Source-only password history must remain an archive with zero native versions.

Root performs source/Git review and integrates the complete commit using
`git cherry-pick -x`. The sole verifier owns later combined formatting,
compilation, regression and final-product verification. Prepared groups are
not executed passes. No broad TODO is checked, and actual exports, providers,
full source matching rules, folder/attachment migration and client parity
remain separate boundaries.
