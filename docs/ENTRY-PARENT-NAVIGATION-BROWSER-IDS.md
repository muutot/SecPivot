# Browser parent navigation (283 development)

The bundled browser demo uses opaque IDs such as grp-web and ent-proton.
The strict UUID ownership context used by entry move/previous-parent operations
therefore cannot admit those demo entries for the read-only Locate in tree action.

Entry-parent-navigation.ts now defines a minimal read-only navigation context
and builds a browser-only ownership copy from the complete bounded group
preorder. It retains only root identity, group IDs and entry-to-group IDs.
Opaque IDs are case-sensitive, nonempty, at most128 characters and contain no
ASCII controls or DEL. Sparse arrays, duplicate IDs in either namespace,
wrong group/entry ownership and group/entry count overflow reject the whole
context. The existing traversal validates child-parent relationships and limits
pending work. Passwords, field values, previous-parent metadata, history,
search permissions and expiry are not inspected.

Page chooses this context only in its browser branch. The native branch and
the planner's omitted-context default still use the existing strict UUID
context. All entry mutation planners continue to use that strict context.
Ctrl+G, the tree locate button and the captured Search menu leaf now share
the browser ownership planner. Root entries still select the root header with
an explicit root browse scope; readonly, recycle-bin and disabled-search group
entries can reveal their actual current group without a write or IPC.

The existing raw publication/root/revision/view/epoch/selection guards,
menu reauthorization and delayed reveal generation/query guards remain in
place. Navigation retains search/advanced query, expiry/metadata report owners
and entry selection. The Page style block is byte-identical to282 and this fix
adds no markup, settings or menu rows. Earlier272–273 browser support notes
were source intentions; the bundled opaque-ID path is implemented by283.

Root performed static diff, ownership and documentation review only. The sole
verifier owns formatting, type/build, complete helper/Page behavior and actual
demo Ctrl+G/button/menu checks in the next assembled274–283 batch. Include
root/bin/readonly/disabled-search groups, malformed topology/IDs, source and
selection ABA, repeated collapse/reveal, report/global-result retention and
both widths/themes. Original257–273 evidence remains separately frozen.
No broad TODO is checked and product/visual acceptance remains pending.
