# Compact previous-parent group action (unit 254, development, unverified)

GroupTree and every recursive GroupNode accept and forward optional
onpreviousparent(uuid, sourceRoot). Ordinary nonroot groups append one fixed
move-previous-parent leaf to the existing Rearrange cascade, using the localized
groupnode.movePreviousParent label and existing undo glyph. The four sibling
direction actions retain their existing metadata and behavior. The new leaf is
disabled for read-only state, missing callback/context or no current legal
previousParents target. The parent remains enabled when any of its five leaves
is enabled, so the sole child of its current parent can still return to a previous
parent. Root and bin/subtree menus do not add this action.

GroupReorderContext.previousParents maps source UUIDs only to currently legal
target parent UUIDs. The main helper owns existence, ordinary source/target,
nonroot, current-parent and self/subtree exclusions in the once-per-root
context. This menu layer performs no per-row tree traversal and does not change
group arrays or resolve parent names.

The new handler branch matches only the exact move-previous-parent ID. Existing
captured group/read-only/context/root/menu-owner checks execute first. The branch
then requires callback, writable ordinary nonroot source, a captured legal
previousParents target, the current exact enabled Rearrange parent and its
exact enabled child leaf before dispatching once with the captured UUID and
sourceRoot object. It does not extend either reorder/sort resolver or recursively
authorize arbitrary nested actions. Ordinary mutation/property actions still
require enabled top-level leaves, and the two read-only expansion exceptions
retain their separate fixed-leaf checks.

All existing menu/long-press context/root/group/owner source guards, expansion
completion/Set ownership, duplication and sorting code remain intact. A stale
menu cannot use a replacement context or root with the same UUID. Bin restore
and deletion remain in their existing branches. The main implementation owns
IPC/session admission, native previous-parent metadata changes, rollback,
persistence and current-root publication. No entry values, passwords or vault
keys are read, logged or persisted by this interface.

The pinned official xml-official-source archive was statically reviewed at
KeePass/Forms/MainForm_Functions.cs lines 6802–6971: GetPreviousParentGroupSafeI,
the group/entry Safe overloads, GetPreviousParentGroupCmdInfo,
ConfirmMoveToPreviousParentGroup and MoveToPreviousParentGroup. The group path
rejects root, missing/current/self/descendant or inadmissible parents, moves into
the prior parent and records the outgoing parent's UUID as PreviousParentGroup.
The official command also permits recycle-bin targets with a default-No
confirmation and can describe restore operations. This implementation's menu
scope is ordinary groups and targets outside the bin; recycling and restoration
continue through the existing Delete/Restore actions. It does not claim complete
official command or client parity.
MainForm.cs line 2728's group handler delegates to MoveToPreviousParentGroup(false).

Theme-token review reuses the existing bounded ContextMenu cascade and MenuItem
chrome, undo glyph, localized text, keyboard/access-key handling, child focus and
scrolling ownership. No new CSS, token, font, palette, control, row dimension,
dialog or extra top-level menu row is introduced. Both component style blocks
retain their baseline bytes. Actual appearance remains a later verifier task.

This owned three-file unit starts at Root 941122ab in a clean isolated worktree
for commit cherry-pick integration. Shared reference/TODO currency and the
native/DTO/helper/service/page implementation belong to the main task. Only
static source/diff review and owned Git whitespace checks are performed; no
product check, test, build, formatter, Cargo, rendering or official-client run is
performed. Earlier frozen acceptance batches do not expand to this feature.

The unified verifier should cover a source that is its parent's only child with
a valid prior parent; boundary direction actions plus new leaf/parent availability; missing
callback/context/target, current/self/descendant/bin targets and read-only sources;
exact/disabled/foreign/parent/dangerous nested IDs and repeated dispatch;
context/root/group/session/owner replacement, late holds and disconnect/rename
cleanup. Preserve expansion/duplication/sorting/property behavior and verify
captured-root dispatch, native rollback/persistence and outgoing-parent metadata.
Actual components need both locales, all themes, long labels and maximum text
settings, desktop/320px and short windows, cascade keyboard navigation, focus
restoration and scrolling. VM fixtures need the current derived Rearrange leaf
array, previousParents and callback seams while preserving production handlers
and ownership assertions. No broad TODO, runtime or visual acceptance is claimed here.
