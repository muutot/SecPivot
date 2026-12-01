Advanced-search133–135 development (unverified): keyword/tag conditions enforce
4096 UTF-16 units and NUL refusal; terms retain128. Invalid JS regex refuses even
under Exclude. The dialog explains failures and disables/guards Apply without
writing options or replacing the current filter. Native has its separate bounded
engine gate; public JS regex has no new CPU deadline. Existing note/warn/Button
primitives add no CSS/token. See docs/ADVANCED-SEARCH-INPUT-VALIDATION.md; this next
batch is outside frozen103–129 and its earlier inverted-regex-failure oracle.

The130–132 next batch adds native Password scope, Search history and Expand
field references; see docs/NATIVE-ADVANCED-SEARCH.md. This development is outside
the frozen103–129 verification version and remains unverified.

# Advanced-search options103–129 (bounded composite verified)

Bounded103–129 composite verification is complete. See
[ADVANCED-SEARCH-VERIFICATION.md](ADVANCED-SEARCH-VERIFICATION.md) for exact frozen
source/receipts,1061 distinct frontend tests,1405 fully exercised non-provider
native tests,24 actual-component scenes and68 official search cases with11
explicit differences. One full verify remains red; source-matched continuation
is recorded separately. Native WebView/platform and full official search remain
open. The scope lists below record the implemented and exercised design; their
original preparation requirements are historical, not outstanding product gates.
No broad TODO is checked.

Combined public field selection118–120 is described in
[ADVANCED-SEARCH-FIELD-SELECTION.md](ADVANCED-SEARCH-FIELD-SELECTION.md).
Opt-in quoted/negative terms121–123 are described in
[ADVANCED-SEARCH-TERMS.md](ADVANCED-SEARCH-TERMS.md), verified in the103–129 composite batch.
Field-name metadata/matching124–126 is described in
[ADVANCED-SEARCH-FIELD-NAMES.md](ADVANCED-SEARCH-FIELD-NAMES.md), verified in that same batch.
Independent public custom/tag values and selection actions127–129 are described
in [ADVANCED-SEARCH-VALUE-BOUNDARIES.md](ADVANCED-SEARCH-VALUE-BOUNDARIES.md),
verified in the same103–129 composite batch.

Advanced search restores the last applied field scope and filter switches when
opened without an active query. An existing current-view query always wins;
remembered settings prepare the dialog and never automatically activate a filter
on startup, unlock or database open.

## Official reference and bounded behavior

Read-only local KeePass2.x-VS2022 sources were inspected:
`KeePass/App/Configuration/AceSearch.cs` defines LastUsedProfile/UserProfiles;
`KeePass/Forms/SearchForm.cs` restores LastUsedProfile and records the profile
on close. `KeePass/App/Configuration/AppConfigEx.cs::RemoveSensitiveInfo` removes
last search text during config serialization and restores it afterward.

SecPivot remembers options on Apply, keeping Cancel and unmount free of writes.
It additionally excludes tag-condition text from automatic persistence. Its
default all-fields scope remains unchanged; complete KeePass SearchParameters,
XPath/history/password/dereference modes,
last-canceled-profile behavior and client interoperability are not claimed.
Explicit named saved searches retain their existing deliberate Save behavior.

## Settings contract

`general.lastUsedSearchOptions` contains only:

| Field                | Default | Values                                                                       |
| -------------------- | ------- | ---------------------------------------------------------------------------- |
| field                | all     | all/title/username/url/notes/tags/custom/uuid/groupName/groupPath/fieldNames |
| fields               | absent  | optional finite concrete scope array; overrides field when present           |
| regex                | false   | boolean                                                                      |
| matchAllTerms        | false   | boolean; dormant while regex is enabled                                      |
| caseSensitive        | false   | boolean                                                                      |
| exclude              | false   | boolean                                                                      |
| onlyExpired          | false   | boolean                                                                      |
| excludeExpired       | false   | boolean                                                                      |
| ignoreGroupSearching | false   | boolean                                                                      |
| onlyFavorites        | false   | boolean                                                                      |
| requireQualityCheck  | false   | boolean                                                                      |

TS utilities construct fresh whitelisted objects and normalize strict booleans
with a normalized caller fallback. Unknown properties, including text/tags,
are dropped before store publication and persistence. Rust has an independent
container-defaulted struct with identical fields. Old configs default safely;
invalid field strings normalize to all; wrong JSON types retain serde errors.
Native serialization cannot emit unknown input properties. No new command,
vault schema, credential field or search-value fetch is introduced.

