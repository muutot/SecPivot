# Group inherited tags214–215 (development, unverified)

The215 viewer opens through General's inherited-tag shortcut or its conditional
shared section. It is absent for groups with no tagged ancestors. Existing
portaled Select controls choose the ancestor source and stored tag; previews
are limited to96 UTF16 units, while readonly TextFields display the complete
source name, actual UUID and selected tag. Previous/next Buttons and an ordinal
status provide direct tag traversal. Only one complete tag field is mounted,
keeping large valid lists out of the General layout. Empty tags are identified;
duplicates, whitespace/newlines and raw boundaries remain independently selectable.

GroupInheritedTags captures the copied original list and owns only source UUID
and tag index. It has no IPC/writer/parent mutation callback. Each tag callback
requires its still-active source object and an in-range safe integer. Busy and
nested icon ownership disable navigation. Section changes do not reconstruct
the main property draft or merge ancestors into own tags. The viewer works in
writable and readonly property modes and uses existing full-width10px/6px grids,
wrapping actions, TextField/Select/Button and theme labels/notes.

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
only. UI is connected in215. The sole verifier must exercise root/deep ancestry,
untagged gaps, duplicate names/tags/case, empty/whitespace/separator/newline tags,
own/sibling/descendant exclusion, readonly/nonmutation, malformed DTOs, exact
count/UTF8/aggregate bounds and cycle/missing/source/revision refusal. Disposable
KDBX save/reopen must preserve raw own and inherited values. Independent official
vectors must record source membership/order agreement and normalization/full-path
differences. Acceptance queues after197–209; no broad TODO is checked.
The215 actual-component/page gate also covers conditional section/General
shortcut, root omission, duplicate-named source identity, first/last/empty/long/
duplicate tags, source-change index reset, forged stale/invalid/busy callbacks,
selectable complete raw values, four-section narrow wrapping, dropdown focus/
Escape/scroll and main editable-draft retention. Test both languages, all five
themes,320/1280px, maximum configured text and up to4096 valid choices. This is
development evidence only; complete official path/normalization and native
WebView/platform acceptance remain open.
