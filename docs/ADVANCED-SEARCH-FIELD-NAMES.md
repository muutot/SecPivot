# Search field names124–126 (bounded composite verified)

Bounded103–129 composite verification is complete. See
[ADVANCED-SEARCH-VERIFICATION.md](ADVANCED-SEARCH-VERIFICATION.md) for exact frozen
source/receipts,1061 distinct frontend tests,1405 fully exercised non-provider
native tests,24 actual-component scenes and68 official search cases with11
explicit differences. One full verify remains red; source-matched continuation
is recorded separately. Native WebView/platform and full official search remain
open. The scope lists below record the implemented and exercised design; their
original preparation requirements are historical, not outstanding product gates.
No broad TODO is checked.

An explicit Field names scope searches actual present standard and visible custom
field names. It works as an exclusive scope or with combined public scopes and
quoted/negative terms. The default all-fields projection and default six public
scopes do not expand automatically.

## Official reference and metadata contract

The read-only pinned KeePassLib/PwGroup.Search.cs::SrsmIsMatch independently tests
each string key when SearchParameters.SearchInStringNames is enabled. SecPivot
matches each eligible key independently, preserving anchored regex and phrase
boundaries rather than concatenating names into one string.

The existing native build_entry publishes stringFieldNames/string_field_names
alongside the masked entry DTO. It collects and sorts entry.fields keys only.
Present Title/UserName/Password/URL/Notes keys and visible nonempty custom names
are eligible, including keys whose value is empty, protected or linked. Other
reserved internal metadata keys and empty custom names remain excluded. This
is a bounded visible-field implementation; the full official key domain remains
open. It uses the same public custom-name policy as the existing snapshot.

The new projection never calls value.get or resolves linked values; existing
snapshot reads and masking are unchanged. No password, OTP seed, field value,
history, keyfile or master key is added to the DTO. The array is always serialized,
even when empty, so a native entry with no eligible keys cannot fall back to
invented standard names. Full snapshots use build_entry. Lightweight favorite/
group-expansion deltas retain the existing snapshot metadata; they do not carry
rebuilt entries. TS declares it optional for older/browser snapshots.

Legacy/browser fallback infers canonical standard names only from own public
title/username/password/URL/notes properties and existing customFields names.
hasPassword alone cannot establish key presence. An authoritative empty native
array remains empty. Fallback cannot prove full native key-presence parity.
The matcher drops malformed nonstring names rather than interpreting them as
field values. It never reads the optional browser password to obtain its name.

## Search, persistence and UI

fieldNames joins the central TS field whitelist and native field validation.
Named queries and finite last-used selections persist it through the existing
normalization/reload contract. Concrete field selections now have ten scopes;
all remains a legacy exclusive sentinel and is removed from explicit arrays.
No keyword/raw custom name is automatically persisted by this new scope.

Plain/regex matching ORs independent names; case mode and one global inversion
retain the prepared contract. Term mode gives each name an independent candidate
for positive AND/negative absence, mixed with other selected scopes. No history
search or hidden-value read is added. Expiry/favorite/tag/quality and actual group
admission are applied through the existing entry-filter pipeline.

The shared compact RadioGroup adds bilingual Field names and a settings-note
explaining canonical names such as UserName and internal-key exclusion. It uses
the existing exclusive/checkbox mode, focus handling and wrapping. No CSS,
dimension, font, palette, theme token, route or command is added. Apply/Save/Load/
Reset/Clear/Cancel retain existing draft and persistence ownership.

## Verified combined scope

This source is covered with terms121–123 in the103–129 composite verification.
Native tests exercise present/missing/empty standard fields, protected/linked/
custom names, internal reserved keys, empty custom names, stable sorting and
always-serialized empty arrays. Snapshot checks confirm that no new values enter
the DTO and actual native save/reopen preserves eligible key presence. Lightweight
favorite/group-expansion deltas retain existing entries and metadata. The
independent official corpus records internal/empty-name exclusions as differences.

Actual prepared/useEntryFilter tests cover anchored name regex, per-name phrase
isolation, case/exclude/term mixtures, legacy fallback and field isolation.
Frontend/native tests exercise strict named/last-used arrays, defaults, reload
and array ownership. Mounted dialog checks cover Apply/Cancel/Load/Save/Reset/
Clear and keyboard/theme/locale behavior at1280/320px. Existing fixture assertions
remain, with completed public DTO/import seams. Native WebView, complete official
strings and real-vault performance remain open; no broad TODO is checked.
