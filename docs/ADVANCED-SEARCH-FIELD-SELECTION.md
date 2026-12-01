# Combined search field scopes118–120 (bounded composite verified)

Bounded103–129 composite verification is complete. See
[ADVANCED-SEARCH-VERIFICATION.md](ADVANCED-SEARCH-VERIFICATION.md) for exact frozen
source/receipts,1061 distinct frontend tests,1405 fully exercised non-provider
native tests,24 actual-component scenes and68 official search cases with11
explicit differences. One full verify remains red; source-matched continuation
is recorded separately. Native WebView/platform and full official search remain
open. The scope lists below record the implemented and exercised design; their
original preparation requirements are historical, not outstanding product gates.
No broad TODO is checked.

The advanced-search dialog can explicitly combine its existing public field
scopes. The existing exclusive selector and all-fields default remain available.
Remembered and named options carry the selection without automatically activating
a query. Complete official password/history/dereference search remains open.

## Official reference and bounded matching

The read-only pinned KeePassLib/PwGroup.Search.cs::SrsmIsMatch independently tests
selected string values, tags, UUID and parent-group metadata and returns true
when any candidate matches. SearchParameters exposes simultaneous field flags.
SecPivot's new selection uses the same OR relationship between its available
public scopes, then applies its existing text inversion once to the whole match.

Each selected scope retains its existing text projection. Title/username/URL/
notes/group name/path are independent candidates; UUID retains separate raw and
validated uppercase compact candidates. The127–129 overlay uses separate public custom values and own/inherited tags. Selected scopes are never concatenated together,
so regex anchors and phrases cannot match across their boundaries. This does
not claim complete official per-tag/per-custom-value/field-name semantics.
The default legacy all-fields projection is unchanged.

An explicit empty selection matches no nonempty keyword before inversion. Empty
keywords disable only the text rule, so expiry/favorite/tag/quality filters still
work. Case, regex refusal, expiration and group-admission contracts retain their
existing behavior. The predicate normalizes selection and compiles text once;
needsGroupPath tells useEntryFilter to build paths only when selected, including
a combined selection. No hidden field, password, history, provider or IPC read
is introduced.

## Persistence and compatibility

AdvancedSearchQuery and general.lastUsedSearchOptions add optional fields arrays.
Missing/null fields retain the legacy field scope. A provided array is
authoritative, even if empty. Only the ten concrete public scope codes survive;
all, unknown codes and duplicates are removed in first-seen order. Normalization
constructs fresh arrays and never mutates input or default objects. A valid
explicit legacy field with no fields removes an old combination; an options
fallback with no replacement field retains a fresh normalized fallback selection.

Rust mirrors the optional array with container defaults and skips None during
serialization. Native array elements require strings; wrong JSON shapes retain
serde errors. Its normalization preserves explicit empty arrays and the same
finite/deduplicated order. The original field persists as the exclusive scope
or current focus cursor; when fields exists it does not control matching.
Automatic remembered options still whitelist away keyword/tag text. Named Save
remains the existing explicit user action.

## Dialog, keyboard and theme gate

Combine field scopes enables checkbox-style choices using the existing shared
RadioGroup chrome. Turning it on seeds the current exclusive scope; all seeds
the six original public scopes, excluding UUID/group metadata. Turning it off
uses the current focus cursor for the exclusive selector. No automatic filter
or preference write occurs until Apply; Cancel/unmount leaves settings untouched.
Load restores mode/selection locally. Save/Apply clone the array. Reset and Clear
restore the exclusive all-fields default and discard the combined selection.

RadioGroup's optional multiple mode uses role group with checkbox choices and
aria-checked. It keeps one Tab stop; arrows/Home/End move focus without toggling,
while native Space/Enter/click toggle only the focused choice. Single mode retains
its original radio selection and onchange contract. Only multi mode emits
onvalueschange. Disabled buttons and global focus/Escape ownership remain.
The mode button uses the dialog's existing compact toggle row and aria-pressed;
the explanatory text uses settings-note. No CSS declarations, metrics, palette,
font, theme aliases or replacement choice primitive are added.

## Verified combined scope

Actual prepared predicates and useEntryFilter tests cover OR/inversion, isolated
anchors/phrases, UUID/group path mixtures, zero/one/many selections, empty/invalid
regex and unchanged legacy queries. Strict normalization, array ownership,
caller fallback and frontend/native reload cover old config and null/invalid/
unknown/duplicate/empty selections. Complete named-search fixtures retain their
existing assertions with the required draft bindings/imports.

Actual dialog/RadioGroup checks cover mode switches, keyboard focus/checkbox
toggles, Apply/Cancel/Load/Save/Reset/Clear and external settings during a mounted
draft. Original single-mode consumers and three themes/two locales1280/320px are
included. One103–129 gate plus affected continuation includes the test-isolation
repair. Native WebView, full official SearchParameters and platform performance
remain open; no broad TODO is checked.
