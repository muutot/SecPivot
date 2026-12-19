# Entry quick edit176–183

The176–182 bounded acceptance is recorded in TAG-QUICK-EDIT-VERIFICATION.md;
synthetic frontend/native/command and actual-component evidence is composed.
The only original full verify remains red; no broad TODO is checked.

183 adds native dormant built-in preservation under custom icons across modeled
XML/current/history/groups, setters, merge/restore/exchange and raw custom
removal. See docs/CUSTOM-ICON-FALLBACK.md for the changed APIs and pending proof.
This and later183–196 work are excluded from the frozen166–182 acceptance.

182 connects Quick Edit/Icon to an independently keyed EntryIconDialog and
setEntriesIcon. The first captured selected entry supplies the initial effective
icon, matching official OnEntryMassSetIcon. The dialog shows each distinct
built-in glyph once, using the first KeePass index that maps to it, with the
existing compact glyph plus its real index number, and existing native custom
UUID/image choices. All69 standard KeePass indices (0–68) remain valid stored
selection values. Custom icon capture accepts at most512 UUIDs, rejects parsed
UUID aliases and non-PNG/empty/malformed-base64 data URLs, and bounds each URL to
4Mi characters and the aggregate to16Mi. It rejects the entire custom list on
failure while retaining standard choices; this is a rendering admission bound,
not proof of valid decoded PNG dimensions or native image management.

Each radio grid retains a Tab stop, including a missing initial custom icon.
Arrows/Home/End move within the grid using its current CSS columns. A pending
focus transfer requires the same generation, connected original group and
unchanged original focused button. Explicit Apply copies the scalar selection;
Cancel does not invoke a mutation. UUID/view/epoch/revision and callback draft
identity prevent stale dialogs from acting on another selection/session.
Native success retains the selected entries, while color retains its official
deselection policy. Shared settings labels/notes, ModalShell and Button plus
existing entry-editor colors/radii/30px cells/16px images preserve the theme
pattern; the numbered built-in choice grid uses responsive44px minimum columns.
Actual component keyboard/theme/narrow, native save-reopen/rollback, official
comparison and the combined gate remain delegated. No broad TODO is checked.
The shared picker's built-in options come from KEEPASS_ICON_CHOICES (one
first-occurrence index per distinct glyph); native validation still accepts
all69 indices, and the deduplicated choice labels/focus targets keep their real
KeePass indices.

181 adds source-bound set_entries_icon for all69 standard KeePass indices
(0–68) and existing database custom UUIDs. Missing/invalid custom icons and
unknown/out-of-range selection shapes reject; parsed UUIDs deduplicate. Native
same effective icon is inert, including absent native icon already displaying
default0. Actual changes use one complete history version/limits and candidate
publication with native icon setters; custom blobs are not uploaded/replaced or
deleted. Service copies the nested scalar selection before async admission.
At181 the native model stored one effective Icon enum. The166–182 bounded
current/direct-history reverse-index repair now has passing evidence in
docs/CUSTOM-ICON-HISTORY-INDEX-REPAIR.md. Development183 retains a separate raw
builtin beneath custom UUIDs;184–194 adds management/group/file/preview paths;
195–196 adds pending leases and complete stored resource paths. These later
changes remain unverified until the next assembled batch; see
docs/CUSTOM-ICON-FALLBACK.md, docs/CUSTOM-ICON-MANAGEMENT.md and
docs/RESOURCE-HISTORY-PATHS.md. Full native/platform/client parity remains open.

180 adds EntryColorDialog with a real HTML RGB picker through existing
TextField(type=color), a strict hex field, Standard reset and independent keyed
draft. Empty means Standard; invalid hex never becomes a clear request. Trimmed
valid hex is uppercased on acceptance. Cancel writes nothing; stale source
view/epoch/revision retires the dialog, and IME Enter cannot submit. The page
captures scalar color and UUIDs before async offer/strict-flush. Both color
inputs, ModalShell/Button and settings-row/label/note/warn reuse shared theme
metrics without CSS/token changes. Native picker/WebView behavior and actual
themes/locale/320px/keyboard evidence remain delegated with the combined batch.

