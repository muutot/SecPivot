# Group subtree expansion (units250–251, development, unverified)

The selected group's menu gains Expand recursively and Collapse recursively.
Both target that group and every descendant; unrelated siblings retain their
flags. Root actions target every descendant while retaining the invisible root
anchor. Recycle-bin subtrees and save-fallback read-only sessions are supported.
Leaves disable both actions. Existing chevrons and the whole-tree toolbar remain.
Unit252 keeps the configured empty leaf recycle bin out of the scope, matching
the existing snapshot renderer that hides it. Its stored flag stays untouched;
visible nonempty bins and their descendants remain supported.

## Inspected official source

The existing pinned archive under `.workbuddy/todo-verification/xml-official-source`
contains `KeePass2.x-VS2022/KeePass/Forms/MainForm.cs::OnGroupExpand` and
`OnGroupCollapse`. The first calls `TreeNode.ExpandAll`; the second calls
`Collapse(false)` on a non-root node, or each root child. Both preserve TopNode
around BeginUpdate/EndUpdate. MainForm_Functions enables the two fixed menu
leaves for a selected group with descendants; the designer uses the same
recursive labels. Existing tree expand/collapse events store IsExpanded without
marking content dirty. Runtime WinForms event/scroll parity remains unverified.

## Nonsecret source and mutation contract

`group_expansion.rs` adds a readonly origin offer and selected-subtree mutation.
`group_expansion_offer({sessionId,expectedRevision})` returns only the original
revision and nonsecret session-lifetime token. It uses the existing active-origin
guard without a writable requirement. `set_group_subtree_expanded` accepts
`{sessionId,uuid,expanded,expectedRevision,token}` and returns
`GroupExpansionResult {changed,delta}`. changed counts flags actually changed;
delta is the existing groupsExpanded shape with every targeted UUID, desired
flag and complete persistence status. No entry fields, names, paths or secrets
are sent in new arguments/results. No setting, dependency or vendor patch is added.

The command retains caller/active-origin lifetime through the shared group/icon
worker and persistence permit. It validates origin again under the source lock.
The session resolves the source from the actual database, traverses raw child
IDs, validates matching parent membership, repeated/cyclic/missing links and
complete root reachability, and refuses pending history leases. Admission is
bounded to100,000 groups and a coarse five-second traversal deadline. The
configured bin's raw entry-ID iterator is checked only for emptiness to match
snapshot visibility. Entry values, histories, attachments and icon pools are
not read or cloned. This does not
claim a hard process allocation, CPU, serialization or arbitrary-depth UI bound.

All fallible domain validation and target-map construction precede flag writes.
An effective operation updates only is_expanded then bumps the session revision
once, invalidating cached/reload candidates without changing dirty, modifiedAt,
object timestamps, histories or content. A no-op retains revision/cache/reload
state; the complete target map still allows explicit local display correction.
Direct leaf calls, including a root containing only the hidden empty bin, return
an empty no-op. Revision overflow refuses before writes.
Read-only display state does not authorize any content edit or write-path bypass.
The existing KDBX save serializes these flags when the user later saves; this
action does not initiate saving or clear a pre-existing dirty state.

## Renderer ownership

`group-expansion.ts` builds bounded iterative preorder ranges once per root,
without reading any entry values or retaining one descendant list per node.
Duplicate IDs, sparse arrays, bad parent links and oversized trees fail closed.
Only the two fixed action IDs resolve; false is a valid collapse action, distinct
from null. planGroupExpansion admits a group with children, includes leaves in
its exact scope and excludes the virtual root from writes.

`vault.setGroupSubtreeExpanded` captures view/session epoch/revision, computes
the expected scope, obtains the nonsecret origin and checks it after each await.
Its response admission requires the exact complete UUID map/boolean values,
bounded changed count, revision+(changed>0?1:0) and persistence-status types before
applying the existing immutable tree delta. There is no settings flush because
this display action consumes no application preference. Browser preview uses
the same scope and non-dirty edit path; it is not native persistence evidence.

The page captures source root/proxy, view, epoch, permissions and request lifetime;
busy/reload/modal/close/disposal or newer publication invalidates completion.
After applying the raw store result it awaits tick and returns its own current
Svelte proxy root. GroupTree applies the local Set only for the matching request,
session, returned root and still-owned Set. Later chevron, reveal or toolbar
input wins over an older completion. Selection, browse scope and reveal remain
unchanged by completion. Compact fixed-leaf menus and read-only authorization
are described in GROUP-SUBTREE-EXPANSION-LAYOUT.md.

## Combined acceptance pending

Root has performed implementation and static review only. The sole verifier
should cover root/non-root/nested/bin/leaf scopes, mixed flags/no-ops/read-only,
exact delta/status/overflow, source/revision/lifetime/ABA/worker/caller controls,
hidden empty-bin/root-only scopes, invalid links/leases/count limits,
complete unaffected content/time/resource
preservation and disposable KDBX save/reopen. Execute the pinned official method
and TreeNode semantics with explicit boundary limits, preserving original failures.
Production service/page/menu tests and actual compiled components should cover
false/null resolver distinction, fixed enabled leaves, old context/menu/long-press
owners, proxy-root success and newer local input across locales/themes/narrow
and short windows. Real WebView/WinForms events/scroll/IME/platform/provider and
full-client behavior remain separate; no broad TODO is checked.
