//! Entry-level merge of the local vault with its remote counterpart
//! (官方同步·条目级合并).
//!
//! UUID matching, current last-modification comparison, deleted-object tracking
//! and group/icon merge come from the keepass crate's `Database::merge`. This
//! module owns complete-content history union and enforces SecPivot's
//! recycle-bin rule (回收站排除): bin contents never take part in the merge.
//! They are detached from both clones first, and the local bin is reattached
//! afterwards. A detached bin object that collides with an object the merge
//! kept active is resolved by timestamp: the newer change wins (deletion vs.
//! edit), and a winning deletion is recorded in `deleted_objects` so it
//! propagates on later merges. After the final tree and local bin are restored,
//! absent-object deletion info is unioned from both original inputs, retaining
//! the latest concrete timestamp even when neither copy contains the object.

use super::helpers::recycle_bin_id;
use chrono::NaiveDateTime;
use keepass::db::merge::{MergeError, MergeEventTarget, MergeEventType};
use keepass::db::{Entry, EntryId, Group, GroupId, History, Icon, Times};
use keepass::Database;
use std::collections::{HashMap, HashSet};

/// A bin entry detached for the merge, remembered with the group it hung
/// under inside the bin. All current/historical binaries are restored from
/// the immutable original local database after metadata is reattached.
struct DetachedEntry {
    id: EntryId,
    parent: GroupId,
    entry: Entry,
}

/// A bin subtree group detached for the merge. Only content fields are
/// reused — child id lists are rebuilt by re-adding groups/entries.
struct DetachedGroup {
    id: GroupId,
    parent: GroupId,
    group: Group,
}

#[derive(Default)]
struct DetachedBin {
    /// Parent groups come before their children, so reattach works top-down.
    groups: Vec<DetachedGroup>,
    entries: Vec<DetachedEntry>,
}

/// The merge-relevant timestamp of a detached bin object: when it was moved
/// into the bin (the deletion time), falling back to the last content edit
/// for legacy bins without a move stamp.
fn bin_change(times: &Times) -> Option<NaiveDateTime> {
    times.location_changed.or(times.last_modification)
}

/// The merge-relevant timestamp of an object that stayed active: the latest
/// of its last content edit and last move.
fn active_change(times: &Times) -> Option<NaiveDateTime> {
    times.last_modification.max(times.location_changed)
}

/// KeePass assigns the content winner's ordinary time metadata, while the
/// independent relocation pass owns LocationChanged. Copy optional values
/// exactly, rather than filling them from the older destination or taking max.
fn assign_content_times(dest: &mut Times, source: &Times) {
    let location_changed = dest.location_changed;
    dest.clone_from(source);
    dest.location_changed = location_changed;
}

/// Creation and expiry date/enabled identify entry content, as in KeePass's
/// comparison with IgnoreLastAccess. Access/usage/move bookkeeping and history
/// do not identify a content version.
fn content_diverged(a: &Entry, b: &Entry) -> bool {
    if version_times_diverged(&a.times, &b.times) {
        return true;
    }
    !a.content_eq(b)
}

fn version_times_diverged(a: &Times, b: &Times) -> bool {
    a.creation != b.creation || a.expiry != b.expiry || a.expires != b.expires
}

/// The crate ignores creation and expiry in its equal-current-time comparison. Capture
/// candidates before it changes winner timestamps, then reject only those still
/// divergent and present after group/entry deletion decisions have completed.
fn collect_equal_time_version_conflicts(dest: &Database, source: &Database) -> Vec<EntryId> {
    source
        .iter_all_entries()
        .filter_map(|entry| {
            let local = dest.entry(entry.id())?;
            let time = entry.times.last_modification?;
            (local.times.last_modification == Some(time)
                && version_times_diverged(&local.times, &entry.times))
            .then_some(entry.id())
        })
        .collect()
}

/// Group equality in the crate also discards ordinary Times. Apply the same
/// content conflict policy to matched groups, including the root, after bin
/// exclusion. Access/usage and independent relocation remain bookkeeping.
fn collect_equal_time_group_conflicts(dest: &Database, source: &Database) -> Vec<GroupId> {
    source
        .iter_all_groups()
        .filter_map(|group| {
            let local = dest.group(group.id())?;
            let time = group.times.last_modification?;
            (local.times.last_modification == Some(time)
                && version_times_diverged(&local.times, &group.times))
            .then_some(group.id())
        })
        .collect()
}