179 connects the four pinned presets and Standard under Quick Edit/Background
Color, with native source guards and a single scalar/captured operation. On a
current successful color result, selection clears as in the official client so
the background is visible, including same-value requests; errors retain it.
Expiry retains selected metadata. Custom Color captures the current entry's
color and an independent UUID/view/epoch/revision draft;180 supplies its dialog.
Colors are entry data, not theme tokens; menus reuse existing palette/edit/clock
icons and MenuItem primitives without CSS. Actual theme/keyboard checks are pending.

178 adds native set_entries_color with the same source/persistence transaction.
Only null (standard color) or exactly #RRGGBB is accepted; invalid values reject
without changes. Native RGB equality skips same-value targets and preserves
their absent/raw metadata/history, while effective targets receive one complete
backup and Touch(true, false). Neither foreground nor stored fields/attachments
are rewritten. Shared service mutateQuickEntries retains copied IDs/scalar args
and source admission for both expiry and color; the wire commands stay explicit.
The four official presets are #FFCCCC/#CCFFCC/#99CCFF/#FFFF99. Custom RGB and
standard clearing are supported by the native contract; menus/dialog follow.

177 connects shared Quick Edit menu rows for Expire Now and Never Expire, with
desktop/writable/busy/reload/close/source guards. Menu-open UUIDs, revision,
view and epoch are copied into one raw operation owner before any async work.
Current result metadata refreshes selection and reports changed/no-op distinctly;
old callbacks/finally cannot affect a newer tab or operation. Existing clock/edit
icons, MenuItem/access keys and all theme/viewport metrics are reused; no CSS
or app preference is added. Native and actual-component verification is pending.

Pinned KeePass 2.59 MainForm_Functions.SetSelectedEntryExpiry captures UTC minus
one second. Expire Now explicitly backs up and touches every selected entry,
including already expired entries. Never Expire skips records already disabled,
and only sets Expires=false; the dormant original expiry date survives. Both
use CreateBackup/Touch(true, false), leaving ancestor metadata unchanged.

176 implements these native semantics, one captured native UTC instant per
batch, parsed UUID deduplication and up-front validation. Active records changed
to Never retain their original date; already-disabled/absent flags remain exact
and no-op batches preserve dirty/revision/history/time/cache. Expire Now remains
an explicit operation even for an already-expired entry. Full prior versions
and both history limits use existing tracking/retention. One candidate publishes
the entire batch and publication failure restores the complete session.

The new entry_quick_edit_offer and set_entries_expiry commands require explicit
sessionId, expectedRevision and native lifetime token. A worker permit and the
persistence permit last through execution/publication; startup rechecks source
and writable status. The service captures IDs/epoch/view admission before its
offer and strict persisted-setting flush, then commits only to that epoch. No
renderer password read, auto-save, credentials, clipboard or system input.

Requests cap10000 IDs and100000 database entries/groups before cloning. These
object bounds do not prove full clone/history heap or CPU limits. Native raw
date/flag preservation, history/attachment rollback/save-reopen, complete command
persistence/cancellation, official comparison, actual menu keyboard/theme and
the final combination gate remain delegated. No broad TODO is checked.

## Current/direct-history custom-icon reverse index repair

The166-182 repair refreshes current/direct-history custom-icon owners through
existing tracked-edit and age/count/size/delete reindex calls, without removing
pool objects or changing group references. See
docs/CUSTOM-ICON-HISTORY-INDEX-REPAIR.md for retained failure and affected
verification requirements. Integration retains the183 independent built-in
fallback and186 unreferenced icon pool; nested-history path identities and
pending tracked-snapshot icon leases remain separate open work.
