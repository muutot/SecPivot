# Complete PlainXml entry paste

Development source, 2026-12-05. This is a later development unit outside the
frozen clipboard privacy v2 composition. Root prepares source and synthetic
fixtures; the sole verifier accepts the next assembled composition once.

The previous paste decoded only SecPivot's legacy entry DTO. It omitted
history and could not resolve official Meta/Binaries or ISO timestamps.
Production paste now prepares complete official PlainXml with the existing
bounded native XML importer. A positively identified old SecPivot document
continues through the unchanged legacy reader, preserving its native metadata
kinds. Modern history, Binary elements or ProtectInMemory markers prevent a
failed modern document from falling back to that permissive DTO.

Clipboard entry exchange admits one flat, nonempty selection of at most 4096
entries. Group trees remain a different operation. Only selected entries and
their current/history attachment and icon resources are retained. Source
database settings, deletion intent, unused resources and the XML source archive
never enter the destination. Protected XML and decoded frame buffers remain
native, with owned zeroizing guards; plaintext is not returned as renderer rows.

The vendor import_entry_selection helper uses the existing complete fresh-ID
import map for entries, history, shared binaries, custom icons and in-selection
references. It inserts entries directly into the admitted target, then removes
the temporary wrapper and reparents all historical bodies. Temporary previous
parent identifiers are cleared; internal OriginalGroup bookkeeping that pointed
to the wrapper is rebound to the actual destination. No extra group or archive
entry is created. The live VaultSession publishes one candidate using its
existing snapshot rollback, retaining dirty/revision/cache/file-reload state on
publication failure. Pasting never saves the database automatically.

Six prepared synthetic native groups cover complete current/history fields and
times, shared attachment identity, icon fallback and metadata, protected strings,
fresh repeated pastes, selection-reference remapping, subgroup placement,
legacy binary/None metadata preservation, invalid modern input without partial
mutation, rejected group/empty/missing-target cases and direct flat admission.
They access only temporary synthetic vaults and in-memory documents. All original
legacy fixture bodies remain unchanged. Root runs no tests or compiler.

Official source evidence: KeePass EntryUtil.CopyEntriesToClipboard calls
KdbxFile.WriteEntries; WriteEntries deep-clones entries into a fresh group;
WriteGroup saves KdbxFormat.PlainXml directly. It writes XML without KDBX outer
or inner headers. The previous source comment claiming an extra container was
incorrect and is corrected. This unit migrates the receiver only: the legacy
writer, Entry-F versus Entries-F publication/clearing and actual cross-client
clipboard behavior remain subsequent development/verification boundaries.
No broad TODO is checked from this development evidence.
