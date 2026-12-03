# Group properties

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Native10, frontend contract/service/page28, current complete command16 and official54/9/5 vectors cover one combined property candidate. The216 fieldless tagged choices are empty struct variants, rejecting extra payload fields.

Earlier 200–209 descriptions are historical; the following 210–215 continuation remains development awaiting separate acceptance.

The215 continuation connects inherited-tag viewing as a conditional shared
section, with a shortcut beside General own tags. Its source/tag choices and
full readonly values stay separate from the main editable property draft;
see GROUP-INHERITED-TAGS.md. Combined acceptance remains queued after197–209.

The214 contract adds raw tagged-ancestor provenance to the existing property
read, preserving separate own tags and bounded source UUID/name/tag lists.
It neither normalizes nor writes ancestor metadata. UI and combined acceptance
follow; see GROUP-INHERITED-TAGS.md for limits and official presentation bounds.

The212 continuation retains the canonical source UUID and adds readonly32-digit
uppercase Hex and24-character Base64 views, matching the pinned GroupForm
OnFormLoad UUID representation. The latter encodes the exact16 UUID bytes in
literal UUID text order; it does not apply .NET Guid mixed-endian conversion.
The bounded pure utility validates the canonical UUID, retains leading zeros
and uses no global encoder, clipboard, IPC or persistence. The actual offer's
UUID is used for virtual-root viewing. Both representations occupy one existing
full-width multiline mono TextField and never enter a property patch.

Root reviewed the pinned official GroupForm.cs UUID assignment and source only.
The sole verifier must compare independent known16-byte vectors with the pinned
PwUuid/ToHexString and Base64 implementations, including mixed case, all-zero,
all-FF and asymmetric bytes that detect endian swaps. Invalid canonical UUIDs
must refuse. Actual root/ordinary/readonly dialogs must preserve selectable
complete values, no-op patches and narrow/large-font containment. This unit
queues after197–209 and does not close complete GroupForm/platform parity.

The211 continuation opens readonly native property views from root, ordinary,
recycle-bin and recycled-descendant General/Auto-Type menu entries. GroupTree
and recursive GroupNode expose these entries only when the explicit native
allowReadOnlyProperties capability and corresponding callbacks exist. Existing
mutation entries stay disabled for readonly sources, and dispatch requires a
currently enabled action as well as its captured source and permission. Browser
preview keeps its reduced writable forms.

GroupPropertiesDraft captures readOnly alongside view/epoch/revision. Native
read admission now permits readonly sources; a permission change retires the
entire draft rather than converting an edited writable draft into a viewer.
Save separately requires both the captured writable mode and current writable
admission. Existing service and native write checks remain. Component accept,
icon open/apply and Custom Data remove/undo handlers also refuse readonly calls.
Text remains readonly and selectable, three-state controls are disabled, sections
and Custom Data pages/focus/selection remain usable, and the footer exposes Close.
Readonly mode has no Save or uncorrectable draft-validation warning.

An existing custom icon triggers the existing source-bound preview read after
the property read succeeds; it adds no write or new I/O type. Late previews and
errors cannot alter a replacement draft. Preview failure uses fixed localized
feedback. Only source/Git review has run for211; combined actual-component/menu/
page/service/native acceptance queues after197–209. Required coverage includes
readonly root/ordinary/recycled General/Auto-Type/Custom Data, selectable text,
cross-page browsing, forged write callbacks, zero publication/dirty/revision/
time changes, custom previews/failure/late close, permission changes both ways,
away-back/reload/close and writable regressions in five themes/two locales/320px.
No broad TODO is checked and native WebView/platform/full parity remain open.

The new get_group_properties and update_group_properties commands bind to the
explicit originating session, revision and lifetime. Virtual root resolves in
that Database; reads return the actual KDBX UUID/name, exact notes/own tag list,
raw nullable searching flag and both raw expiry flag/date. Navigation snapshots
and their approved root name do not acquire new fields. Reading does not change
the database and is permitted for read-only sources.

The nullable/omitted patch fields keep existing values. Name and notes are
literal, without implicit trimming; empty notes clear the override. Tags use
an explicit array preserving order/duplicates. Changed tags must fit the
existing writer's lossless ordinary-name boundary; unchanged legacy raw tags
are not rewritten. Searching explicitly selects inherit/enabled/disabled.
Expiry At requires a valid RFC3339 instant in UTC years1–9999 without a leap
second; invalid dates refuse the entire patch. Never disables an active flag
while retaining its dormant date; already inactive nullable flags remain raw.
Omitted expiry preserves both fields exactly, including dormant dates.