/// Capture the older current version in either direction. The crate does not
/// consider creation/expiry when deciding whether to back up a destination version.
/// Exact timestamp/content deduplication after merge avoids duplicate backups.
fn collect_losing_versions(dest: &Database, source: &Database) -> Vec<(EntryId, Entry)> {
    fn walk(
        group: keepass::db::GroupRef<'_>,
        source: &Database,
        losers: &mut Vec<(EntryId, Entry)>,
    ) {
        for entry in group.entries() {
            if let Some(remote) = source.entry(entry.id()) {
                if let (Some(local_time), Some(remote_time)) = (
                    entry.times.last_modification,
                    remote.times.last_modification,
                ) {
                    if local_time != remote_time && content_diverged(&entry, &remote) {
                        let mut loser = if local_time > remote_time {
                            (*remote).clone()
                        } else {
                            (*entry).clone()
                        };
                        loser.history = None;
                        losers.push((entry.id(), loser));
                    }
                }
            }
        }
        for child in group.groups() {
            walk(child, source, losers);
        }
    }
    let mut losers = Vec::new();
    walk(dest.root(), source, &mut losers);
    losers
}

/// Own history union outside the dependency's pass: it substitutes the epoch
/// for missing dates and deduplicates without expiration. Take both originals
/// after binary canonicalization; prepared leases keep their payloads alive.
/// Source-only entries keep their history for the ordinary creation branch.
fn take_shared_histories(
    dest: &mut Database,
    source: &mut Database,
) -> Vec<(EntryId, Option<History>, Option<History>)> {
    let ids: Vec<_> = source
        .iter_all_entries()
        .filter_map(|entry| {
            let local = dest.entry(entry.id())?;
            (local.history.is_some() || entry.history.is_some()).then_some(entry.id())
        })
        .collect();
    ids.into_iter()
        .map(|id| {
            let local = dest
                .entry_mut(id)
                .and_then(|mut entry| entry.history.take());
            let remote = source
                .entry_mut(id)
                .and_then(|mut entry| entry.history.take());
            (id, local, remote)
        })
        .collect()
}

/// Union versions by timestamp AND complete content, including creation/expiry and
/// canonical attachment IDs. A shared timestamp does not identify a version.
/// Timestamp buckets avoid comparing every unrelated pair in large histories.
fn union_history(entry: &mut Entry, extra: impl Iterator<Item = Entry>) {
    let mut versions: Vec<Entry> = Vec::new();
    let mut buckets: HashMap<Option<NaiveDateTime>, Vec<usize>> = HashMap::new();
    let original = entry.history.take().unwrap_or_default();
    for mut snapshot in original.get_entries().iter().cloned().chain(extra) {
        snapshot.history = None;
        let bucket = buckets.entry(snapshot.times.last_modification).or_default();
        let duplicate = bucket.iter().any(|&index| {
            let existing = &versions[index];
            !content_diverged(existing, &snapshot)
        });
        if !duplicate {
            bucket.push(versions.len());
            versions.push(snapshot);
        }
    }
    versions.sort_by_key(|snapshot| std::cmp::Reverse(snapshot.times.last_modification));
    entry.history = Some(History::from_entries(versions));
}

fn push_losers_into_history(dest: &mut Database, losers: Vec<(EntryId, Entry)>) {
    for (id, loser) in losers {
        if let Some(mut entry) = dest.entry_mut(id) {
            union_history(&mut entry, std::iter::once(loser));
        }
    }
}

/// keepass 0.13.22 omits tags when it creates a source-only group. Its
/// subsequent equality check then rejects the group it just created. Clear
/// only those tags in the temporary source clone; the merge log determines
/// which created/updated groups receive the original tags after success.
/// Existing groups keep their tags here, including equal-time divergence.
fn prepare_new_group_tags(dest: &Database, source: &mut Database) {
    let mut pending = vec![source.root().id()];
    while let Some(id) = pending.pop() {
        let Some(group) = source.group(id) else {
            continue;
        };
        pending.extend(group.groups().map(|child| child.id()));
        if dest.group(id).is_none() {
            if let Some(mut group) = source.group_mut(id) {
                group.tags.clear();
            }
        }
    }
}

/// Snapshot a bin entry's complete content/version tree before detaching it.
fn snapshot_entry(db: &Database, id: EntryId, parent: GroupId) -> Option<DetachedEntry> {
    let entry = db.entry(id)?;
    Some(DetachedEntry {
        id,
        parent,
        entry: (*entry).clone(),
    })
}

