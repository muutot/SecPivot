# Individually preserved 1PIF website records

Development source, 2026-12-05. This is later work outside the frozen complete
entry-exchange batch. Root prepares five synthetic native groups and reviews
source/Git/fixture retention. The sole verifier accepts it with later assembled
features; Root runs no compiler, formatter, tests, build or product UI.

The 1PIF mapper no longer deduplicates, removes empty occurrences or joins all
websites into one space-separated URL. A nonempty explicit location/overview.url
supplies the primary URL; otherwise the first nonempty source website supplies it.
The primary field is one original string, with no trimming or URL normalization.
Every present primary string, including an empty string, is separately retained.

Each source occurrence becomes four protected custom fields: 1Password Website N
URL, Label, Source and Metadata. The original array order is retained, followed by
its separate primary occurrence for the Windows variant, then details/secureContents
and top-level URLs. Source identifies the exact source path and array index.
Metadata preserves the complete descriptor JSON value, including unknown attributes,
nullable labels, source IDs and future matching metadata. Recognized label values
come from the descriptor's label property; unknown label spellings remain in Metadata.
Scalar primary metadata retains its source string. JSON value semantics are retained;
original JSON spacing, escape spelling and member order are not promised.

URL descriptor values must be strings and label must be absent, null or string.
Ordinals preserve duplicate URLs/labels, empty strings and raw whitespace. Existing
mapped custom fields retain their established order and field-name ownership;
new generated names use the same collision suffix allocator. Source labels never
become field names or SecPivot controls. A colliding old custom field may retain
the unsuffixed name, while the newly preserved occurrence receives its unique suffix.
Source path and complete Metadata remain available in the generated field set.

The existing 8 MiB input cap remains. Each entry admits at most128 total website
occurrences, including present primary strings, with count refusal before expansion.
The existing owned SecretJson decoder now rejects duplicate JSON keys throughout
each source record before typed mapping can discard one value. Errors expose only
the source line number and fixed format description, and the entire import refuses
if any active record is invalid. Owned website strings, descriptor trees and temporary
serialized metadata use zeroizing guards; complete framework/process erasure is not
claimed. The old row-based1PIF IPC still carries protected-field values in memory to
its mapper. This unit does not claim the native-only1PUX transport for1PIF.

Prepared groups cover both schemas, explicit/fallback primary selection, source order,
duplicate/empty/raw values, exact labels/unknown metadata/source identity, collisions,
managed-control refusal, malformed shapes, duplicate keys,128/129 count boundaries,
masked snapshots and encrypted KDBX save/reopen plus protected-field reads. All five
original groups remain; only their two joined-primary URL assertions change to the
explicit single primary value. Remaining original fixture bytes and oracles stay intact.

The already implemented1PUX URL/Label fields retain their own complete Source Item
archive; see ONEPUX-WEBSITE-FIELDS.md. Neither mapper infers an unexported matching
scope or enables a source policy from unknown attributes. Source rule encoding and
actual client/export/provider acceptance remain separate TODO boundaries. Password-only
source history remains a protected archive and is not combined with current fields
to invent a full historical entry. No broad TODO is checked from prepared source.
