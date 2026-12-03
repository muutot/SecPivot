# Group name sorting (units 248–249, development, unverified)

The native group menu has two fixed actions: sort direct subgroups, or sort
subgroups recursively. The root menu supports the same actions. The selected
group itself, its parent position and entries are unchanged. Sorting is explicit,
does not create an application setting and does not automatically save the vault.
It preserves group names, notes, tags, custom data, icons, search/Auto-Type flags,
expansion, UUIDs, previous parents and all object/history timestamps and values.

The implementation follows the locally inspected pinned official source:
MainForm.OnGroupSort/OnGroupSortRec and MainForm_Functions.SortSubGroups call
PwGroup.SortSubGroups, using PwGroupComparer and StrUtil.CompareNaturally.
On modern Windows the official NativeMethods.StrCmpNaturally calls
StrCmpLogicalW. Native SortName prepares owned NUL-terminated UTF-16 keys and
uses that same API. Names with NUL or more than4,096 UTF-8 bytes refuse before
candidate publication; empty names remain valid. The8MiB admitted original
name-byte budget and100,000 object limits prevent unbounded metadata admission.
These are explicit local limits, not assertions about the whole official client.

On other platforms the fallback compares cached Unicode lowercase text and
ASCII numeric runs with exact significant length/lexical comparison. Numeric
runs do not overflow or round through floating point. This deliberately does
not reproduce all .NET culture collation or its very-long-number double parsing;
official comparisons must record those differences. Stable equal keys preserve
source sibling order, including case/numeric-equivalent ties. Windows API sort
order can depend on the installed OS; full platform/version parity remains open.

VaultSession::sort_groups checks source revision/lifetime/writability, pending
history leases and database object totals on the actual database. A raw-ID walk
checks source reachability, missing groups, repeated/cyclic membership and a
malformed root without dereferencing unknown child/parent handles. Root selection
is allowed; the configured bin and descendants are refused. Recursive planning
skips the configured bin subtree and sorts only ordinary children. If a bin is
among the selected siblings, its physical slot is retained when ordinary names
are reordered, and the renderer's existing bin-last policy remains. This differs
from official sorting that includes the bin in the name comparator.

The planner caches nonsecret name keys, computes all changed exact sibling
permutations before cloning, and applies them through Database::reorder_groups
on one private candidate. Unchanged permutations do not enter the plan. Direct
mode affects only the selected sibling list; recursive mode can reach sortable
descendants even when the selected group has only one direct child. changed is
the number of group child-lists actually changed, not the number of moved rows.
All effective changes publish once with revision+1 through the existing complete
candidate rollback. No change returns changed=0 with original dirty/revision/
modified/cache/reload semantics. This no-op policy is a local enhancement over
the official unconditional dirty update after an admitted nonempty sort.

A five-second deadline is checked during traversal/planning and after each
completed sort and candidate preparation. One sort comparison sequence or a
database clone cannot be interrupted by that check; no hard whole-process CPU,
heap or history-content bound is claimed. Candidate refusal leaves the source
unpublished. Current entries, histories and resource pools are never read for
keys or changed by sorting. Other existing transaction/platform limits remain.

The sort_groups command accepts {sessionId,uuid,scope,expectedRevision,token},
where scope is children or recursive, and returns EntryQuickEditResult
{changed,state}. capture_icon_origin, final source admission and the shared
group/icon worker and persistence permits are retained through the blocking job,
including caller abandonment. No preference or entry value is passed over IPC.
vault.sortGroups admits only the fixed scope, captured active owner/epoch, valid
quick-edit offer and strictly flushed settings. It checks bounded integer changed
and exact revision+(changed>0?1:0) before committing at the source epoch.

The page binds each busy operation to view/epoch/revision/root/request identity,
rejects close/reload/read-only/disposal changes and compares the raw store result
at completion. It reports changed/no-change without changing a newer selection
or issuing a late reveal. Browser callbacks are unavailable and provide no native
persistence evidence. GroupReorderContext computes sortAvailable once in reverse
preorder from actual children, excluding bin membership. Direct mode needs two
ordinary children; recursive mode needs such a list here or in a normal descendant.
Fixed menu authorization is in GROUP-NAME-SORTING-LAYOUT.md. Existing compact
menu/CSS/tokens are reused, without a new dialog or sorting preference.

The primary thread performs implementation, static source/diff review and Git
integration. Product/formatting/native/official/KDBX/actual-component evidence
belongs to the single verifier in a later frozen batch. No broad TODO is checked.
Pending acceptance includes natural numeric/empty/case/Unicode/long-name vectors,
stable ties, direct/recursive/root/bin behavior, changed counts and exact no-op,
full metadata/resource preservation, KDBX save/reopen, rollback/retry, strict
configuration and stale origin/worker/permit controls, production service/page
ownership, menu fixed-leaf/old-context/long-press guards and actual components
across locales/themes/320px/short windows. Preserve all original failures and
record portable collation/bin/no-op differences in official comparisons.