/// Recursively snapshot a bin subtree group (parents before children).
fn snapshot_group(db: &Database, id: GroupId, parent: GroupId, bin: &mut DetachedBin) {
    let Some(group) = db.group(id) else { return };
    let group_clone = (*group).clone();
    let child_groups: Vec<GroupId> = group.groups().map(|g| g.id()).collect();
    let child_entries: Vec<EntryId> = group.entries().map(|e| e.id()).collect();
    bin.groups.push(DetachedGroup {
        id,
        parent,
        group: group_clone,
    });
    for entry_id in child_entries {
        if let Some(entry) = snapshot_entry(db, entry_id, id) {
            bin.entries.push(entry);
        }
    }
    for child_id in child_groups {
        snapshot_group(db, child_id, id, bin);
    }
}

/// Detach the recycle-bin contents (direct entries + whole subgroup trees)
/// from a database clone, returning everything needed to reattach them.
/// The bin group shell itself stays in place. Detachment uses the
/// non-tracking `remove`, which does not record `deleted_objects`.
fn detach_bin(db: &mut Database) -> DetachedBin {
    let mut bin = DetachedBin::default();
    let Some(bin_id) = recycle_bin_id(db) else {
        return bin;
    };
    let (entry_ids, group_ids) = match db.group(bin_id) {
        Some(group) => (
            group.entries().map(|e| e.id()).collect::<Vec<_>>(),
            group.groups().map(|g| g.id()).collect::<Vec<_>>(),
        ),
        None => return bin,
    };
    for entry_id in &entry_ids {
        if let Some(entry) = snapshot_entry(db, *entry_id, bin_id) {
            bin.entries.push(entry);
        }
    }
    for group_id in &group_ids {
        snapshot_group(db, *group_id, bin_id, &mut bin);
    }
    for entry_id in entry_ids {
        if let Some(entry) = db.entry_mut(entry_id) {
            entry.remove();
        }
    }
    // `GroupMut::remove` cascades: nested entries/groups go with the top one.
    for group_id in group_ids {
        if let Some(group) = db.group_mut(group_id) {
            group.remove();
        }
    }
    bin
}

/// Whether `parent` sits inside a dropped snapshot subtree.
fn snapshot_ancestor_dropped(
    bin: &DetachedBin,
    dropped: &HashSet<GroupId>,
    mut parent: GroupId,
) -> bool {
    loop {
        if dropped.contains(&parent) {
            return true;
        }
        match bin.groups.iter().find(|g| g.id == parent) {
            Some(group) => parent = group.parent,
            None => return false,
        }
    }
}

