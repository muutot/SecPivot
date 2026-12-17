# 1Password source history stays archived

Decision (2026-12-18): source importers keep 1Password history inside the protected
source record instead of promoting it to native KeePass History snapshots.

The 1PIF importer retains `passwordHistory` and other unmapped members inside the
protected `Additional Data` and `1Password Source Item` fields. The 1PUX importer
retains the complete validated item, including every history member, in the
protected `1Password Source Item` field. Both importers keep current-field mapping
separate from source-only history; the prepared coverage is recorded in
[ONEPIF-COMPLETE-SOURCE-RECORDS.md](ONEPIF-COMPLETE-SOURCE-RECORDS.md) and
[ONEPUX-WEBSITE-FIELDS.md](ONEPUX-WEBSITE-FIELDS.md).

Promoting source history would require synthesizing full entry snapshots from
partial records. 1PIF `passwordHistory` entries carry a historical password value
and time rather than the complete item; 1PUX history can contain source-specific
fields and protection descriptors that KeePass History does not model. Combining
those fragments with current fields would fabricate versions that never existed,
while dropping unknown fields would lose source fidelity. KeePass History also
feeds restore, diff and retention behaviour, which should describe edits made in
SecPivot rather than imported provenance.

The archive remains protected, preserves the accepted source JSON text and stays
available for future importers or viewers. No native history entry is created, and
no history-restore action can target an imported source version.
