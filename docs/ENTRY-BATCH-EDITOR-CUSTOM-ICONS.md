# Custom icons in a complete batch edit

The ordinary multi-entry editor now offers the same existing database icon
picker as single-entry editing. Choosing or cancelling stays in the local
draft. A touched custom selection sends EntryPatch.customIcon in the one final
onsaved batch patch, together with any other changed fields. No follow-up
setEntryIcon mutation, unchanged password read or configuration field is added.

## Native and browser contract

customIcon must resolve through the current database catalog and is mutually
exclusive with icon or clearIcon. The custom update preserves each target's
independent raw built-in fallback, rather than copying a primary entry's value
to the whole batch. Built-in 0..68 and clearIcon explicitly remove the custom
override. Omission preserves both icon values. Invalid catalog/selection/bounds
or any invalid target refuses before candidate mutation or partial publication.

resolve_entry_patch_icon and the existing full input resolver now use the same
metadata-only parts resolver. write_entry_icon preserves the complete prior
full-editor icon writer, and apply_patch_fields propagates its result. Native
update_entries validates unique targets and the icon before cloning, then uses
the existing effective-change probe, complete EntryTrack backup, history limits
and one candidate publication/rollback. Mixed batches leave equal targets'
complete native content, history and timestamps unchanged. Duplicate UUIDs
still apply once; no-op batches retain the existing snapshot/cache behavior.

The browser resolveEntryPatchIcon reuses strict catalog/bounds admission and
applies the existing icon writer on its cloned draft. All target IDs are checked
before editing; built-in/reset now clear custom overrides consistently with
native. Browser timestamps/history still have their existing preview limits.
The native update_entries command name, existing caller/session ownership and
publication contract are unchanged.

## Editor ownership and theme gate

The multi editor captures only its initial target UUID sequence. Icon source
admission requires nonempty unique bounded targets still present in the current
root, unchanged target sequence/revision, current session/epoch/path/root and
the existing save, secret-readiness, template/sequence, reload, close and
lifetime guards. Picker ownership additionally checks the exact picker,
revision, group and template operation. A stale callback cannot apply or close
a replacement picker; touched icons recheck source admission at final submit.

The same action Button and EntryIconDialog now serve both editor modes, with
the actual batch count. The original compact inline grid is preserved (33
representative glyph choices; all 69 numbered choices are in the shared picker).
A touched batch built-in is highlighted with the existing selected class.
No CSS, token, spacing, glyph size, modal hierarchy or management callback
changes. Two pre-existing chooser expectations are explicitly adapted for the
expanded multi capability; their remaining complete tests/assertions stay.

## Prepared evidence and integration

Four complete native groups use disposable synthetic KDBX/catalogs and the
real batch transaction: per-target fallback/mixed no-op/duplicate/history/reopen,
combined content/custom/history-retention/builtin/reset/reopen, complete invalid
catalog/pairing/bounds/target refusal, and full publication rollback. They are
included by the existing batch history fixture, whose original body is retained.

Two added complete editor-script groups cover local cancel/untouched/custom,
one final patch, no unchanged secret reads, builtin/reset and eleven stale
target/source/modal/lifetime refusals. Two complete service groups exercise
batch fallback/override semantics, all-target refusal and exact native command
forwarding. The complete actual helper/service/editor bodies are retained by
existing fixture loaders; none of these prepared cases has run here.

Root performs source/Git and static TypeScript AST review only, with no product
compiler, formatter, tests, build, Cargo or UI execution. This complete commit
is integrated with cherry-pick -x. The sole verifier accepts it with template
fallback and compact settings/layout repairs in the next assembled Main batch
and one build. Current icon/RPC freeze excludes these later bytes. No broad
TODO is checked from preparation.

## Later compact trailing action

The shared database-icon chooser now sits at the trailing right edge of the
final 9-column icon row inside `.icon-grid` for both ordinary and multi editing.
Multi editing keeps the same 33 representative choices, a 3-column trailing
slot and the existing apply hint below the grid. The batch draft, picker guard,
combined patch and picker markup contracts are unchanged.