/// Resolve collisions between detached bin objects and objects the merge
/// kept active, then reattach the surviving bin contents. For a collision
/// the strictly newer timestamp wins: a newer local deletion removes the
/// active object from the merged tree (recorded in `deleted_objects` so it
/// propagates); a newer remote edit drops the bin copy (and, for groups, its
/// whole snapshot subtree). Exact ties keep the active edit: resurrecting an
/// entry the user can see and re-delete beats silently dropping an edit.
fn restore_bin(dest: &mut Database, bin: DetachedBin, original: &Database) -> Result<(), String> {
    let mut dropped_groups: HashSet<GroupId> = HashSet::new();
    for snap in &bin.groups {
        let Some(active_time) = dest.group(snap.id).map(|g| active_change(&g.times)) else {
            continue; // not active in the merged tree — nothing to resolve
        };
        let bin_time = bin_change(&snap.group.times);
        if bin_time > active_time {
            if let Some(mut group) = dest.group_mut(snap.id) {
                // GroupTrack::remove records deleted_objects (deletion wins).
                let _ = group.track_changes().remove();
            }
        } else {
            dropped_groups.insert(snap.id);
        }
    }

    let mut dropped_entries: HashSet<EntryId> = HashSet::new();
    let mut restored_entries = Vec::new();
    for snap in &bin.entries {
        let Some(active) = dest.entry(snap.id) else {
            continue;
        };
        let bin_time = bin_change(&snap.entry.times);
        let active_time = active_change(&active.times);
        if bin_time > active_time {
            if let Some(mut entry) = dest.entry_mut(snap.id) {
                // EntryTrack::remove records deleted_objects (deletion wins).
                entry.track_changes().remove();
            }
        } else {
            dropped_entries.insert(snap.id);
        }
    }

    // Reattach survivors top-down; objects inside a dropped group go with it.
    for snap in &bin.groups {
        if dropped_groups.contains(&snap.id)
            || snapshot_ancestor_dropped(&bin, &dropped_groups, snap.parent)
        {
            continue;
        }
        let Some(mut parent) = dest.group_mut(snap.parent) else {
            continue;
        };
        let Ok(mut group) = parent.add_group_with_id(snap.id) else {
            continue;
        };
        group.name = snap.group.name.clone();
        group.notes = snap.group.notes.clone();
        group.tags = snap.group.tags.clone();
        group.times = snap.group.times.clone();
        group.custom_data = snap.group.custom_data.clone();
        group.is_expanded = snap.group.is_expanded;
        group.default_autotype_sequence = snap.group.default_autotype_sequence.clone();
        group.enable_autotype = snap.group.enable_autotype;
        group.enable_searching = snap.group.enable_searching;
        group.copy_preserved_xml_from(&snap.group);
        match snap.group.icon() {
            Some(Icon::BuiltIn(index)) => group.set_icon_builtin(*index),
            Some(Icon::Custom(id)) => {
                if let Some(index) = snap.group.icon_builtin() {
                    group.set_icon_builtin(index);
                }
                let _ = group.set_icon_custom_with_builtin(*id, snap.group.icon_builtin());
            }
            None => {}
        }
    }
    for snap in &bin.entries {
        if dropped_entries.contains(&snap.id)
            || snapshot_ancestor_dropped(&bin, &dropped_groups, snap.parent)
        {
            continue;
        }
        let Some(mut parent) = dest.group_mut(snap.parent) else {
            continue;
        };
        let Ok(mut entry) = parent.add_entry_with_id(snap.id) else {
            continue;
        };
        entry.fields = snap.entry.fields.clone();
        entry.autotype = snap.entry.autotype.clone();
        entry.tags = snap.entry.tags.clone();
        entry.times = snap.entry.times.clone();
        entry.custom_data = snap.entry.custom_data.clone();
        entry.foreground_color = snap.entry.foreground_color.clone();
        entry.background_color = snap.entry.background_color.clone();
        entry.override_url = snap.entry.override_url.clone();
        entry.quality_check = snap.entry.quality_check;
        entry.history = snap.entry.history.clone();
        entry.copy_preserved_xml_from(&snap.entry);
        match snap.entry.icon() {
            Some(Icon::BuiltIn(index)) => entry.set_icon_builtin(*index),
            Some(Icon::Custom(id)) => {
                if let Some(index) = snap.entry.icon_builtin() {
                    entry.set_icon_builtin(index);
                }
                let _ = entry.set_icon_custom_with_builtin(*id, snap.entry.icon_builtin());
            }
            None => {}
        }
        restored_entries.push(snap.id);
    }
    dest.copy_entry_attachment_versions_from(original, &restored_entries)
        .map_err(|error| format!("无法恢复合并后的回收站附件：{error}"))
}

/// The crate only copies markers when it removes an existing object. Carry
/// deletion intent even when a recipient never saw the object or both copies
/// already deleted it. Run after bin restoration so temporary detachment cannot
/// import a permanent marker for an object that the final tree still contains.
fn merge_absent_deletion_info(dest: &mut Database, local: &Database, remote: &Database) {
    let present: HashSet<_> = dest
        .iter_all_entries()
        .map(|entry| entry.id().uuid())
        .chain(dest.iter_all_groups().map(|group| group.id().uuid()))
        .chain(dest.iter_all_custom_icons().map(|icon| icon.id().uuid()))
        .collect();
    for (&id, &time) in local
        .deleted_objects
        .iter()
        .chain(remote.deleted_objects.iter())
    {
        if !present.contains(&id) {
            let merged = dest.deleted_objects.entry(id).or_insert(time);
            *merged = (*merged).max(time);
        }
    }
}

/// User-facing description of a merge failure (same-timestamp divergence is
/// a genuine conflict the user resolves with 覆盖远程 / 下载远程).
fn describe_merge_error(error: MergeError) -> String {
    match error {
        MergeError::EntryModificationTimeNotUpdated(id) => format!(
            "无法自动合并：条目 {id} 两侧在同一时间戳下内容不同，请改用「覆盖远程」或「下载远程」"
        ),
        MergeError::GroupModificationTimeNotUpdated(id) => format!(
            "无法自动合并：分组 {id} 两侧在同一时间戳下内容不同，请改用「覆盖远程」或「下载远程」"
        ),
        MergeError::DuplicateHistoryEntries(time, id) => {
            format!("无法自动合并：条目 {id} 的历史在 {time} 存在重复时间戳")
        }
        other => format!("无法自动合并远程数据库: {other}"),
    }
}