The fieldless expiry `never`, Auto-Type sequence `inherit` and icon `default`
choices accept only their `kind` member. They use zero-field Rust struct variants
so `deny_unknown_fields` rejects extra payload fields, including
`{ "expiry": { "kind": "never", "extra": 1 } }`,
`{ "autoType": { "sequence": { "kind": "inherit", "value": "ignored" } } }`
and `{ "icon": { "kind": "default", "index": 48 } }`. The accepted kind-only
objects and their mutation semantics remain unchanged. This repairs the actual
197–209 admission failure; the sole verifier owns the affected rejection checks.

The command shares the existing caller-owned OpenGuard/IconOrigin and single
icon-worker/persistence permits. Cancellation, source replacement/away-back and
revision changes refuse before worker mutation. The worker retains its permits
through actual completion. Writable state is required for mutations; pending
tracked history is refused before candidate cloning. Name is bounded to4096
UTF8 bytes, notes1MiB, tags4096 with4096 bytes each/1MiB aggregate, and database
group/entry counts100000 each. These are admission limits, not whole-process
memory/CPU/queue guarantees.

Native validates the entire patch and resolves its actual target before cloning.
An empty/effectively identical patch returns changed0 with no dirty/revision/time/
history/cache/pending-reload edits. A real change updates only the target's
requested metadata, modification/access time and existing use-count policy, then
publishes one candidate. Existing publication failure restores the complete
database/session/cache/pending reload. Children, entries/history, unrequested icons/fallbacks,
custom data, tree order and locations retain their original values. No password
or vault-master-key read, file operation or automatic save is introduced.

The pinned official GroupForm OnBtnOK assigns Name/Notes/Expires/ExpiryTime/Tags
and nullable EnableSearching after Touch(true,false). This implementation adds
same-value refusal and atomic publication. General editing now opens from normal
group and All entries root menus. Standalone icon/Auto-Type actions and complete
custom-data/GroupForm/platform parity remain separate open work.

The native page captures SessionView, session epoch, revision and group handle
before reading. A request generation rejects late reads after cancellation or
replacement; only the same draft can change loading/error/busy state. Removed
groups, permission changes/reload/close and changed revisions retire the draft. A successful
owned mutation may advance the revision before the page closes its own draft;
the busy guard prevents that success from being mistaken for external editing.
Service calls copy the entire patch and token/revision before any await, flush
settings strictly, repeat source admission and publish only at the captured
session epoch. Cancel never writes. Failed publication retains the same draft;
errors use fixed localized text without group values. No-op success has its own
unchanged message.

GroupPropertiesDialog displays the actual stored root name and UUID, literal
notes, tags, searching inheritance and Never/At expiry. It composes shared
ModalShell/TextField/RadioGroup/Button and settings row/label/note/warn chrome;
no CSS, token, metric or glyph is introduced. The keyed draft captures its initial
offer once. Unedited displayed tags/expiry never rewrite their raw source values,
including tag order/duplicates and subsecond or dormant dates. Edited local dates
must reproduce all requested calendar/time components, refusing normalized dates
and DST gaps; the service independently validates canonical UTC calendar values.
Only truly edited fields enter the patch. Inputs, actions and Escape close are
disabled while saving. Browser preview keeps the existing reduced metadata form
and does not fabricate native raw expiry or token/lifetime behavior.

Root reviewed sources, contracts and Git only. The sole verifier must cover raw
root UUID/name, literal/empty text, tags/order/lossless refusal, inherited flags,
active/inactive/dormant/date-offset/invalid expiry, combined changes/no-op,
readonly/missing/stale/away-back/queued cancellation, publication rollback and
disposable KDBX save/reopen. It queues after the frozen183–196 batch. No broad
TODO is checked; native WebView/provider and full client parity remain open.
The201 continuation also requires root/normal menu dispatch, loading/cancel/retry,
same-source and away-back behavior, forged/late callbacks, settings-flush failure,
patch copying, raw-display no-op, local date refusal and five-theme/two-locale/
1280/320px actual-component checks. Root did not run product checks or formatters.

The202 contract adds raw autoTypeSetting/autoTypeSequence and parent inheritance
values searchingInherited/autoTypeInherited/autoTypeInheritedSequence. It walks
the actual source's ancestors iteratively with cycle/missing/100000-node refusal;
nearest explicit flags and nearest nonempty sequence win. Root inherits enabled
flags and an empty group sequence, matching the pinned PwGroup methods. Sequences
are bounded to65536 UTF8 bytes without NUL. The autoType patch independently
chooses inherit/enabled/disabled and an inherit/override sequence; omitted values
keep the raw representation. Existing nullable/empty inherited sequences remain
raw on effective no-op; explicit nonempty strings preserve whitespace. General
and Auto-Type fields share the same whole-patch validation, one target touch and
atomic publication/rollback. DTO and nested patch copying cover the new members.

