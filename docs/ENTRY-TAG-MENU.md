# Entry tag menu173–175 (development, unverified)

174 connects the selected-own union/intersection model, exact JSON-encoded
add/remove actions and shared nested tag menus. Menu opening captures UUIDs,
source view/epoch and revision; dispatch resolves the current bounded model and
rejects stale/disabled actions. Existing malformed names can be removed exactly
but unsafe additions are disabled. Native results refresh the selected metadata
and report changed/no-op separately. Source replacement/switch retires pending
UI ownership, while native execution retains persistence ownership. New Tag
captures an independent metadata draft;175 supplies its single-line dialog.

Pinned KeePass 2.59 MainForm_Functions.UpdateTagsMenu and
AddOrRemoveTagsToFromSelectedEntries provide Add Tag, Remove Tag and New Tag.
Add lists whole-database tags, disabling names already owned by every selected
entry. Remove enables only names owned by some selected entry. Inherited group
tags help discover names but do not count as entry ownership. History contributes
neither names nor ownership. The official operation calls CreateBackup and
Touch(true, false) only after an effective change; ancestors are untouched.

173 adds native entry_tags candidate mutation and its explicit-session IPC and
service contract. A lifetime/revision offer precedes persisted-preference flush;
the service retains copied IDs/names, epoch, active owner and page admission.
The native worker holds one operation permit and the persistence permit through
publication, rechecking lifetime/revision/writable status at execution. Only
effective own-tag changes create one full old version and apply existing count
and size limits. One candidate publishes the entire batch; publication failure
restores database, dirty/revision/time/cache and pending reload. No automatic
save, renderer password read, credential access, clipboard or system input.

Names are exact and case-sensitive. Adds preserve existing names/order/duplicates
and append each missing requested name once; remove deletes all exact occurrences.
Existing malformed tags are not silently normalized. Adds reject empty, NUL,
edge whitespace and comma/semicolon/tab names because storage cannot retain
those boundaries. Exact removal can still remove such nonempty raw names.
This intentionally differs from official StringToTags/NormalizeTags, which split,
normalize, deduplicate and naturally sort. Full .NET normalization/sort parity is
open. Empty/unchanged batches retain history, raw times, dirty and revision.

Admission caps requests at10000 IDs/128 names,4096 UTF-16 units/name,4096
existing/result names per entry,1Mi total inspected tag units and100000 database
entries/groups. All IDs and plans are checked before cloning. These finite tag
bounds do not prove a full database/history clone heap or CPU budget. Native
synthetic round trips/rollback/lifetime/persistence, official comparison, actual
component themes/locale/320px/keyboard and final combined gate are delegated to
the single verifier. No broad TODO is checked from implementation alone.