/// Merge `remote` into a clone of `local` by entry/group UUID +
/// last-modified timestamp and return the merged database. Histories are
/// combined even when current modification times match; distinct historical
/// content sharing a timestamp is preserved. The recycle bin is excluded — the merged
/// database keeps the local bin as-is and never pulls remote bin contents in.
pub(crate) fn merge_databases(local: &Database, remote: &Database) -> Result<Database, String> {
    let mut dest = local.clone();
    let mut source = remote.clone();

    // 回收站排除: bin contents are detached from both clones so they never
    // take part in the merge. The local bin is restored afterwards; the
    // remote bin snapshot is discarded entirely.
    let bin = detach_bin(&mut dest);
    let _remote_bin = detach_bin(&mut source);
    // The remote bin group shell must not leak into the active tree (it is
    // only a shell once its contents are detached, and the local side may
    // have no bin or a different one).
    if let Some(remote_bin_id) = recycle_bin_id(&source) {
        if let Some(group) = source.group_mut(remote_bin_id) {
            group.remove();
        }
    }

    // Canonicalize binary references before comparing and capturing versions.
    let attachment_merge = dest
        .prepare_attachment_merge(&mut source)
        .map_err(|error| format!("无法合并附件：{error}"))?;
    let losers = collect_losing_versions(&dest, &source);
    let version_conflicts = collect_equal_time_version_conflicts(&dest, &source);
    let group_conflicts = collect_equal_time_group_conflicts(&dest, &source);
    let histories = take_shared_histories(&mut dest, &mut source);
    prepare_new_group_tags(&dest, &mut source);
    let log = dest.merge(&source).map_err(describe_merge_error)?;
    for id in version_conflicts {
        if let (Some(entry), Some(remote)) = (dest.entry(id), source.entry(id)) {
            if version_times_diverged(&entry.times, &remote.times) {
                return Err(describe_merge_error(
                    MergeError::EntryModificationTimeNotUpdated(id),
                ));
            }
        }
    }
    for id in group_conflicts {
        if let (Some(group), Some(remote)) = (dest.group(id), source.group(id)) {
            if version_times_diverged(&group.times, &remote.times) {
                return Err(describe_merge_error(
                    MergeError::GroupModificationTimeNotUpdated(id),
                ));
            }
        }
    }
    dest.complete_attachment_merge(&source, &log);
    // The source-winner branches omit group tags and ordinary time metadata.
    // Use actual outcomes; objects deleted by later events stay removed.
    for event in log.events {
        if matches!(
            event.event_type,
            MergeEventType::Created | MergeEventType::Updated
        ) {
            match event.target {
                MergeEventTarget::Group(id) => {
                    if let (Some(mut group), Some(original)) =
                        (dest.group_mut(id), remote.group(id))
                    {
                        group.tags.clone_from(&original.tags);
                        assign_content_times(&mut group.times, &original.times);
                    }
                }
                MergeEventTarget::Entry(id) => {
                    if let (Some(mut entry), Some(original)) =
                        (dest.entry_mut(id), source.entry(id))
                    {
                        assign_content_times(&mut entry.times, &original.times);
                    }
                }
                _ => {}
            }
        }
    }

    for (id, local, remote) in histories {
        if let Some(mut entry) = dest.entry_mut(id) {
            union_history(
                &mut entry,
                local
                    .iter()
                    .chain(remote.iter())
                    .flat_map(|history| history.get_entries().iter().cloned()),
            );
        }
    }
    push_losers_into_history(&mut dest, losers);
    dest.rebuild_attachment_references();
    restore_bin(&mut dest, bin, local)?;
    dest.finalize_attachment_merge(attachment_merge)
        .map_err(|error| format!("无法合并附件：{error}"))?;
    merge_absent_deletion_info(&mut dest, local, remote);
    merge_change_journal(&mut dest, remote);
    Ok(dest)
}

/// The change journal is per device: a merge keeps every batch from both
/// sides. The keepass merge never touches `Meta.CustomData`, so batches
/// written by the other device would otherwise be dropped. Equal keys keep
/// the local value (a batch is immutable, so both copies are identical);
/// non-journal meta custom data keeps the vendor behaviour.
fn merge_change_journal(dest: &mut Database, remote: &Database) {
    for (key, item) in &remote.meta.custom_data {
        if key.starts_with(super::database_journal::PREFIX) {
            dest.meta
                .custom_data
                .entry(key.clone())
                .or_insert_with(|| item.clone());
        }
    }
}
