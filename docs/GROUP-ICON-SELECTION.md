# Group icon selection190–194 (bounded composite verified)

Icon-management183–196 bounded composite acceptance is complete; see
`docs/ICON-MANAGEMENT-VERIFICATION.md` for frozen sources, retained original
failures and reviewed supporting-byte reuse. Coverage is1175 distinct frontend
cases,1451 fully exercised non-provider native cases plus ACL2,56 specialized
KeePass cases,11 complete icon-command groups and24 actual-component/Page
scenes/148 PNGs with four manual inspections. Full pinned official method/library
bodies execute69 enum/11 rename/4 depth65 deletion/2 import/partial import/9
filename vectors (4 filename agreements/5 explicit differences). All29 canonical
stages have composed passing evidence; the only full verify remains RED. No
broad TODO is checked. Real native WebView/OS/IME/input/provider/SAF/system picker,
full .NET/GDI+/client parity and whole-process/arbitrary-depth limits remain open.
Earlier development notes below are historical;197 onward is a separate batch.

The204 development shares this command's existing icon resolver with the atomic
group-property transaction. The standalone command's selection/refusal/no-op/
fallback/publication behavior is unchanged; the property editor's icon patch is
separate queued acceptance. See GROUP-PROPERTIES.md.

The native set_group_icon_selection command accepts a real group UUID, nullable
EntryIconSelection, expectedRevision and the session-lifetime token from the
existing quick-edit offer. Built-in IDs cover all69 icons; custom UUIDs must name
an existing icon in the originating database. Null removes the raw icon override.
The190 contract initially excluded virtual root. The197 development now resolves
that handle to the admitted database's real root and adds a reachable row action;
see ROOT-GROUP-ICON-SELECTION.md for its separate pending evidence.

The caller owns OpenGuard through completion. IconOrigin rejects cancelled,
closed, replaced and switched-away/back sources before the worker mutates the
database. The command uses the same single icon-worker semaphore and persistence
permit as catalog, import, export, rename and delete. Actual worker completion
releases both permits even when the invoking future is abandoned.

The native group_icons module validates before cloning a private candidate.
Same raw icon selection, and absent IconID already displaying builtin48, return
changed0 without dirty/revision/time/history/index/pending-reload changes.
Effective changes touch only the target group's icon and modification/access
metadata. The existing native setter retains an independent built-in fallback
under a custom UUID and maintains current group reverse references. Descendant
groups, entries, their history, names, tags, settings and custom-icon bytes remain
unchanged. Candidate publication restores the complete session on failure.

vault.setGroupIconSelection copies scalar requests before awaiting the native
offer or strict settings flush. Session epoch, active source and page predicate
are checked before and after each await. Offer token and reply counts/revisions
are validated before publishing the returned snapshot. Browser demo accepts
built-ins/reset with the existing demo mutation path; custom selection is native.
The previous setGroupIcon API remains available to existing callers.

The pinned KeePass GroupForm.OnBtnIcon initializes IconPickerForm with all
PwIcon.Count choices and stores both ChosenIconId/ChosenCustomIconUuid. OnBtnOK
touches the group and assigns both values. This implementation retains the
fallback and adds same-value refusal; it does not claim full GroupForm parity.

Root performed source/contract/ownership and Git review only. Sole-verifier
coverage remains required for all69/custom/reset, same-value/raw fallback,
readonly/invalid/missing/old sources, queued caller cancellation, publication
failure, untouched descendants and real disposable KDBX save/reopen. Native
WebView, provider and complete official-client behavior remain open.

## Picker and management return191

The existing group Change icon action now opens EntryIconDialog with the group
title, description, all69 built-in choices and existing custom images. A Use
default icon action changes only the local draft; Apply then sends null. Cancel
after reset still writes nothing. The displayed default for an absent group icon
is48. Browser demo retains builtin/reset choices; the custom manager launcher is
native. Existing entry dialogs retain their original title, buttons and behavior.

The page captures a reactive group draft with real UUID, view, session epoch and
revision at open. GroupFlow carries a copied selection and revision to the new
service, checking exact draft/UUID and source before send, result, toast and busy
cleanup. A busy group dialog refuses close/reset/selection/manage/arrow actions.
Stale-source or removed/readonly-group effects discard the old draft. A successful
write closes only its own dialog; late callbacks cannot close or clear a new one.

Management uses an explicit group return mode and captured groupUuid, without
entry UUIDs. Import/rename/delete update the shared catalog and revision. Returning
checks the original view/epoch and surviving group, rebuilds previews from the
current snapshot and seeds the latest pending selection or surviving fallback.
Closing the manager does not apply the pending icon; the group picker Apply action
is the only final icon write. Standalone management continues to close directly.

Shared ModalShell/Button/settings chrome and the existing compact keyboard grid
are reused. No CSS, token, glyph or metric is introduced. Shared footer wrapping
is being repaired by the designated repair agent; actual themes/locale/320px and
four-button layout evidence remains delegated with the complete group workflow.
Read-only seven-format previews are connected in192–193; see
docs/CUSTOM-ICON-PREVIEWS.md. Full group-editor parity remains separate open work.

194 retains a pending default-reset choice when opening and returning from the
manager. The local folder48 preview stays distinct from sending null on Apply;
Cancel after reset/manage still writes no icon. A newly imported UUID replaces
the pending reset with that explicit custom draft. No persisted field or native
contract changes; source/identity and runtime evidence remain delegated.