The existing settings debounce/flush/native response/cross-window normalization
path persists these options. Saving options is separate from applying a query;
there is no disk-write promise before results appear. Reset-all settings restores
the options with the rest of the normal defaults.

## Dialog behavior and theme gate

The mounted dialog captures the current query or saved options once. With no
current query, keyword/tags start empty. Named Load changes only the local draft;
Apply stores the finite options and applies the complete current-view query.
Reset field scope and switches restores local defaults while retaining keyword
and tags; Cancel discards that draft. Clear filters clears the view and resets
remembered options. External setting updates do not overwrite an open draft.

A bilingual note explains automatic retention and its text boundary. Reset uses
the shared field Button inside the existing block; the note uses settings-note.
No CSS, token, color, density, font or modal/focus implementation changes.

## Verified combined scope

The designated verifier exercised defaults/old-config reload, strict
bool/field fallback, fresh object ownership, unknown text/tags stripping,
ConfigStore save/reopen and the actual frontend store across reload/storage
updates. Checks cover current query precedence, no automatic active filter, Apply,
Cancel, named Load, draft Reset and Clear without keyword/tag persistence.
Actual mounted-dialog controls are covered in three themes, both locales and
1280/320px, including keyboard focus/Escape and existing named-search actions.
The combined gate and affected continuation were used without per-switch builds. Product checks and final formatting have source-matched composite evidence. Native WebView and complete KeePass search semantics
remain open; no broad TODO is checked from the new config field alone.

## Case-sensitive matching106 (bounded composite verified)

The official SearchForm switches ComparisonMode between InvariantCulture and
InvariantCultureIgnoreCase. SecPivot adds a false-default caseSensitive flag to
AdvancedSearchQuery, native named-query config and finite last-used options.
The existing prepared predicate uses exact String.includes when enabled and
lowercased matching otherwise; its RegExp uses empty flags versus the previous
i flag. Existing tag-condition parsing is unchanged. Unknown/nonboolean input
does not enable this new option during normalization.

The keyword-options row adds one existing compact toggle with aria-pressed and
bilingual labels. Named Load/Save, Apply and local Reset all carry the flag. No
new CSS/token, password read, backend matching command or automatic query-text
persistence is introduced. JavaScript casing/code-unit/regular-expression
semantics differ from complete .NET invariant collation/Regex; those differences
remain explicit. The combined scope covers plain/regex case modes,
empty/invalid/exclude behavior, Unicode boundaries, legacy defaults, native
reload and actual UI controls. The complete saved-search handler fixture supplies caseSensitive and retains
its original assertions.

## Exclude expired107 (bounded composite verified)

KeePass SearchParameters.ExcludeExpired defaults false; PwGroup.Search captures
one UTC instant and excludes enabled expiry dates at or before it. SecPivot
adds a false-default excludeExpired flag to current/named queries and finite
last-used options. It is independent of quickFindExcludeExpired and only acts
when the advanced query is applied.

The prepared predicate captures one millisecond instant for every result. A
valid entry.expires date decides expiry using <=; missing/invalid dates fall
back to the existing snapshot expired boolean, matching the existing public
Quick Find fallback. Only-expired now uses that same date-aware predicate, so a
valid future date is not hidden by a stale snapshot flag. Both filters precede
text/exclude matching and work with an empty keyword. This does not add an
automatic periodic re-search or native hidden-value read.

The existing toggle row adds Exclude expired using existing chrome and bilingual
labels. Turning either expiration mode on clears the other. A deliberately
contradictory saved/programmatic query preserves both true values and returns no
entries until changed; normalization does not silently rewrite filter intent.
Load/Save/Apply/Reset/Clear and native config round-trips carry the new switch.
The combined scope covers exact-boundary/offset/future/invalid/missing
dates, stale flags, contradictory/empty queries, independent Quick Find settings,
strict defaults/normalization and actual narrow UI keyboard/toggle interactions.
The complete saved-search handler fixture supplies excludeExpired and
caseSensitive while retaining the original behavior controls.

## Explicit search-disabled group admission109 (bounded composite verified)

