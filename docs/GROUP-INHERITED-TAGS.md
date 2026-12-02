# Group inherited tags214 (development, unverified)

The existing source-bound property offer adds inheritedTags, an ordered list of
tagged ancestors with their actual UUID, raw name and exact own-tag array.
The existing iterative parent walk omits untagged groups and reverses the result
into root-to-parent order. The viewed group's own tags stay separate; descendants,
siblings, entries and history do not contribute. Root has no ancestors.

Each source name and tag is bounded to4096 UTF8 bytes. The complete offer admits
at most4096 inherited tags and1MiB of ancestor name/UUID/tag bytes, including
duplicate and empty tags. Source traversal retains its100000-node/cycle/missing
refusal. Failure rejects the whole offer without publishing a partial list.
TypeScript copies every source/tag array and refuses unknown fields, sparse
arrays, duplicate source UUIDs including case variants, the viewed group's own
UUID, empty source tag lists and all byte/count violations. The shared own-tag
validator also now rejects sparse holes.

This extends the readonly get_group_properties result without a new command,
setting, persisted KDBX field or write path. Reading does not touch time, use
count, dirty, revision or caches. Inherited values never enter the own-tag patch;
no source names/tags are included in errors or logs.

The pinned official GroupForm calls TagUtil.MakeInheritedTagsLink with its
parent. That method collects ancestor sources, displays them root-to-parent and
normalizes its aggregate count and display lists using StrUtil.NormalizeTags.
This endpoint deliberately exposes raw boundaries, order and duplicates for
inspection; it does not claim official culture-dependent sorting or normalized
count parity. Names and actual UUIDs identify duplicate-named sources; full
official path rendering remains outside this unit.

Root reviewed the pinned GroupForm/TagUtil/PwGroup bodies and current source/Git
only. UI follows in215. The sole verifier must exercise root/deep ancestry,
untagged gaps, duplicate names/tags/case, empty/whitespace/separator/newline tags,
own/sibling/descendant exclusion, readonly/nonmutation, malformed DTOs, exact
count/UTF8/aggregate bounds and cycle/missing/source/revision refusal. Disposable
KDBX save/reopen must preserve raw own and inherited values. Independent official
vectors must record source membership/order agreement and normalization/full-path
differences. Acceptance queues after197–209; no broad TODO is checked.
