# Find by tag166–168 (bounded composite verified)

Current bounded acceptance is recorded in `TAG-QUICK-EDIT-VERIFICATION.md`;
the implementation notes below retain their development chronology. Synthetic
frontend/native/command and actual-component evidence now passes. No broad TODO
is checked; native platform and complete cross-client parity remain open.

The pinned KeePass 2.59 `MainForm_Functions.cs` `UpdateTagsMenu` builds a
naturally sorted current-database tag menu with entry counts. `ShowEntriesByTag`
uses `PwGroup.FindEntriesByTag` recursively; `BuildEntryTagsDict` includes
group tags with zero entries and counts inherited entry tags. Disabled-search
groups, expired entries and the recycle bin are included in this explicit view.

`tag-views.ts` builds a snapshot-owned public-metadata index. Group/current-entry
tags and ancestor inheritance contribute; histories do not. Exact names remain
case-sensitive, with a duplicate tag counted once per entry. Empty names have no
action. Empty authoritative native arrays stay empty; legacy display strings use
the existing editable-tag fallback. No tag, field, database or setting is changed.

The iterative walk refuses cycles/reused group objects and incomplete resource
work. Limits are two million objects/pending frames, 512 distinct menu tags,
4096 tags per source list, 4096 UTF-16 units per name, one Mi-unit total tag input
and one million entry/tag associations. Refusal returns no partial index. These
finite counters do not prove wall-clock, total heap or native platform behavior.

Menu identities encode exact names as JSON and re-resolve the current snapshot
on dispatch. Literal quotes, spaces and separators do not become search syntax.
Unlike KeePass's `NormalizeTag` at selection, this view preserves anomalous
stored names until an explicit repair. Locale numeric ordering is the existing
frontend presentation convention, not complete .NET natural-sort parity.

167 connects the index to an exclusive transient result view. The page owns
the exact view/epoch/name and clears it on close, tab switch, invalidated epoch,
accepted advanced search, clear and explicit tree location. A missing tag or
refused replacement index matches nothing until cleared, never all entries.
Selection is reset on a new tag view. Deferred result focus requires the same
raw owner, current view/epoch and input-focus generation. Ordinary Quick Find
and remembered search options are independent.168 adds the shared Find submenu
and visible clear/status controls. No native command or configuration field is
added.168 exposes count/check state in the shared nested menu, with a disabled
empty/limit row. The toolbar's existing search field shows the active tag as its
placeholder/accessibility label and uses its existing clear button; the status
bar repeats the literal tag in the existing group-filter style. Typing a keyword,
selecting/locating a tree group or moving a group clears the tag mode. No CSS,
theme token, font, row metric or alternate settings primitive is introduced.
Batch tests,
official synthetic comparisons, actual component themes/narrow/keyboard and
source-change/refusal controls belong to the sole verifier. No TODO is checked.
