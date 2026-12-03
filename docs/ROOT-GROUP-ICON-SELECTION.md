# Root group icon selection197 (bounded composite acceptance)

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Native root/sentinel69-icon/custom/default/no-op/rollback and disposable save/reopen execute; actual root Shift+F10/Page and five-theme dialog scenes are included.

Development descriptions below are historical implementation notes; pending-verifier statements describe the original pre-acceptance state.

The existing All entries row now exposes Change icon by context menu or the
Context Menu / Shift+F10 keys. It opens the shared group picker with all69
built-in choices, existing custom icons, local default reset and native icon
management return. That standalone picker's Apply is its final group icon write; Cancel keeps the
database unchanged. The row retains its name, height, count and browsing scope.
An explicit root icon uses the existing group glyph mapping or custom image at
the row's13px icon size; an absent override keeps the existing grid glyph.

The scalar set_group_icon_selection contract accepts the virtual root handle
in addition to real group UUIDs. Native resolves root through the admitted
originating Database before looking up its group. Existing lifetime/revision,
writable, icon/persistence-worker and candidate-publication gates remain in
force. A missing group or foreign custom icon is rejected before mutation.
Root receives the same same-value, default48, fallback, time and rollback
semantics as other groups; entries and descendants are not edited.

Snapshots now project the actual root's effective built-in/custom icon using
the same mapping as ordinary groups. The virtual UUID and approved root display
name stay unchanged; no DTO field, application setting or KDBX schema is added.
The service admits only the exact root sentinel or a syntactically valid UUID,
and retains copied request, origin, settings-flush and result-publication checks.

The201/203 root menu also opens General/Auto-Type sections of the source-bound
group-property editor. Its205 nested icon picker updates only that editor's
pending icon; the outer property Save publishes the combined candidate. Cancel
retains the database. See GROUP-PROPERTIES.md for this separate queued scope.

The root menu has a unique component owner and captures the current root object
and session ID plus its permission. Replacement, permission changes, competing menus and destruction
retire it; dispatch checks the captured source and closes its menu before
opening a picker. The root menu exposes no deletion or movement operation.
The211 native capability allows readonly General/Auto-Type inspection and
guarded long press while Change icon remains disabled. Dispatch requires a
currently enabled action and unchanged captured permission; browser readonly
rows retain the previous unavailable-menu behavior. See GROUP-PROPERTIES.md.
The page retains its captured view/epoch/revision/draft checks, including
management return, busy callbacks and stale-source retirement.
The199 development adds guarded touch long press and zero-coordinate placement;
see GROUP-MENU-LONG-PRESS.md for its separately queued evidence.

Theme gate: this uses ContextMenu/MenuItem, EntryIconDialog, the existing
13px icon slot and palette glyph. No CSS, theme token or layout dimension is
added. Built-in glyph aliases remain existing application mappings; this does
not claim the original KeePass bitmap set or complete GroupForm parity.

Root performed source and Git review only. The sole batch verifier must cover
real-root and sentinel selection, all69/custom/reset/no-op behavior, imported
root icon snapshots, read-only/stale/away-back sources, publication rollback,
disposable KDBX save/reopen, context-menu keyboard/ownership and actual
themes/locales/320px. This queues behind the frozen183–196 batch and does not
change its recorded source. Native WebView/provider and full client parity
remain open; no broad TODO is checked.