Ordinary and window-matched native group sequence resolution now tests literal
emptiness, matching the official Length>0 rule. Nonempty whitespace sequences no
longer silently fall through to a parent/global sequence. Entry and association
normalization are separate existing behavior. No sequence compilation, credential
lookup or OS replay occurs during property editing. The203 UI now edits these
fields. The sole verifier must exercise nullable/no-op/whitespace,
ancestor inheritance and combined general/Auto-Type rollback/save-reopen, plus
both runtime resolution paths. Complete AutoTypeForm/SprEngine/platform parity
remains open; no broad TODO is checked.

The203 editor switches between General and Auto-Type using the shared compact
RadioGroup. Its initial section is captured with the keyed page draft: the normal
properties menu opens General, and the normal/root Auto-Type action opens its
section in the same native editor. The existing browser Auto-Type form remains
the reduced preview. Root now has the same captured-source Auto-Type dispatch.
Changing sections retains all draft fields; saving combines edits in one patch.
Search and Auto-Type inheritance choices display the resolved parent enable
state. Default sequence separately chooses inheritance/override; inheritance
shows the exact nearest-parent sequence readonly, and an override is a literal
bounded multiline field. Toggling away and back retains the local override;
unchanged raw nullable/empty sequences are omitted. Empty overrides restore
inheritance. Save/busy/errors/cancel share the201 lifecycle, and all controls
reuse existing primitives without CSS/token/metric changes. The sole verifier
must cover all tri-state/sequence choices, both initial sections, tab retention,
combined patch/no-op, root/normal/late actions, Unicode/whitespace and actual
themes/locales/narrow keyboard controls. Sequence suggestions/wizard, unified
icon/custom-data editing and complete GroupForm/runtime parity remain open.

The204 native contract adds raw iconIndex/customIcon and an optional icon patch
with default/builtIn/custom choices. Reads retain the independent nullable built-in
fallback under a custom UUID; a legacy index outside0–68 remains readable within
u32, without implicit rewriting. Mutations reuse the exact shared group icon
resolver for all69 choices and existing-source UUIDs. Invalid/missing icons reject
the whole patch before cloning. Same raw choices, and absent IconID already
displaying builtin48, do not rewrite fallback even when another property changes.
Requested changes use existing group icon setters/reverse ownership in the one
general/Auto-Type/icon candidate. One touch/publication occurs; failed publication
restores all metadata/indices. TS validates/copies the new DTO and icon patch.
The standalone icon command keeps the same validation and behavior through the
shared resolver. No resource import/export or credentials are involved. The205
UI is connected; sole-verifier coverage requires default/all69/custom/fallback, combined
changes/no-op/refusal/rollback and disposable save-reopen. Complete GroupForm
custom-data/management/wizard/platform work remains open.

The206 contract adds a sorted customData list using the existing CustomDataEntry
value shape: exact string values, base64 binary values, absent values and raw
subsecond UTC modification timestamps. Empty strings, empty binary and absent
values stay distinct. Native checks at most4096 items,4096 UTF8 bytes per key,
1MiB per raw value and4MiB aggregate key/value bytes before projection. TS
copies each item, validates unique keys and mutually exclusive value kinds,
and checks canonical padded base64 with linear character/padding validation.
Opaque keys and string values are not trimmed or delimiter-parsed; existing
empty/whitespace keys can be selected exactly. No arbitrary value edit is added.

Optional customDataRemove contains at most4096 unique exact keys,4096 bytes
each and1MiB aggregate. Every key must exist in the originating target before
the candidate is cloned. Missing/duplicate/oversized selections refuse the
entire combined general/Auto-Type/icon/deletion patch. Omitted or empty removal
is no-op. Selected keys are removed only from that target's candidate map; all
unselected raw string/binary/absent values and timestamps, children, entries,
history and database-meta data remain unchanged. The same one touch, publication
and complete rollback applies. Service copying finishes before any await.