KeePass SearchForm's Ignore group settings checkbox inversely sets
SearchParameters.RespectEntrySearchingDisabled (default true). PwGroup.Search
checks the effective inherited entry/group searching state before matching.
SecPivot adds an inverse false-default ignoreGroupSearching switch to current
and named advanced queries and the finite last-used options.

The existing useEntryFilter consumes the snapshot's whole-tree resolved
group.enableSearching. It bypasses this admission check only for an advanced
query with ignoreGroupSearching exactly true. Quick Find and ordinary browsing
retain their existing behavior. The candidate subtree remains the existing
selected scope; this option does not bring excluded recycle-bin groups into All
entries or mutate any saved group, inheritance state or Auto-Type policy.
Text/case/expiration/quality/tag filters continue to apply after admission.

The compact toggle row reuses existing chrome with bilingual labels and
aria-pressed. Load/Save/Apply/local Reset/Clear and native config round-trips
carry the switch; no automatic active query, secret read, new IPC or CSS is
added. The combined scope exercises actual useEntryFilter against inherited
disabled/enabled descendants, direct/All/subtree scopes, false/string/true
admission, empty/current advanced conditions and unchanged Quick Find behavior,
with strict persistence and actual dialog interactions. Its complete saved-search
handler fixture supplies the ignoreGroupSearching draft binding.

## UUID field scope112 (bounded composite verified)

KeePass SearchParameters.SearchInUuids defaults false and PwGroup.Search matches
PwEntry.Uuid.ToHexString. SecPivot adds UUID to the existing exclusive field
RadioGroup rather than expanding the default all-fields scope. This only reads
the public snapshot identity and does not open a vault or resolve field values.

The prepared matcher first tests the original displayed identity. If it does
not match, a32-hex identity after removing hyphens also uses its uppercase compact
form. These are separate matching candidates, preserving anchored regex
semantics; the original displayed dashed form is an enhancement. Invalid
non-UUID legacy/demo identities keep only their original text. The existing
case-sensitive, exclusion and all other filters still apply. The text/regex
matcher is prepared once and allocates no candidate array for ordinary fields.

Both TS field whitelists and native named-query/last-used normalization accept
uuid; existing default all remains unchanged. The shared scope RadioGroup adds
a bilingual UUID choice with its original keyboard/wrapping behavior and no
CSS/token change. The combined scope covers raw/dashed/compact/uppercase
identities, anchored regex, case/exclude modes, invalid legacy identities, field
isolation, old/default/fresh persisted configs and actual keyboard selection
at1280/320px. Full hidden-value KeePass search and native WebView remain open.

## Parent group name and full path115–117 (bounded composite verified)

KeePass SearchParameters.SearchInGroupNames/SearchInGroupPaths default false.
PwGroup.Search matches the entry's actual ParentGroup.Name and
ParentGroup.GetFullPath("\n", true). GetFullPath preserves root and empty names;
it is distinct from SecPivot's existing root-excluding display path.

SecPivot adds groupName/groupPath to the explicit field RadioGroup. The prepared
predicate accepts optional SearchGroupContext with the actual candidate group's
public name and path. Missing context supplies empty text; field isolation,
case/exclusion/regex and other entry filters retain their existing contracts.
The default all-fields scope does not include group metadata.

useEntryFilter reads the current snapshot once and supplies one context per
candidate group. Only a query selecting groupPath builds the separate cached
root-inclusive newline path index. A depth-first children walk preserves empty
names and avoids entry-by-entry ancestor lookups; a replaced immutable snapshot
root invalidates the WeakMap cache. Existing display paths, tree scope, search
admission and recycle-bin exclusion are independent. No secret value or parent
UUID is used to infer the path, and no new IPC or vault schema is added.

Both TS field whitelists and native named-query/last-used normalization accept
the new codes. The shared RadioGroup adds bilingual labels without CSS, tokens,
metrics or a replacement primitive. The combined scope executes actual
useEntryFilter and path utility for root/direct/nested entries, duplicate and
empty names, stale parentUuid, snapshot rename/move replacement, scope/admission,
newline anchored regex and case/exclude behavior. Checks cover ConfigStore reload,
strict field fallback, Apply/Cancel/Load/Reset/Clear and actual three-theme,
two-locale1280/320px selection/overflow. Complete composable fixtures supply
the buildSearchGroupPathIndex import seam and preserve their full bodies.
Product checks and final formatting have sealed composite evidence;
native WebView and full official search semantics remain open.
