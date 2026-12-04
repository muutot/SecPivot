# Complete entry exchange writer

Development source, 2026-12-05. This extends the complete receiver in
ENTRY-EXCHANGE-PLAINXML-PASTE.md and joins its next composed verification.
Root performs source/Git review and prepares synthetic groups; no tests,
compiler, formatter, build or product UI are run by Root.

Production entry copy now uses the complete existing PlainXml serializer.
The addressed selection retains current fields, protection, times, auto-type,
tags, colours, custom data, full history, shared binaries and current/history
custom icons. Entries are written in captured selection order. Empty, duplicate,
missing, detached or resource-invalid selections fail before publication.
Database metadata/configuration are reset to fresh defaults on the owned subset;
unselected entries, database custom metadata and unrelated resources are excluded.
The source database is unchanged. Document/tree/output bytes use the existing
owned export and zeroizing guards. Flags/gzip/DPAPI framing remains unchanged.

The standard XML uses ProtectInMemory strings, ISO UTC dates and Meta/Binaries
with entry Binary references. Ordinary BinDes-* field names are now representable
without attachment ambiguity. Historical UUIDs are normalized to the current
owner in the exchanged document; pasted identities are assigned by the complete
fresh-ID import map, preserving in-selection references.

Three narrowly scoped extensions preserve native semantics between SecPivot
clients. Item SecPivotType="Binary"/"None" distinguishes native binary/absent
custom data from ordinary text, including text that looks like Base64. Binary
Value SecPivotProtected preserves the in-memory protection flag. Shared binary
references with conflicting flags, unknown kind/flag values and nonempty None
values reject the entire paste. Marker values never become executable controls.

Official KeePass has one history context. Nested native history therefore uses
SecPivotHistory within historical bodies, instead of a nested standard History
element that would confuse that reader. The entry-exchange preparation alone
restores this name and its bounded complete history. Standard file import keeps
its existing standard-history boundary and does not project the extension as
native history. Official readers can retain the standard current/history data
while skipping the local extension; their extension round trip is not claimed.

Five additional prepared native groups cover selection order and source metadata
exclusion, unchanged sources, protected/ordinary fields and timestamps, typed
current/history metadata, unprotected shared binaries, malformed extensions,
conflicting binary protection, nested-history preservation and rejected requests.
The six receiver groups and all older legacy fixture bodies remain unchanged.
The standard native XML reader is also exercised independently of the exchange
extension path in these prepared groups.

Official source inspection confirms WriteEntries deep-clones into a fresh group,
WriteGroup creates fresh metadata and writes PlainXml directly, ReadProtectedBinary
uses known Ref/Compressed/Protected attributes, and streamed custom-data contexts
read keys/values. Actual official execution and clipboard interchange remain for
the sole verifier. Entry-F/Entries-F publication, paste preference and format-aware
clearing are a subsequent development unit. No broad TODO is checked.