Pinned GroupForm clones CustomData at open, displays the key/value/last-modified
list, deletes selected items locally through OnBtnCDDel, then assigns the cloned
dictionary in OnBtnOK. This contract supports that draft workflow without
replacing an entire map. UI is the next unit. The sole verifier must cover exact
empty/whitespace/case/delimiter keys; absent/empty/text/empty-binary/binary/date
reads; count/byte/base64/kind refusal; copied arrays; selected and combined
deletion; missing/duplicate selections; no-op; readonly/stale/cancel/source
replacement; full rollback and disposable KDBX save/reopen preservation. Root
reviewed only source/contract/Git and did not run product checks. Full foreign
metadata/client/platform fidelity remains open; no broad TODO is checked.

The205 General section opens an owned nested EntryIconDialog with all69 choices,
existing custom previews and pending default reset. Applying the picker changes
only GroupPropertiesLocalDraft.icon; cancelling the picker retains the previous
choice, and cancelling the outer editor writes nothing. Outer Save combines the
changed icon with general/Auto-Type edits. A legacy/raw unchanged icon is omitted;
custom UUID identity is compared without changing its independent fallback.
Picker callbacks bind to the exact local instance and refuse after close/reopen
or while busy. The outer close/save and Escape cannot consume the nested picker;
shared ModalShell retains its topmost escape and focus ownership.

Previews load lazily when the picker opens, using the existing bounded read-only
native command. The page captures a separate request generation and the original
view/epoch/revision; late reads/finally cannot update another draft. Partial and
failed previews retain the existing unavailable/error behavior. Close and reopen
can retry a failed read, while successful same-source previews are reused.
Outer saving waits for the owned preview read to release the single native icon
worker, so it cannot collide with its own pending read. Metadata input can remain
editable during that read; cancellation is always available on the outer editor
once the nested picker is closed. No raw image/resource write or new I/O is added.
The16px button preview and all menus/grids compose existing primitives, tokens
and geometry without CSS. Sole-verifier coverage requires nested apply/cancel/
reset/late callbacks, lazy/partial/retry/source-retired previews, combined save
and actual theme/locale/320px/focus/Escape behavior. Unified custom-data, resource
manager return and sequence wizard/suggestions remain open.

The207 layout continuation replaces the original shared half-width field rows
with full-width long fields and compact1:2 short label/control tracks, stacked
below480px. Shared controls and existing spacing/theme tokens remain; the editor
uses the standard large ModalShell. Original draft, patch and nested-picker logic
are unchanged in that continuation. At207 the shell still included its footer
in scrolling;213 subsequently made the body the normal scroll region, retaining
the natural header/footer and outer scrolling only as a short-window fallback.
See GROUP-PROPERTIES-LAYOUT.md for source findings and delegated theme/locale/
narrow/short-viewport/focus acceptance. Root reviewed the non-overlapping layout
agent's change and Git whitespace only; no product or rendered check ran here.

The208 Custom Data section joins the same local General/Auto-Type/icon draft.
Its source list is the exact206 offer. At most32 keyed checkbox rows render per
page; selections persist across pages and section changes. Short text previews
are limited to96 UTF16 units, while the focused row has complete readonly key,
value and modification-time fields. Binary appears as a byte count and a complete
base64 value. Missing, empty string and empty binary are visibly distinct. Empty
keys use a label only for selection; the readonly key and deletion identity stay
literal. ArrowUp/Down/Home/End move row focus without toggling selection; native
button activation selects. Pagination remains transient and does not change
metadata. There is no automatic clipboard, download or external action.

Select page, Deselect all, Remove selected and Undo removals only change local
selection/pending keys. Removing entries updates the remaining list and keeps
other field drafts; Undo restores the exact originating list without rebuilding
values. Cancel discards all pending changes. The builder validates unique exact
source keys and the206 limits before adding a copied customDataRemove array.
Invalid selection refuses Save. One outer Save combines all requested fields in
the206 candidate; existing same-source/revision/busy/cancel and nested-picker
ownership remain. Controls and row callbacks refuse during saving/nested icons.
The entry/history/database metadata maps are never offered for deletion here.

The208 list reuses existing icon-manager checkbox chrome, semantic theme tokens,
4/6/2px gaps and14px check/plus glyphs; full-width207 fields, wrapping Button
actions and shared TextField display values without a new theme or primitive.
The sole verifier must exercise empty/text/binary/date display;32/33 and4096
rows; cross-page selection; page clamping after removals; keyboard focus/selection;
pending remove/undo/cancel; tab retention; invalid keys/limits; combined no-op/save/
refusal/rollback; busy/nested/source retirement; and actual five-theme/two-locale/
320px/short-viewport/large-text behavior. Root did not run product checks or
formatters. Full native WebView/foreign metadata/client/platform parity stays open;
resource management return and Auto-Type wizard/suggestions remain unfinished.
