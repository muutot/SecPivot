# Compact group duplication interface (unit 247, development, unverified)

GroupDuplicationDialog accepts the captured group name, subtree entry count,
onconfirm(EntryDuplicationSettings) and onclose. The count is descriptive and may
be zero; an empty group still has a usable confirmation action. Group names and
counts use localized groupDuplication.title/desc strings, and the two footer
actions use common.cancel and groupDuplication.confirm.

The dialog follows EntryDuplicationDialog directly: ModalShell size="small"
with scrollable content and Escape close, the shared copy icon, shared
EntryDuplicationOptions and shared Button footer actions. Each opening takes
an independent copy of the current duplication preferences. Option changes
remain in that draft, Cancel only calls onclose, and Confirm passes a separate
copy to onconfirm. No local preferences or vault data are written by the dialog.

GroupTree and every recursive GroupNode forward optional onduplicate(uuid).
A normal, nonroot group menu adds one enabled-top-level-leaf candidate with ID
duplicate, the localized groupnode.duplicate label and existing copy icon.
Missing callback omits the row; read-only state, missing context or ineligible
UUID disables it. Root menus, recycle-bin groups and groups inside the bin omit
duplication. GroupReorderContext.duplicateEligible is supplied by the main
implementation and excludes the root, bin subtree and ancestors containing a
bin, using the single context computed for the current root. Menu construction
does not add a per-row subtree walk.

The existing menu and long-press source identity checks from unit 243 remain
intact: captured group, read-only state, active owner, reorder context and its
separate root object are checked before dispatch and during hold cancellation.
The duplicate branch is reached only after the shared enabled top-level leaf
check. It rechecks callback, bin exclusions, captured context/root, nonroot UUID
and duplicate eligibility before calling onduplicate once. Repeated callbacks,
foreign IDs, a parent ID or a dangerous duplicate ID nested inside Rearrange
cannot bypass ordinary leaf authorization. Only the four fixed reorder IDs
retain their separate, guarded nested authorization.

Theme-token review reuses the existing small modal, option rows/toggles, button
chrome and context-menu row layout. There is no new CSS, token, palette, spacing,
font, raw control, extra column or additional modal nesting. The two existing
group component style blocks remain unchanged. Shared ModalShell and option
text wrapping own constrained-window scrolling, focus and long localized text.

The main implementation owns page source/session/read-only admission, counting,
dialog lifetime, native duplication, persistence and refreshed-tree publication.
This interface layer neither reads entry values nor logs or persists passwords
or vault keys. The menu's enabled state is an affordance, not final native
mutation authorization.

Only static source/diff review and owned-file Git whitespace checks are run for
unit 247. Product checks, tests, builds, Cargo, formatter and rendering are left
to the subsequent unified verifier. Frozen units 231–239 and the earlier
240–244 batch are not changed or used to claim acceptance of this later unit.
The main task owns shared reference/TODO currency updates after integration.

The unified verifier should cover ordinary/empty/nested groups, root/bin/bin
ancestors, missing callback/context and read-only property exceptions; current
enabled top-level versus disabled/nested/foreign/parent IDs; old
context/root/group/session/owner replacement and late long presses; independent
option drafts and unchanged settings on Cancel; zero and large subtree counts;
both locales and all themes with long group names, maximum configured text,
320px width, short windows, modal focus, Escape, keyboard menu entry and scrolling.
The group-menu-ownership VM fixture also needs current context eligibility and
duplicate callback seams while preserving production handlers and ownership
assertions. No fixture or visual acceptance is claimed here.
