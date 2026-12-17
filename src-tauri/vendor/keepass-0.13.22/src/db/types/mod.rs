pub(crate) mod attachment;
pub(crate) mod autotype;
pub(crate) mod color;
pub(crate) mod custom_data;
pub(crate) mod entry;
pub(crate) mod group;
pub(crate) mod history;
pub(crate) mod icon;
pub(crate) mod meta;
pub(crate) mod times;
pub(crate) mod value;

use std::cmp::Ordering;
use std::collections::HashMap;

pub use attachment::{Attachment, AttachmentId, AttachmentMut, AttachmentRef};
pub use autotype::{AutoType, AutoTypeAssociation, DataTransferObfuscation};
pub use color::{Color, ParseColorError};
pub use custom_data::{CustomDataItem, CustomDataValue};
pub use entry::{DestinationGroupNotFoundError, Entry, EntryId, EntryMut, EntryRef, EntryTrack};
pub use group::{
    DuplicateEntryIdError, DuplicateGroupIdError, Group, GroupId, GroupMut, GroupRef, GroupTrack,
    MoveGroupError,
};
pub use history::History;

/// Fresh subtree identity and original-to-copy current entry pairs in tree order.
#[derive(Debug)]
pub struct DuplicatedGroup {
    /// Fresh identifier assigned to the duplicated group root.
    pub group: GroupId,
    /// Original-to-copy entry identifiers in duplicated subtree order.
    pub entries: Vec<(EntryId, EntryId)>,
}

#[cfg(test)]
mod tag_visitor_tests {
    use super::*;

    fn version(name: &str) -> Entry {
        let mut db = Database::new();
        let id = db.root_mut().add_entry().id();
        let mut row = db.entry_mut(id).unwrap();
        row.set_protected("Password", "synthetic-protected");
        row.set_unprotected("Title", name);
        row.add_attachment("synthetic.bin", Value::protected(vec![0, 1, 255]));
        row.tags = vec![name.to_owned()];
        drop(row);
        db.entries[&id].clone()
    }

    fn without_tags(mut entry: Entry) -> Entry {
        fn strip(entry: &mut Entry) {
            entry.tags.clear();
            if let Some(history) = &mut entry.history {
                for child in &mut history.entries {
                    strip(child);
                }
            }
        }
        strip(&mut entry);
        entry
    }

    #[test]
    fn secpivot_tag_visitor_preserves_direct_nested_shape_order_and_all_nontag_fields() {
        let mut first = version("first");
        first.history = Some(History {
            entries: vec![version("first-child")],
        });
        let mut last = version("last");
        last.history = Some(History {
            entries: vec![version("last-child")],
        });
        let mut current = version("current");
        current.history = Some(History {
            entries: vec![first, last],
        });
        let before = current.clone();
        let mut seen = Vec::new();
        current
            .history
            .as_mut()
            .unwrap()
            .try_visit_tags_mut(|tags| {
                seen.push(tags[0].clone());
                tags[0].push_str("-repaired");
                Ok::<(), ()>(())
            })
            .unwrap();
        assert_eq!(seen, ["last", "last-child", "first", "first-child"]);
        assert_eq!(
            current.tags, before.tags,
            "visitor does not visit current entry"
        );
        assert_eq!(without_tags(current.clone()), without_tags(before));
        assert_eq!(
            current.history.as_ref().unwrap().entries[0].tags,
            ["first-repaired"]
        );
        assert_eq!(
            current.history.as_ref().unwrap().entries[1].tags,
            ["last-repaired"]
        );
    }

    #[test]
    fn secpivot_tag_visitor_failure_stops_after_partial_candidate_and_empty_is_inert() {
        let mut history = History {
            entries: vec![version("first"), version("second"), version("third")],
        };
        let source = history.clone();
        let mut count = 0;
        let result = history.try_visit_tags_mut(|tags| {
            count += 1;
            if count == 2 {
                return Err("synthetic-fixed");
            }
            tags.push("changed".into());
            Ok(())
        });
        assert_eq!(result, Err("synthetic-fixed"));
        assert_eq!(count, 2);
        assert_eq!(history.entries[0], source.entries[0]);
        assert_eq!(history.entries[1], source.entries[1]);
        assert_eq!(history.entries[2].tags, ["third", "changed"]);
        let mut calls = 0;
        History::default()
            .try_visit_tags_mut(|_| {
                calls += 1;
                Ok::<(), ()>(())
            })
            .unwrap();
        assert_eq!(calls, 0);
    }

    #[test]
    fn secpivot_tag_visitor_direct_nested_depth65_is_not_factory_flattening() {
        let mut entry = version("leaf");
        for _ in 0..65 {
            let mut parent = version("node");
            parent.history = Some(History {
                entries: vec![entry],
            });
            entry = parent;
        }
        let mut history = History {
            entries: vec![entry],
        };
        let mut count = 0;
        history
            .try_visit_tags_mut(|tags| {
                count += 1;
                tags.push("visited".into());
                Ok::<(), ()>(())
            })
            .unwrap();
        assert_eq!(count, 66);
        let mut current = &history.entries[0];
        for _ in 0..65 {
            assert_eq!(current.tags, ["node", "visited"]);
            current = &current.history.as_ref().unwrap().entries[0];
        }
        assert_eq!(current.tags, ["leaf", "visited"]);
        let flattened = History::from_entries(history.entries);
        assert!(
            flattened.entries[0].history.is_none(),
            "factory remains a separate flattening boundary"
        );
    }

    #[test]
    fn secpivot_history_retention_uses_original_indices_and_preserves_full_nested_survivors() {
        let mut entries = (0..4)
            .map(|i| version(&format!("snapshot{i}")))
            .collect::<Vec<_>>();
        for entry in &mut entries {
            entry.history = Some(History {
                entries: vec![version("nested")],
            });
        }
        let mut history = History { entries };
        let before = history.clone();
        let mut visited = Vec::new();
        assert_eq!(
            history.retain_indices(|index| {
                visited.push(index);
                index % 2 == 0
            }),
            2
        );
        assert_eq!(visited, [0, 1, 2, 3]);
        assert_eq!(
            history.entries,
            [before.entries[0].clone(), before.entries[2].clone()]
        );
        let survivor = history.clone();
        assert_eq!(history.retain_indices(|_| true), 0);
        assert_eq!(history, survivor);
        assert_eq!(history.retain_indices(|_| false), 2);
        assert!(history.entries.is_empty());
        let mut calls = 0;
        assert_eq!(
            history.retain_indices(|_| {
                calls += 1;
                true
            }),
            0
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn secpivot_history_retention_preserves_real_depth65_without_cloning_retained_buffers() {
        let mut entry = version("leaf");
        for _ in 0..65 {
            let mut parent = version("node");
            parent.history = Some(History {
                entries: vec![entry],
            });
            entry = parent;
        }
        let mut history = History {
            entries: vec![version("remove"), entry],
        };
        let before = history.entries[1].clone();
        let password_buffer = history.entries[1].fields["Password"].get().as_ptr();
        assert_eq!(history.retain_indices(|index| index == 1), 1);
        assert_eq!(history.entries[0], before);
        assert_eq!(
            history.entries[0].fields["Password"].get().as_ptr(),
            password_buffer
        );
        let mut nested = &history.entries[0];
        for _ in 0..65 {
            nested = &nested.history.as_ref().unwrap().entries[0];
        }
        assert_eq!(nested.tags, ["leaf"]);
    }
}

impl History {
    /// Retain snapshots by their original index without cloning or flattening
    /// surviving bodies. Callers precompute bounded decisions and reindex the
    /// owning entry's attachment and custom-icon references after removal.
    pub fn retain_indices(&mut self, mut keep: impl FnMut(usize) -> bool) -> usize {
        let before = self.entries.len();
        let mut index = 0;
        self.entries.retain(|_| {
            let retained = keep(index);
            index += 1;
            retained
        });
        before - self.entries.len()
    }

    /// Visit only tag metadata, preserving snapshot order and nested histories.
    /// An error leaves earlier visits applied; callers own candidate rollback
    /// and must bound the history tree before mutation.
    pub fn try_visit_tags_mut<E>(
        &mut self,
        mut visit: impl FnMut(&mut Vec<String>) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut versions: Vec<&mut Entry> = self.entries.iter_mut().collect();
        while let Some(entry) = versions.pop() {
            visit(&mut entry.tags)?;
            if let Some(history) = &mut entry.history {
                versions.extend(history.entries.iter_mut());
            }
        }
        Ok(())
    }

    /// Build an already ordered history without repeated front insertion.
    /// Like add_entry, snapshots never retain nested history trees.
    pub fn from_entries(mut entries: Vec<Entry>) -> Self {
        for entry in &mut entries {
            entry.history = None;
        }
        Self { entries }
    }
}

pub use icon::{
    CustomIcon, CustomIconId, CustomIconMut, CustomIconNotFoundError,
    CustomIconPendingHistoryError, CustomIconRef, Icon,
};
pub use meta::{MemoryProtection, Meta};
pub use times::Times;
pub use value::Value;

use crate::config::DatabaseConfig;

use chrono::NaiveDateTime;
use uuid::Uuid;
use zeroize::Zeroizing;

/// One raw XML fragment retained beneath a modeled KDBX object.
#[derive(Clone, Eq, PartialEq)]
pub(crate) enum PreservedXmlStep {
    /// A schema container selected by its element name.
    Element(String),
    /// A repeated container selected by a direct child key.
    Keyed(String, Zeroizing<Vec<u8>>),
    /// A repeated container with no stable key, selected by sibling position.
    Indexed(String, usize),
}

impl std::hash::Hash for PreservedXmlStep {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Self::Element(name) => {
                0_u8.hash(state);
                name.hash(state);
            }
            Self::Keyed(name, key) => {
                1_u8.hash(state);
                name.hash(state);
                key.as_slice().hash(state);
            }
            Self::Indexed(name, index) => {
                2_u8.hash(state);
                name.hash(state);
                index.hash(state);
            }
        }
    }
}

/// Unknown KDBX XML retained in memory until the next serialization.
#[derive(Clone, Default, Eq, PartialEq)]
pub(crate) struct PreservedXml {
    entries: Vec<(Vec<PreservedXmlStep>, Zeroizing<Vec<u8>>)>,
}

impl std::fmt::Debug for PreservedXml {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PreservedXml")
            .field("entries", &self.entries.len())
            .field("xml", &"[redacted]")
            .finish()
    }
}

impl PreservedXml {
    #[cfg(feature = "save_kdbx4")]
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn push(&mut self, path: Vec<PreservedXmlStep>, xml: Zeroizing<Vec<u8>>) {
        let mut left = 0;
        let mut right = self.entries.len();
        while left < right {
            let middle = left + (right - left) / 2;
            match self
                .entries
                .get(middle)
                .map(|(existing, _)| compare_preserved_paths(existing, &path))
            {
                Some(Ordering::Greater) => right = middle,
                Some(Ordering::Less | Ordering::Equal) | None => left = middle.saturating_add(1),
            }
        }
        self.entries.insert(left, (path, xml));
    }

    #[cfg(feature = "save_kdbx4")]
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&[PreservedXmlStep], &[u8])> + '_ {
        self.entries
            .iter()
            .map(|(path, xml)| (path.as_slice(), xml.as_slice()))
    }
}

fn compare_preserved_paths(left: &[PreservedXmlStep], right: &[PreservedXmlStep]) -> Ordering {
    for (left_step, right_step) in left.iter().zip(right) {
        let order = compare_preserved_steps(left_step, right_step);
        if order != Ordering::Equal {
            return order;
        }
    }
    left.len().cmp(&right.len())
}

fn compare_preserved_steps(left: &PreservedXmlStep, right: &PreservedXmlStep) -> Ordering {
    let rank = |step: &PreservedXmlStep| match step {
        PreservedXmlStep::Element(_) => 0_u8,
        PreservedXmlStep::Keyed(_, _) => 1,
        PreservedXmlStep::Indexed(_, _) => 2,
    };
    match (left, right) {
        (PreservedXmlStep::Element(left), PreservedXmlStep::Element(right)) => left.cmp(right),
        (
            PreservedXmlStep::Keyed(left_name, left_key),
            PreservedXmlStep::Keyed(right_name, right_key),
        ) => left_name
            .cmp(right_name)
            .then_with(|| left_key.as_slice().cmp(right_key.as_slice())),
        (
            PreservedXmlStep::Indexed(left_name, left_index),
            PreservedXmlStep::Indexed(right_name, right_index),
        ) => left_name
            .cmp(right_name)
            .then_with(|| left_index.cmp(right_index)),
        _ => rank(left).cmp(&rank(right)),
    }
}

#[cfg(test)]
mod duplication_tests {
    use super::*;
    use crate::db::fields;
    use std::collections::HashSet;

    #[test]
    fn secpivot_duplicate_entry_registers_current_history_icons_and_binary_owners() {
        for copy_history in [false, true] {
            let mut db = Database::new();
            let id = db.root_mut().add_entry().id();
            let current_icon;
            let old_icon;
            {
                let mut entry = db.entry_mut(id).unwrap();
                entry.add_attachment("old.txt", Value::protected(b"synthetic-old".to_vec()));
                old_icon = entry
                    .set_icon_custom_new(b"synthetic-old-icon".to_vec())
                    .id();
                entry.edit_tracking(|tracked| {
                    let mut entry = tracked.as_mut();
                    entry.remove_attachment_by_name("old.txt");
                    entry.add_attachment(
                        "now.txt",
                        Value::unprotected(b"synthetic-current".to_vec()),
                    );
                    entry.set_icon_custom_new(b"synthetic-new-icon".to_vec());
                });
                current_icon = entry.as_ref().custom_icon().unwrap().id();
            }
            let original = db.entries[&id].clone();
            let clone_id = db.duplicate_entry(id, copy_history).unwrap();
            assert!(db.entries[&id] == original);
            let copy = db.entry(clone_id).unwrap();
            assert_eq!(
                copy.history.as_ref().unwrap().get_entries().len(),
                usize::from(copy_history)
            );
            if copy_history {
                assert_eq!(copy.historical(0).unwrap().id(), clone_id);
                assert!(db.custom_icons[&old_icon]
                    .entries
                    .contains(&(clone_id, vec![0])));
            }
            assert!(db.custom_icons[&current_icon]
                .entries
                .contains(&(clone_id, Vec::new())));
            db.entry_mut(id).unwrap().track_changes().remove();
            let copy = db.entry(clone_id).unwrap();
            assert!(
                copy.attachment_by_name("now.txt").unwrap().get().as_slice()
                    == b"synthetic-current"
            );
            if copy_history {
                assert!(
                    copy.historical(0)
                        .unwrap()
                        .attachment_by_name("old.txt")
                        .unwrap()
                        .get()
                        .as_slice()
                        == b"synthetic-old"
                );
            }
            db.custom_icon_mut(current_icon).unwrap().remove();
            assert!(db.entry(clone_id).unwrap().icon().is_none());
            db.entry_mut(clone_id).unwrap().track_changes().remove();
            assert_eq!(db.num_attachments(), 0);
        }
    }

    #[test]
    fn secpivot_duplicate_entry_refuses_missing_retained_resources_and_live_leases_atomically() {
        for failure in ["current", "history", "icon", "lease", "parent", "entry"] {
            let mut db = Database::new();
            let id = db.root_mut().add_entry().id();
            let missing = AttachmentId::new(999);
            match failure {
                "current" => {
                    db.entries
                        .get_mut(&id)
                        .unwrap()
                        .attachments
                        .insert("missing.txt".into(), missing);
                }
                "history" => {
                    let mut version = db.entries[&id].clone();
                    version.attachments.insert("missing.txt".into(), missing);
                    db.entries.get_mut(&id).unwrap().history =
                        Some(History::from_entries(vec![version]));
                }
                "icon" => {
                    db.entries.get_mut(&id).unwrap().icon =
                        Some(Icon::Custom(CustomIconId::from_uuid(Uuid::new_v4())));
                }
                "lease" => {
                    db.pending_history_attachments.insert(missing, 1);
                }
                "parent" => {
                    db.entries.get_mut(&id).unwrap().parent = GroupId::from_uuid(Uuid::new_v4());
                }
                _ => {
                    db.entries.remove(&id);
                }
            }
            let original = db.clone();
            let leases = db.pending_history_attachments.clone();
            assert!(db.duplicate_entry(id, true).is_err());
            assert!(
                db.entries == original.entries
                    && db.groups == original.groups
                    && db.attachments == original.attachments
                    && db.custom_icons == original.custom_icons
            );
            assert_eq!(db.pending_history_attachments, leases);
            if failure == "history" {
                assert!(db.duplicate_entry(id, false).is_ok());
            }
        }
        // No UUID reference is rewritten to the new copy, even a self reference.
        let mut db = Database::new();
        let id = db.root_mut().add_entry().id();
        let reference = format!("{{REF:P@I:{}}}", id.uuid().simple());
        db.entry_mut(id)
            .unwrap()
            .set_protected(fields::PASSWORD, reference.clone());
        let copy = db.duplicate_entry(id, true).unwrap();
        assert!(db.entry(copy).unwrap().get_password().unwrap() == reference);
        assert_eq!(
            db.root().entries().map(|e| e.id()).collect::<HashSet<_>>(),
            HashSet::from([id, copy])
        );
    }
}

/// A decrypted KeePass database
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serialization", derive(serde::Serialize))]
pub struct Database {
    /// Configuration settings of the database such as encryption and compression algorithms
    pub config: DatabaseConfig,

    /// Metadata of the KeePass database
    pub meta: Meta,

    /// Root node of the KeePass database
    pub(crate) root: GroupId,

    /// All attachments in the database, stored in a flat HashMap
    pub(crate) attachments: HashMap<AttachmentId, Attachment>,

    /// Attachment leases held by not-yet-appended EntryTrack snapshots.
    #[cfg_attr(feature = "serialization", serde(skip))]
    pub(crate) pending_history_attachments: HashMap<AttachmentId, usize>,

    /// Custom-icon leases held by not-yet-appended EntryTrack snapshots.
    #[cfg_attr(feature = "serialization", serde(skip))]
    pub(crate) pending_history_icons: HashMap<CustomIconId, usize>,

    /// All custom icons in the database, stored in a flat HashMap
    pub(crate) custom_icons: HashMap<CustomIconId, CustomIcon>,

    /// All entries in the database, stored in a flat HashMap
    pub(crate) entries: HashMap<EntryId, Entry>,

    /// All groups in the database, stored in a flat HashMap
    pub(crate) groups: HashMap<GroupId, Group>,

    /// References to previously-deleted objects and their deletion times.
    pub deleted_objects: HashMap<Uuid, Option<NaiveDateTime>>,

    /// Unknown XML beneath the document and Root containers.
    #[cfg_attr(feature = "serialization", serde(skip))]
    pub(crate) preserved_xml: PreservedXml,
}

/// Fail closed when a merge cannot map every current/historical binary.
#[cfg(feature = "_merge")]
#[derive(Debug, thiserror::Error)]
pub enum AttachmentMergeError {
    /// At least one binary reference has no backing payload.
    #[error("A current or historical attachment payload is missing")]
    MissingPayload,
    /// A requested source or destination entry does not exist.
    #[error("The entry to receive attachment versions is missing")]
    MissingEntry,
    /// An existing history or merge operation still holds binary leases.
    #[error("Attachment history or merge leases are still active")]
    PendingHistory,
    /// A version tree changed before its attachment maps were restored.
    #[error("The cloned attachment version layout does not match its source")]
    VersionMismatch,
}

/// The prepared binary pool and preexisting orphan headers of a merge clone.
/// Consume after all history unions and recycle-bin restoration are complete.
#[cfg(feature = "_merge")]
pub struct AttachmentMergeState {
    prepared_ids: std::collections::HashSet<AttachmentId>,
    original_orphans: std::collections::HashSet<AttachmentId>,
}

#[cfg(feature = "_merge")]
type AttachmentFingerprint = (bool, [u8; 32]);
#[cfg(feature = "_merge")]
type AttachmentIndex = HashMap<AttachmentFingerprint, Vec<AttachmentId>>;

#[cfg(feature = "_merge")]
fn attachment_fingerprint(data: &Value<Vec<u8>>) -> AttachmentFingerprint {
    use sha2::{Digest, Sha256};
    (data.is_protected(), Sha256::digest(data.get()).into())
}

// Traverse stored current and nested historical bodies without flattening them
// or recursively walking the call stack. Paths identify the actual owner body.
fn entry_versions(entry: &Entry) -> impl Iterator<Item = (Vec<usize>, &Entry)> {
    let mut pending = vec![(Vec::new(), entry)];
    std::iter::from_fn(move || {
        let (path, entry) = pending.pop()?;
        if let Some(history) = &entry.history {
            for (index, historical) in history.entries.iter().enumerate().rev() {
                let mut child = path.clone();
                child.push(index);
                pending.push((child, historical));
            }
        }
        Some((path, entry))
    })
}

fn collect_entry_attachment_ids(entry: &Entry, ids: &mut std::collections::HashSet<AttachmentId>) {
    for (_, version) in entry_versions(entry) {
        ids.extend(version.attachments.values().copied());
    }
}

#[cfg(feature = "_merge")]
fn remap_entry_attachment_ids(entry: &mut Entry, map: &HashMap<AttachmentId, AttachmentId>) {
    for id in entry.attachments.values_mut() {
        *id = map[id];
    }
    if let Some(history) = &mut entry.history {
        for historical in &mut history.entries {
            remap_entry_attachment_ids(historical, map);
        }
    }
}

#[cfg(feature = "_merge")]
fn same_attachment_version_layout(a: &Entry, b: &Entry) -> bool {
    match (&a.history, &b.history) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.entries.len() == b.entries.len()
                && a.entries
                    .iter()
                    .zip(&b.entries)
                    .all(|(a, b)| same_attachment_version_layout(a, b))
        }
        _ => false,
    }
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            meta: self.meta.clone(),
            root: self.root,
            attachments: self.attachments.clone(),
            // Live guards borrow their original database; clones own no leases.
            pending_history_attachments: HashMap::new(),
            pending_history_icons: HashMap::new(),
            custom_icons: self.custom_icons.clone(),
            entries: self.entries.clone(),
            groups: self.groups.clone(),
            deleted_objects: self.deleted_objects.clone(),
            preserved_xml: self.preserved_xml.clone(),
        }
    }
}

impl Database {
    /// Whether an unfinished history or merge operation owns resource leases.
    /// These owners are in memory and are not part of persisted entry history.
    pub fn has_pending_history(&self) -> bool {
        !self.pending_history_attachments.is_empty() || !self.pending_history_icons.is_empty()
    }

    /// Parse validated unencrypted inner XML with its prepared binary pool.
    /// Protected strings must be literal UTF-8 encoded as Base64 by the caller,
    /// not stream ciphertext. The caller owns format/resource validation.
    pub fn from_unencrypted_inner_xml(
        xml: &[u8],
        binaries: &[Value<Vec<u8>>],
    ) -> Result<Self, crate::format::xml_db::ParseXmlError> {
        crate::format::xml_db::parse_plain_inner_xml(
            xml,
            binaries,
            &mut crate::crypt::ciphers::PlainCipher::new(&[])
                .map_err(crate::format::xml_db::entry::UnprotectError::from)?,
        )
    }

    /// Copy a complete prepared tree under fresh object identities. Source
    /// database settings/deletion intent never replace the destination's.
    pub fn import_group_tree(
        &mut self,
        mut source: Self,
        target: GroupId,
    ) -> Result<GroupId, &'static str> {
        if !self.groups.contains_key(&target) {
            return Err("Import target is missing");
        }
        if self.has_pending_history() || source.has_pending_history() {
            return Err("Import cannot overlap resource history leases");
        }
        for entry in source.entries.values() {
            for (_, version) in entry_versions(entry) {
                if version
                    .attachments
                    .values()
                    .any(|id| !source.attachments.contains_key(id))
                {
                    return Err("Import binary is missing");
                }
                if let Some(Icon::Custom(id)) = version.icon {
                    if !source.custom_icons.contains_key(&id) {
                        return Err("Import custom icon is missing");
                    }
                }
            }
        }
        for group in source.groups.values() {
            if let Some(Icon::Custom(id)) = group.icon {
                if !source.custom_icons.contains_key(&id) {
                    return Err("Import custom icon is missing");
                }
            }
        }
        let mut used: std::collections::HashSet<Uuid> = self
            .groups
            .keys()
            .map(|id| id.uuid())
            .chain(self.entries.keys().map(|id| id.uuid()))
            .chain(self.custom_icons.keys().map(|id| id.uuid()))
            .chain(self.deleted_objects.keys().copied())
            .chain(source.groups.keys().map(|id| id.uuid()))
            .chain(source.entries.keys().map(|id| id.uuid()))
            .chain(source.custom_icons.keys().map(|id| id.uuid()))
            .collect();
        let mut fresh = || loop {
            let id = Uuid::new_v4();
            if used.insert(id) {
                break id;
            }
        };
        let groups: HashMap<GroupId, GroupId> = source
            .groups
            .keys()
            .map(|id| (*id, GroupId::from_uuid(fresh())))
            .collect();
        let entries: HashMap<EntryId, EntryId> = source
            .entries
            .keys()
            .map(|id| (*id, EntryId::from_uuid(fresh())))
            .collect();
        let icons: HashMap<CustomIconId, CustomIconId> = source
            .custom_icons
            .keys()
            .map(|id| (*id, CustomIconId::from_uuid(fresh())))
            .collect();
        let refs: HashMap<Uuid, Uuid> = entries
            .iter()
            .map(|(old, new)| (old.uuid(), new.uuid()))
            .collect();
        let root = groups[&source.root];
        let mut binaries = HashMap::new();
        for (old, mut attachment) in source.attachments.drain() {
            let new = AttachmentId::next_free(self);
            binaries.insert(old, new);
            attachment.id = new;
            attachment.entries = attachment
                .entries
                .into_iter()
                .filter_map(|(id, index)| entries.get(&id).map(|id| (*id, index)))
                .collect();
            self.attachments.insert(new, attachment);
        }
        for (old, mut icon) in source.custom_icons.drain() {
            let id = icons[&old];
            icon.id = id;
            icon.entries = icon
                .entries
                .into_iter()
                .filter_map(|(id, index)| entries.get(&id).map(|id| (*id, index)))
                .collect();
            icon.groups = icon
                .groups
                .into_iter()
                .filter_map(|id| groups.get(&id).copied())
                .collect();
            self.custom_icons.insert(id, icon);
        }
        fn remap_entry(
            entry: &mut Entry,
            id: EntryId,
            groups: &HashMap<GroupId, GroupId>,
            icons: &HashMap<CustomIconId, CustomIconId>,
            binaries: &HashMap<AttachmentId, AttachmentId>,
            refs: &HashMap<Uuid, Uuid>,
        ) {
            entry.id = id;
            entry.parent = groups[&entry.parent];
            entry.previous_parent_group = entry
                .previous_parent_group
                .and_then(|id| groups.get(&id).copied());
            if let Some(Icon::Custom(id)) = entry.icon {
                entry.icon = icons.get(&id).copied().map(Icon::Custom);
            }
            for id in entry.attachments.values_mut() {
                *id = binaries[id];
            }
            for (name, value) in &mut entry.fields {
                // Managed URL policy JSON is literal data, not a placeholder field.
                if name == "SecPivot.WebsiteRules" {
                    continue;
                }
                let mut text = remap_import_references(value.get(), refs);
                if name == "SecPivot.OriginalGroup" {
                    if let Ok(id) = Uuid::parse_str(value.get()) {
                        if let Some(new) = groups.get(&GroupId::from_uuid(id)) {
                            *text = new.uuid().to_string();
                        }
                    }
                }
                if text.as_str() != value.get() {
                    let owned = std::mem::take(&mut *text);
                    *value = if value.is_protected() {
                        Value::protected(owned)
                    } else {
                        Value::unprotected(owned)
                    };
                }
            }
            if let Some(autotype) = &mut entry.autotype {
                if let Some(sequence) = &mut autotype.default_sequence {
                    *sequence = std::mem::take(&mut *remap_import_references(sequence, refs));
                }
                for association in &mut autotype.associations {
                    association.window =
                        std::mem::take(&mut *remap_import_references(&association.window, refs));
                    association.sequence =
                        std::mem::take(&mut *remap_import_references(&association.sequence, refs));
                }
            }
            if let Some(url) = &mut entry.override_url {
                *url = std::mem::take(&mut *remap_import_references(url, refs));
            }
            if let Some(history) = &mut entry.history {
                for old in &mut history.entries {
                    remap_entry(old, id, groups, icons, binaries, refs);
                }
            }
        }
        for (old, mut entry) in source.entries.drain() {
            let id = entries[&old];
            remap_entry(&mut entry, id, &groups, &icons, &binaries, &refs);
            self.entries.insert(id, entry);
        }
        for (old, mut group) in source.groups.drain() {
            let id = groups[&old];
            group.id = id;
            group.parent = if old == source.root {
                Some(target)
            } else {
                group.parent.and_then(|id| groups.get(&id).copied())
            };
            group.previous_parent_group = group
                .previous_parent_group
                .and_then(|id| groups.get(&id).copied());
            group.last_top_visible_entry = group
                .last_top_visible_entry
                .and_then(|id| entries.get(&id).copied());
            if let Some(sequence) = &mut group.default_autotype_sequence {
                *sequence = std::mem::take(&mut *remap_import_references(sequence, &refs));
            }
            group.groups = group.groups.into_iter().map(|id| groups[&id]).collect();
            group.entries = group.entries.into_iter().map(|id| entries[&id]).collect();
            if let Some(Icon::Custom(id)) = group.icon {
                group.icon = icons.get(&id).copied().map(Icon::Custom);
            }
            self.groups.insert(id, group);
        }
        self.groups
            .get_mut(&target)
            .ok_or("Import target is missing")?
            .groups
            .insert(root);
        self.rebuild_attachment_references();
        Ok(root)
    }

    /// Paste a complete flat entry selection directly into an existing group.
    /// Fresh identities, history and resources use the same admitted import map;
    /// the temporary source wrapper and all its parent bookkeeping are removed.
    pub fn import_entry_selection(
        &mut self,
        source: Self,
        target: GroupId,
    ) -> Result<Vec<EntryId>, &'static str> {
        if source.groups.len() != 1 || source.entries.is_empty() {
            return Err("Import must contain a flat nonempty entry selection");
        }
        let source_root = source
            .groups
            .get(&source.root)
            .ok_or("Import root is missing")?;
        if !source_root.groups.is_empty()
            || source_root.entries.len() != source.entries.len()
            || source_root.entries.iter().any(|id| {
                source
                    .entries
                    .get(id)
                    .is_none_or(|entry| entry.parent != source.root)
            })
        {
            return Err("Import entry selection is detached");
        }
        let wrapper = self.import_group_tree(source, target)?;
        let ids = self
            .groups
            .get(&wrapper)
            .ok_or("Import wrapper is missing")?
            .entry_ids()
            .collect::<Vec<_>>();
        fn reparent(entry: &mut Entry, target: GroupId, wrapper: GroupId) {
            entry.parent = target;
            entry.previous_parent_group = None;
            if let Some(value) = entry.fields.get_mut("SecPivot.OriginalGroup") {
                if Uuid::parse_str(value.get()).ok() == Some(wrapper.uuid()) {
                    let text = target.uuid().to_string();
                    *value = if value.is_protected() {
                        Value::protected(text)
                    } else {
                        Value::unprotected(text)
                    };
                }
            }
            if let Some(history) = &mut entry.history {
                for old in &mut history.entries {
                    reparent(old, target, wrapper);
                }
            }
        }
        for id in &ids {
            reparent(
                self.entries.get_mut(id).ok_or("Import entry is missing")?,
                target,
                wrapper,
            );
        }
        let destination = self
            .groups
            .get_mut(&target)
            .ok_or("Import target is missing")?;
        destination.groups.shift_remove(&wrapper);
        destination.entries.extend(ids.iter().copied());
        self.groups.remove(&wrapper);
        self.rebuild_attachment_references();
        Ok(ids)
    }

    /// Export the complete database as plaintext KeePass XML, including history
    /// and binary data. The caller must obtain explicit consent and protect the
    /// returned bytes; this operation never writes a file or uses a master key.
    #[cfg(feature = "save_kdbx4")]
    pub fn export_plain_xml(&self) -> Result<Vec<u8>, crate::db::DatabaseSaveError> {
        crate::format::xml_db::to_plain_xml(self)
    }

    /// Copy one group tree or an explicit entry selection for export. Ancestors
    /// contain only selected descendants; unrelated entries and binary payloads
    /// are never cloned. References in field text are preserved, not expanded.
    pub fn clone_export_subset(
        &self,
        group: Option<GroupId>,
        entry_ids: Option<&[EntryId]>,
        include_parent_groups: bool,
    ) -> Result<Self, &'static str> {
        use std::collections::HashSet;
        if group.is_some() == entry_ids.is_some() || self.has_pending_history() {
            return Err("Invalid export selection or active history operation");
        }
        let mut groups = HashSet::new();
        let mut entries = HashSet::new();
        let root = if let Some(id) = group {
            let mut pending = vec![id];
            while let Some(id) = pending.pop() {
                if !groups.insert(id) {
                    return Err("Invalid export group hierarchy");
                }
                let item = self.groups.get(&id).ok_or("Export group is missing")?;
                entries.extend(item.entry_ids());
                pending.extend(item.group_ids());
            }
            if include_parent_groups {
                self.root
            } else {
                id
            }
        } else {
            let requested = entry_ids.ok_or("Export entries are missing")?;
            if requested.is_empty() || requested.len() > 4096 {
                return Err("Invalid export entry selection size");
            }
            entries.extend(requested.iter().copied());
            if include_parent_groups {
                self.root
            } else {
                GroupId::new()
            }
        };
        for id in &entries {
            let entry = self.entries.get(id).ok_or("Export entry is missing")?;
            if include_parent_groups {
                let mut parent = Some(entry.parent);
                let mut visited = HashSet::new();
                while let Some(id) = parent {
                    if !visited.insert(id) {
                        return Err("Invalid export parent hierarchy");
                    }
                    groups.insert(id);
                    parent = self
                        .groups
                        .get(&id)
                        .ok_or("Export parent is missing")?
                        .parent;
                }
            }
        }
        if include_parent_groups {
            // Empty selected groups still need their complete ancestor chain.
            if let Some(id) = group {
                let mut parent = Some(id);
                let mut visited = HashSet::new();
                while let Some(id) = parent {
                    if !visited.insert(id) {
                        return Err("Invalid export parent hierarchy");
                    }
                    groups.insert(id);
                    parent = self
                        .groups
                        .get(&id)
                        .ok_or("Export parent is missing")?
                        .parent;
                }
            }
            if !groups.contains(&self.root) {
                return Err("Export root is missing");
            }
        }
        let mut binaries = HashSet::new();
        let mut icons = HashSet::new();
        fn collect_icons(entry: &Entry, icons: &mut HashSet<CustomIconId>) {
            if let Some(Icon::Custom(id)) = entry.icon {
                icons.insert(id);
            }
            if let Some(history) = &entry.history {
                for old in &history.entries {
                    collect_icons(old, icons);
                }
            }
        }
        for id in &entries {
            let entry = self.entries.get(id).ok_or("Export entry is missing")?;
            collect_entry_attachment_ids(entry, &mut binaries);
            collect_icons(entry, &mut icons);
        }
        for id in &groups {
            if let Some(Icon::Custom(id)) =
                self.groups.get(id).ok_or("Export group is missing")?.icon
            {
                icons.insert(id);
            }
        }
        // Validate every retained resource before making owned content copies.
        if binaries.iter().any(|id| !self.attachments.contains_key(id))
            || icons.iter().any(|id| !self.custom_icons.contains_key(id))
        {
            return Err("Export resource is missing");
        }
        // Verify reachability and capture source order before cloning plaintext.
        // A stack avoids recursive traversal of deeply nested source groups.
        let flatten = group.is_none() && !include_parent_groups;
        let traversal_root = if flatten { self.root } else { root };
        let mut pending = vec![traversal_root];
        let mut visited_groups = HashSet::new();
        let mut visited_entries = HashSet::new();
        let mut order = Vec::new();
        while let Some(id) = pending.pop() {
            if !visited_groups.insert(id) {
                return Err("Invalid export group hierarchy");
            }
            let item = self.groups.get(&id).ok_or("Export group is missing")?;
            for entry_id in item.entry_ids().filter(|id| entries.contains(id)) {
                if self.entries[&entry_id].parent != id || !visited_entries.insert(entry_id) {
                    return Err("Invalid export entry hierarchy");
                }
                order.push(entry_id);
            }
            let children: Vec<_> = item
                .group_ids()
                .filter(|id| flatten || groups.contains(id))
                .collect();
            for child in &children {
                if self
                    .groups
                    .get(child)
                    .ok_or("Export group is missing")?
                    .parent
                    != Some(id)
                {
                    return Err("Invalid export parent hierarchy");
                }
            }
            pending.extend(children.into_iter().rev());
        }
        if visited_entries.len() != entries.len()
            || (!flatten && groups.iter().any(|id| !visited_groups.contains(id)))
        {
            return Err("Export selection is detached");
        }
        let mut copy = Self::new_with_root_id(root);
        copy.config = self.config.clone();
        copy.meta = self.meta.clone();
        if group.is_none() && !include_parent_groups {
            copy.root_mut().name = "Entries".to_owned();
        }
        for id in &groups {
            let mut item = self.groups[id].clone();
            item.groups.retain(|child| groups.contains(child));
            item.entries.retain(|entry| entries.contains(entry));
            if *id == root {
                item.parent = None;
            }
            item.previous_parent_group =
                item.previous_parent_group.filter(|id| groups.contains(id));
            item.last_top_visible_entry = item
                .last_top_visible_entry
                .filter(|id| entries.contains(id));
            copy.groups.insert(*id, item);
        }
        for id in &entries {
            let mut entry = self.entries[id].clone();
            if flatten {
                entry.parent = root;
            }
            fn filter_bookkeeping(entry: &mut Entry, groups: &HashSet<GroupId>, parent: GroupId) {
                entry.previous_parent_group =
                    entry.previous_parent_group.filter(|id| groups.contains(id));
                if !groups.contains(&entry.parent) {
                    entry.parent = parent;
                }
                if let Some(history) = &mut entry.history {
                    for old in &mut history.entries {
                        filter_bookkeeping(old, groups, parent);
                    }
                }
            }
            let parent = entry.parent;
            filter_bookkeeping(&mut entry, &groups, parent);
            copy.entries.insert(*id, entry);
        }
        if flatten {
            copy.groups
                .get_mut(&root)
                .expect("created export root")
                .entries = order.into_iter().collect();
        }
        for id in binaries {
            let mut attachment = self.attachments[&id].clone();
            attachment.entries.retain(|(id, _)| entries.contains(id));
            copy.attachments.insert(id, attachment);
        }
        for id in icons {
            let mut icon = self.custom_icons[&id].clone();
            icon.entries.retain(|(id, _)| entries.contains(id));
            icon.groups.retain(|id| groups.contains(id));
            copy.custom_icons.insert(id, icon);
        }
        for pointer in [
            &mut copy.meta.recyclebin_uuid,
            &mut copy.meta.entry_templates_group,
            &mut copy.meta.last_selected_group,
            &mut copy.meta.last_top_visible_group,
        ] {
            *pointer = pointer.filter(|id| groups.contains(&GroupId::from_uuid(*id)));
        }
        Ok(copy)
    }

    /// Consume a subset, retaining existing field protection while clearing its
    /// owned transient plaintext after the serializer returns or unwinds.
    #[cfg(feature = "save_kdbx4")]
    pub fn export_subset_plain_xml(self) -> Result<Vec<u8>, crate::db::DatabaseSaveError> {
        self.serialize_owned_export(|db| db.export_plain_xml())
    }

    /// Clone a complete export without dropping orphan/deletion metadata. Live
    /// history leases are refused before any plaintext copies are made.
    pub fn clone_export_database(&self) -> Result<Self, &'static str> {
        if self.has_pending_history() {
            return Err("Active export history operation");
        }
        Ok(self.clone())
    }

    /// Serialize an owned export using the standard encrypted KDBX4 writer.
    #[cfg(feature = "save_kdbx4")]
    pub fn export_owned_kdbx(
        self,
        key: crate::DatabaseKey,
    ) -> Result<Vec<u8>, crate::db::DatabaseSaveError> {
        self.serialize_owned_export(|db| {
            let mut bytes = zeroize::Zeroizing::new(Vec::new());
            db.save(&mut *bytes, key)?;
            Ok(std::mem::take(&mut *bytes))
        })
    }

    #[cfg(feature = "save_kdbx4")]
    fn serialize_owned_export(
        self,
        serialize: impl FnOnce(&Database) -> Result<Vec<u8>, crate::db::DatabaseSaveError>,
    ) -> Result<Vec<u8>, crate::db::DatabaseSaveError> {
        struct OwnedExport(Database);
        impl Drop for OwnedExport {
            fn drop(&mut self) {
                use zeroize::Zeroize;
                fn wipe(entry: &mut Entry) {
                    for value in entry.fields.values_mut() {
                        if let Value::Unprotected(text) = value {
                            text.zeroize();
                        }
                    }
                    if let Some(history) = &mut entry.history {
                        for old in &mut history.entries {
                            wipe(old);
                        }
                    }
                }
                for entry in self.0.entries.values_mut() {
                    wipe(entry);
                }
                for attachment in self.0.attachments.values_mut() {
                    if let Value::Unprotected(bytes) = &mut attachment.data {
                        bytes.zeroize();
                    }
                }
            }
        }
        let owned = OwnedExport(self);
        serialize(&owned.0)
    }

    /// Create a new database with a single root group and no entries, groups, or attachments.
    ///
    /// The root group will be assigned a new random UUID.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self::new_with_root_id(GroupId::new())
    }

    /// Create a new database with the given configuration and a single root group.
    ///
    /// The root group will be assigned a new random UUID.
    pub fn with_config(config: DatabaseConfig) -> Self {
        Self::with_data(config, GroupId::new())
    }

    /// Create a new database with the given group UUID
    pub fn new_with_root_id(root_id: GroupId) -> Self {
        let root = Group::with_id(root_id, None);

        let mut groups = HashMap::new();
        groups.insert(root_id, root);

        Database {
            config: DatabaseConfig::default(),
            meta: Meta::default(),
            root: root_id,
            attachments: HashMap::new(),
            pending_history_attachments: HashMap::new(),
            pending_history_icons: HashMap::new(),
            custom_icons: HashMap::new(),
            entries: HashMap::new(),
            groups,
            deleted_objects: HashMap::new(),
            preserved_xml: PreservedXml::default(),
        }
    }

    pub(crate) fn with_data(config: DatabaseConfig, root_id: GroupId) -> Self {
        let root = Group::with_id(root_id, None);

        let mut groups = HashMap::new();
        groups.insert(root_id, root);

        Database {
            config,
            meta: Meta::default(),
            root: root_id,
            attachments: HashMap::new(),
            pending_history_attachments: HashMap::new(),
            pending_history_icons: HashMap::new(),
            custom_icons: HashMap::new(),
            entries: HashMap::new(),
            groups,
            deleted_objects: HashMap::new(),
            preserved_xml: PreservedXml::default(),
        }
    }

    /// Get an immutable reference to the root group of the database.
    pub fn root(&self) -> GroupRef<'_> {
        GroupRef::new(self, self.root)
    }

    /// Get a mutable reference to the root group of the database.
    pub fn root_mut(&mut self) -> GroupMut<'_> {
        GroupMut::new(self, self.root)
    }

    /// Get an immutable reference to the recycle bin group, if it exists
    pub fn recycle_bin(&self) -> Option<GroupRef<'_>> {
        let recyclebin_id = self.meta.recyclebin_uuid.map(GroupId::from_uuid)?;
        self.group(recyclebin_id)
    }

    /// Get a mutable reference to the recycle bin group, if it exists
    pub fn recycle_bin_mut(&mut self) -> Option<GroupMut<'_>> {
        let recyclebin_id = self.meta.recyclebin_uuid.map(GroupId::from_uuid)?;
        self.group_mut(recyclebin_id)
    }

    /// Get the number of attachments in the database
    pub fn num_attachments(&self) -> usize {
        self.attachments.len()
    }

    /// Rebuild one entry's attachment/custom-icon reverse references and collect
    /// only attachments with no entry or in-flight history owner.
    pub(crate) fn reindex_entry_attachments(&mut self, id: EntryId) {
        let mut desired: HashMap<AttachmentId, Vec<Vec<usize>>> = HashMap::new();
        let mut desired_icons: HashMap<CustomIconId, Vec<Vec<usize>>> = HashMap::new();
        if let Some(entry) = self.entries.get(&id) {
            for (path, version) in entry_versions(entry) {
                for attachment_id in version.attachments.values() {
                    desired
                        .entry(*attachment_id)
                        .or_default()
                        .push(path.clone());
                }
                if let Some(Icon::Custom(icon_id)) = &version.icon {
                    desired_icons.entry(*icon_id).or_default().push(path);
                }
            }
        }
        // Snapshot insertion and retention shift complete paths. Preserve other
        // owners, group references and every standalone custom-icon pool object.
        for (icon_id, icon) in &mut self.custom_icons {
            icon.entries.retain(|(entry_id, _)| *entry_id != id);
            if let Some(paths) = desired_icons.get(icon_id) {
                for path in paths {
                    icon.entries.insert((id, path.clone()));
                }
            }
        }
        let mut affected: std::collections::HashSet<_> = desired.keys().copied().collect();
        for (attachment_id, attachment) in &mut self.attachments {
            if attachment
                .entries
                .iter()
                .any(|(entry_id, _)| *entry_id == id)
            {
                affected.insert(*attachment_id);
            }
            attachment.entries.retain(|(entry_id, _)| *entry_id != id);
            if let Some(paths) = desired.get(attachment_id) {
                for path in paths {
                    attachment.entries.insert((id, path.clone()));
                }
            }
        }
        // A different owner may have directly assigned nested history without
        // reindexing it. Recover actual owners before collecting any payload
        // that now appears unowned, rather than trusting an incomplete index.
        let unowned: std::collections::HashSet<_> = affected
            .iter()
            .copied()
            .filter(|id| {
                !self.pending_history_attachments.contains_key(id)
                    && self
                        .attachments
                        .get(id)
                        .is_some_and(|item| item.entries.is_empty())
            })
            .collect();
        if !unowned.is_empty() {
            for (owner, entry) in &self.entries {
                for (path, version) in entry_versions(entry) {
                    for attachment_id in version.attachments.values() {
                        if unowned.contains(attachment_id) {
                            if let Some(attachment) = self.attachments.get_mut(attachment_id) {
                                attachment.entries.insert((*owner, path.clone()));
                            }
                        }
                    }
                }
            }
        }
        let pending = &self.pending_history_attachments;
        self.attachments.retain(|attachment_id, attachment| {
            !affected.contains(attachment_id)
                || !attachment.entries.is_empty()
                || pending.contains_key(attachment_id)
        });
    }

    /// Rebuild all reverse references after loading or bulk history changes.
    pub fn reindex_attachment_history(&mut self) {
        self.rebuild_attachment_references();
        let pending = &self.pending_history_attachments;
        self.attachments.retain(|attachment_id, attachment| {
            !attachment.entries.is_empty() || pending.contains_key(attachment_id)
        });
    }

    /// Reconstruct actual current/nested history and group ownership without
    /// deleting orphan data or altering any stored body, metadata or order.
    pub fn rebuild_attachment_references(&mut self) {
        for attachment in self.attachments.values_mut() {
            attachment.entries.clear();
        }
        for icon in self.custom_icons.values_mut() {
            icon.entries.clear();
            icon.groups.clear();
        }
        for (id, entry) in &self.entries {
            for (path, version) in entry_versions(entry) {
                for attachment_id in version.attachments.values() {
                    if let Some(attachment) = self.attachments.get_mut(attachment_id) {
                        attachment.entries.insert((*id, path.clone()));
                    }
                }
                if let Some(Icon::Custom(icon_id)) = &version.icon {
                    if let Some(icon) = self.custom_icons.get_mut(icon_id) {
                        icon.entries.insert((*id, path));
                    }
                }
            }
        }
        for (id, group) in &self.groups {
            if let Some(Icon::Custom(icon_id)) = &group.icon {
                if let Some(icon) = self.custom_icons.get_mut(icon_id) {
                    icon.groups.insert(*id);
                }
            }
        }
    }

    /// Prepare two temporary merge clones with one content-based binary namespace.
    /// Protection flags are part of identity; hashes index candidates but exact
    /// byte comparison decides equality. Existing orphan header bytes remain.
    #[cfg(feature = "_merge")]
    pub fn prepare_attachment_merge(
        &mut self,
        source: &mut Self,
    ) -> Result<AttachmentMergeState, AttachmentMergeError> {
        if self.has_pending_history() || source.has_pending_history() {
            return Err(AttachmentMergeError::PendingHistory);
        }
        let mut source_ids = std::collections::HashSet::new();
        for entry in source.entries.values() {
            collect_entry_attachment_ids(entry, &mut source_ids);
        }
        let mut dest_ids = std::collections::HashSet::new();
        for entry in self.entries.values() {
            collect_entry_attachment_ids(entry, &mut dest_ids);
        }
        if source_ids
            .iter()
            .any(|id| !source.attachments.contains_key(id))
            || dest_ids.iter().any(|id| !self.attachments.contains_key(id))
        {
            return Err(AttachmentMergeError::MissingPayload);
        }
        let original_orphans = self
            .attachments
            .keys()
            .filter(|id| !dest_ids.contains(id))
            .copied()
            .collect();
        let (mut index, dest_map) = self.canonical_attachment_index();
        for entry in self.entries.values_mut() {
            remap_entry_attachment_ids(entry, &dest_map);
        }
        let source_map = self.import_attachment_ids(source, source_ids, &mut index);
        for entry in source.entries.values_mut() {
            remap_entry_attachment_ids(entry, &source_map);
        }
        // Move existing source values into their remapped slots rather than
        // cloning the entire destination binary pool into a third copy.
        let mut remapped = HashMap::new();
        for (id, mut attachment) in std::mem::take(&mut source.attachments) {
            if let Some(mapped) = source_map.get(&id) {
                attachment.id = *mapped;
                attachment.entries.clear();
                remapped.entry(*mapped).or_insert(attachment);
            }
        }
        source.attachments = remapped;
        source.rebuild_attachment_references();
        // Entry creation and deletion precede merge-log completion. Keep every
        // prepared binary alive while its new reverse owners are still pending.
        self.pending_history_attachments
            .extend(self.attachments.keys().copied().map(|id| (id, 1)));
        self.rebuild_attachment_references();
        Ok(AttachmentMergeState {
            prepared_ids: self.attachments.keys().copied().collect(),
            original_orphans,
        })
    }

    /// Apply current binary references only for actual source content winners.
    /// Histories already carry the prepared namespace; no timestamp decisions
    /// are repeated here and later-deleted entries are not resurrected.
    #[cfg(feature = "_merge")]
    pub fn complete_attachment_merge(&mut self, source: &Self, log: &crate::db::merge::MergeLog) {
        use crate::db::merge::{MergeEventTarget, MergeEventType};
        for event in &log.events {
            if matches!(
                event.event_type,
                MergeEventType::Created | MergeEventType::Updated
            ) {
                if let MergeEventTarget::Entry(id) = event.target {
                    if let (Some(dest), Some(source)) =
                        (self.entries.get_mut(&id), source.entries.get(&id))
                    {
                        dest.attachments.clone_from(&source.attachments);
                    }
                }
            }
        }
        self.rebuild_attachment_references();
        self.pending_history_attachments.clear();
    }

    /// Collect only prepared binaries that have no final current/history owner.
    /// Preexisting orphan headers and binaries added after preparation remain.
    /// This must run after the caller restores all retained versions and bins.
    #[cfg(feature = "_merge")]
    pub fn finalize_attachment_merge(
        &mut self,
        state: AttachmentMergeState,
    ) -> Result<(), AttachmentMergeError> {
        if self.has_pending_history() {
            return Err(AttachmentMergeError::PendingHistory);
        }
        let mut owned = std::collections::HashSet::new();
        for entry in self.entries.values() {
            collect_entry_attachment_ids(entry, &mut owned);
        }
        if owned.iter().any(|id| !self.attachments.contains_key(id)) {
            return Err(AttachmentMergeError::MissingPayload);
        }
        self.attachments.retain(|id, _| {
            !state.prepared_ids.contains(id)
                || state.original_orphans.contains(id)
                || owned.contains(id)
        });
        Ok(())
    }

    /// Restore binary references for complete entry/version trees cloned from
    /// source (e.g. a detached local recycle bin). The layout must still match.
    /// Import every referenced version before installing any of its maps.
    #[cfg(feature = "_merge")]
    pub fn copy_entry_attachment_versions_from(
        &mut self,
        source: &Self,
        ids: &[EntryId],
    ) -> Result<(), AttachmentMergeError> {
        if ids.is_empty() {
            return Ok(());
        }
        let mut payload_ids = std::collections::HashSet::new();
        for id in ids {
            let dest = self
                .entries
                .get(id)
                .ok_or(AttachmentMergeError::MissingEntry)?;
            let original = source
                .entries
                .get(id)
                .ok_or(AttachmentMergeError::MissingEntry)?;
            if !same_attachment_version_layout(dest, original) {
                return Err(AttachmentMergeError::VersionMismatch);
            }
            collect_entry_attachment_ids(original, &mut payload_ids);
        }
        if payload_ids
            .iter()
            .any(|id| !source.attachments.contains_key(id))
        {
            return Err(AttachmentMergeError::MissingPayload);
        }
        let (mut index, _) = self.canonical_attachment_index();
        let map = self.import_attachment_ids(source, payload_ids, &mut index);
        for id in ids {
            // Validation above established both entry trees and matching layout.
            let dest = self
                .entries
                .get_mut(id)
                .ok_or(AttachmentMergeError::MissingEntry)?;
            let original = source
                .entries
                .get(id)
                .ok_or(AttachmentMergeError::MissingEntry)?;
            dest.attachments.clone_from(&original.attachments);
            if let Some(history) = &mut dest.history {
                fn copy_maps(dest: &mut Entry, source: &Entry) {
                    dest.attachments.clone_from(&source.attachments);
                    if let (Some(dest), Some(source)) = (&mut dest.history, &source.history) {
                        for (dest, source) in dest.entries.iter_mut().zip(&source.entries) {
                            copy_maps(dest, source);
                        }
                    }
                }
                if let Some(original) = &original.history {
                    for (dest, source) in history.entries.iter_mut().zip(&original.entries) {
                        copy_maps(dest, source);
                    }
                }
            }
            remap_entry_attachment_ids(dest, &map);
        }
        self.rebuild_attachment_references();
        Ok(())
    }

    #[cfg(feature = "_merge")]
    fn canonical_attachment_index(&self) -> (AttachmentIndex, HashMap<AttachmentId, AttachmentId>) {
        let mut ids: Vec<_> = self.attachments.keys().copied().collect();
        ids.sort_by_key(|id| id.id());
        let mut index: AttachmentIndex = HashMap::new();
        let mut map = HashMap::new();
        for id in ids {
            let data = &self.attachments[&id].data;
            let candidates = index.entry(attachment_fingerprint(data)).or_default();
            let canonical = candidates
                .iter()
                .find(|candidate| self.attachments[candidate].data == *data)
                .copied();
            let canonical = canonical.unwrap_or_else(|| {
                candidates.push(id);
                id
            });
            map.insert(id, canonical);
        }
        (index, map)
    }

    #[cfg(feature = "_merge")]
    fn import_attachment_ids(
        &mut self,
        source: &Self,
        ids: std::collections::HashSet<AttachmentId>,
        index: &mut AttachmentIndex,
    ) -> HashMap<AttachmentId, AttachmentId> {
        let mut ids: Vec<_> = ids.into_iter().collect();
        ids.sort_by_key(|id| id.id());
        let mut map = HashMap::new();
        let mut next_id = AttachmentId::next_free(self).id();
        for id in ids {
            let data = &source.attachments[&id].data;
            let candidates = index.entry(attachment_fingerprint(data)).or_default();
            let existing = candidates
                .iter()
                .find(|candidate| self.attachments[candidate].data == *data)
                .copied();
            let dest_id = existing.unwrap_or_else(|| {
                while self.attachments.contains_key(&AttachmentId::new(next_id)) {
                    next_id += 1;
                }
                let dest_id = AttachmentId::new(next_id);
                next_id += 1;
                self.attachments.insert(
                    dest_id,
                    Attachment {
                        id: dest_id,
                        entries: Default::default(),
                        data: data.clone(),
                    },
                );
                candidates.push(dest_id);
                dest_id
            });
            map.insert(id, dest_id);
        }
        map
    }

    /// Get the number of custom icons in the database
    pub fn num_custom_icons(&self) -> usize {
        self.custom_icons.len()
    }

    /// Get the number of entries in the database
    pub fn num_entries(&self) -> usize {
        self.entries.len()
    }

    /// Get the number of groups in the database, including the root group and the recycle bin (if it exists)
    pub fn num_groups(&self) -> usize {
        self.groups.len()
    }

    /// Iterate over all attachments with immutable access.
    pub fn iter_all_attachments(&self) -> impl Iterator<Item = AttachmentRef<'_>> + '_ {
        self.attachments
            .keys()
            .map(move |id| AttachmentRef::new(self, *id))
    }

    /// Iterate over all attachments with mutable access. The provided closure is
    /// called for each `AttachmentMut` and borrows are limited to the closure body.
    pub fn foreach_attachment_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(AttachmentMut<'_>),
    {
        let ids: Vec<AttachmentId> = self.attachments.keys().copied().collect();
        for id in ids {
            f(AttachmentMut::new(self, id));
        }
    }

    /// Iterate over all entries with immutable access.
    pub fn iter_all_entries(&self) -> impl Iterator<Item = EntryRef<'_>> + '_ {
        self.entries.keys().map(move |id| EntryRef::new(self, *id))
    }

    /// Iterate over all entries with mutable access. The provided closure is
    /// called for each `EntryMut` and borrows are limited to the closure body.
    pub fn foreach_entry_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(EntryMut<'_>),
    {
        let ids: Vec<EntryId> = self.entries.keys().copied().collect();
        for id in ids {
            f(EntryMut::new(self, id));
        }
    }

    /// Iterate over all custom icons with immutable access.
    pub fn iter_all_custom_icons(&self) -> impl Iterator<Item = CustomIconRef<'_>> + '_ {
        self.custom_icons
            .keys()
            .map(move |id| CustomIconRef::new(self, *id))
    }

    /// Iterate over all custom icons with mutable access. The provided closure is
    /// called for each `CustomIconMut` and borrows are limited to the closure body.
    pub fn foreach_custom_icon_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(CustomIconMut<'_>),
    {
        let ids: Vec<CustomIconId> = self.custom_icons.keys().copied().collect();
        for id in ids {
            f(CustomIconMut::new(self, id));
        }
    }

    /// Iterate over all groups with immutable access. This includes the root group and the recycle
    /// bin (if it exists).
    pub fn iter_all_groups(&self) -> impl Iterator<Item = GroupRef<'_>> + '_ {
        self.groups.keys().map(move |id| GroupRef::new(self, *id))
    }

    /// Iterate over all groups with mutable access. The provided closure is
    /// called for each `GroupMut` and borrows are limited to the closure body.
    pub fn foreach_group_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(GroupMut<'_>),
    {
        let ids: Vec<GroupId> = self.groups.keys().copied().collect();
        for id in ids {
            f(GroupMut::new(self, id));
        }
    }

    /// Get an immutable reference to the attachment with the given ID, if it exists
    pub fn attachment(&self, id: AttachmentId) -> Option<AttachmentRef<'_>> {
        self.attachments
            .contains_key(&id)
            .then(move || AttachmentRef::new(self, id))
    }

    /// Get a mutable reference to the attachment with the given ID, if it exists
    pub fn attachment_mut(&mut self, id: AttachmentId) -> Option<AttachmentMut<'_>> {
        self.attachments
            .contains_key(&id)
            .then(move || AttachmentMut::new(self, id))
    }

    /// Get an immutable reference to the custom icon with the given ID, if it exists
    pub fn custom_icon(&self, id: CustomIconId) -> Option<CustomIconRef<'_>> {
        self.custom_icons
            .contains_key(&id)
            .then(move || CustomIconRef::new(self, id))
    }

    /// Get a mutable reference to the custom icon with the given ID, if it exists
    pub fn custom_icon_mut(&mut self, id: CustomIconId) -> Option<CustomIconMut<'_>> {
        self.custom_icons
            .contains_key(&id)
            .then(move || CustomIconMut::new(self, id))
    }

    /// Get an immutable reference to the entry with the given ID, if it exists
    pub fn entry(&self, id: EntryId) -> Option<EntryRef<'_>> {
        self.entries
            .contains_key(&id)
            .then(move || EntryRef::new(self, id))
    }

    /// Duplicate a complete group immediately after its source sibling.
    /// Matches PwGroup.Duplicate: fresh group/current/history UUIDs and new
    /// current creation/access times, preserving all other metadata and literal
    /// references. Resources remain shared native pool objects with new owners.
    /// Validation errors precede all mutation; the caller owns publication.
    pub fn duplicate_group(
        &mut self,
        source_id: GroupId,
        copy_history: bool,
    ) -> Result<DuplicatedGroup, &'static str> {
        if self.has_pending_history() {
            return Err("Resource history or merge leases are still active");
        }
        if source_id == self.root {
            return Err("Cannot duplicate the root group");
        }
        let source = self
            .groups
            .get(&source_id)
            .ok_or("Group to duplicate is missing")?;
        let parent = source.parent.ok_or("Cannot duplicate the root group")?;
        let parent_group = self.groups.get(&parent).ok_or("Group parent is missing")?;
        let mut siblings = parent_group.group_ids().collect::<Vec<_>>();
        let at = siblings
            .iter()
            .position(|id| *id == source_id)
            .ok_or("Group parent link is invalid")?;
        let mut pending = vec![source_id];
        let mut groups = Vec::new();
        let mut entries = Vec::new();
        let mut seen_groups = std::collections::HashSet::new();
        let mut seen_entries = std::collections::HashSet::new();
        while let Some(id) = pending.pop() {
            if id == parent || !seen_groups.insert(id) {
                return Err("Invalid group hierarchy");
            }
            let group = self.groups.get(&id).ok_or("Descendant group is missing")?;
            if let Some(Icon::Custom(icon)) = group.icon {
                if !self.custom_icons.contains_key(&icon) {
                    return Err("A group custom icon is missing");
                }
            }
            groups.push(id);
            for entry_id in group.entry_ids() {
                if !seen_entries.insert(entry_id) {
                    return Err("Invalid entry hierarchy");
                }
                let entry = self
                    .entries
                    .get(&entry_id)
                    .ok_or("Descendant entry is missing")?;
                if entry.parent != id {
                    return Err("Entry parent link is invalid");
                }
                for (path, version) in entry_versions(entry) {
                    if !copy_history && !path.is_empty() {
                        break;
                    }
                    if version
                        .attachments
                        .values()
                        .any(|id| !self.attachments.contains_key(id))
                    {
                        return Err("A current or historical attachment payload is missing");
                    }
                    if let Some(Icon::Custom(icon)) = version.icon {
                        if !self.custom_icons.contains_key(&icon) {
                            return Err("A current or historical custom icon is missing");
                        }
                    }
                }
                entries.push(entry_id);
            }
            let children = group.group_ids().collect::<Vec<_>>();
            for child in &children {
                if self
                    .groups
                    .get(child)
                    .ok_or("Descendant group is missing")?
                    .parent
                    != Some(id)
                {
                    return Err("Group parent link is invalid");
                }
            }
            pending.extend(children.into_iter().rev());
        }
        let mut used = self
            .groups
            .keys()
            .map(|id| id.uuid())
            .chain(self.entries.keys().map(|id| id.uuid()))
            .chain(self.custom_icons.keys().map(|id| id.uuid()))
            .chain(self.deleted_objects.keys().copied())
            .collect::<std::collections::HashSet<_>>();
        let mut fresh = || loop {
            let uuid = Uuid::new_v4();
            if used.insert(uuid) {
                break uuid;
            }
        };
        let group_ids = groups
            .iter()
            .map(|old| (*old, GroupId::from_uuid(fresh())))
            .collect::<HashMap<_, _>>();
        let entry_ids = entries
            .iter()
            .map(|old| (*old, EntryId::from_uuid(fresh())))
            .collect::<HashMap<_, _>>();
        let now = Times::now();
        let mut copied_groups = Vec::with_capacity(groups.len());
        for old in groups {
            let mut group = self.groups[&old].clone();
            group.id = group_ids[&old];
            group.parent = if old == source_id {
                Some(parent)
            } else {
                group.parent.map(|id| group_ids[&id])
            };
            group.groups = group.group_ids().map(|id| group_ids[&id]).collect();
            group.entries = group.entry_ids().map(|id| entry_ids[&id]).collect();
            group.times.creation = Some(now);
            group.times.last_access = Some(now);
            copied_groups.push(group);
        }
        let mut copied_entries = Vec::with_capacity(entries.len());
        let mut pairs = Vec::with_capacity(entries.len());
        for old in entries {
            let mut entry = self.entries[&old].clone();
            let id = entry_ids[&old];
            entry.id = id;
            entry.parent = group_ids[&entry.parent];
            let owner_parent = entry.parent;
            entry.times.creation = Some(now);
            entry.times.last_access = Some(now);
            if copy_history {
                let mut versions = vec![&mut entry];
                while let Some(version) = versions.pop() {
                    version.id = id;
                    // History has no separate persisted parent; retain one
                    // valid native owner under the fresh current group.
                    version.parent = owner_parent;
                    if let Some(history) = &mut version.history {
                        versions.extend(history.entries.iter_mut());
                    }
                }
            } else {
                entry.history = Some(History::default());
            }
            pairs.push((old, id));
            copied_entries.push(entry);
        }
        let root = group_ids[&source_id];
        siblings.insert(at + 1, root);
        for group in copied_groups {
            self.groups.insert(group.id, group);
        }
        for entry in copied_entries {
            self.entries.insert(entry.id, entry);
        }
        self.groups
            .get_mut(&parent)
            .expect("preflighted parent")
            .groups = siblings.into_iter().collect();
        self.rebuild_attachment_references();
        Ok(DuplicatedGroup {
            group: root,
            entries: pairs,
        })
    }

    /// Duplicate a complete entry within its parent, without resolving or
    /// rewriting field references. Matches PwEntry.Duplicate plus AddEntry:
    /// fresh current/history UUIDs and current creation/access/location times;
    /// all other native metadata, binary bytes and protection remain unchanged.
    /// Missing retained resources or active history leases fail before mutation.
    pub fn duplicate_entry(
        &mut self,
        source_id: EntryId,
        copy_history: bool,
    ) -> Result<EntryId, &'static str> {
        if self.has_pending_history() {
            return Err("Resource history or merge leases are still active");
        }
        let source = self
            .entries
            .get(&source_id)
            .ok_or("Entry to duplicate is missing")?;
        if !self.groups.contains_key(&source.parent) {
            return Err("Entry parent is missing");
        }
        for (path, entry) in entry_versions(source) {
            if !copy_history && !path.is_empty() {
                break;
            }
            if entry
                .attachments
                .values()
                .any(|id| !self.attachments.contains_key(id))
            {
                return Err("A current or historical attachment payload is missing");
            }
            if let Some(Icon::Custom(id)) = entry.icon {
                if !self.custom_icons.contains_key(&id) {
                    return Err("A current or historical custom icon is missing");
                }
            }
        }
        let id = loop {
            let uuid = Uuid::new_v4();
            let id = EntryId::from_uuid(uuid);
            if !self.entries.contains_key(&id)
                && !self.groups.contains_key(&GroupId::from_uuid(uuid))
                && !self
                    .custom_icons
                    .contains_key(&CustomIconId::from_uuid(uuid))
                && !self.deleted_objects.contains_key(&uuid)
            {
                break id;
            }
        };
        let mut duplicate = source.clone();
        duplicate.id = id;
        let now = Times::now();
        duplicate.times.creation = Some(now);
        duplicate.times.last_access = Some(now);
        duplicate.times.location_changed = Some(now);
        if copy_history {
            let mut pending = vec![&mut duplicate];
            while let Some(version) = pending.pop() {
                version.id = id;
                if let Some(history) = &mut version.history {
                    pending.extend(history.entries.iter_mut());
                }
            }
        } else {
            duplicate.history = Some(History::default());
        }
        if let Some(parent) = self.groups.get_mut(&duplicate.parent) {
            parent.entries.insert(id);
        }
        self.entries.insert(id, duplicate);
        self.reindex_entry_attachments(id);
        Ok(id)
    }

    /// Get a mutable reference to the entry with the given ID, if it exists
    pub fn entry_mut(&mut self, id: EntryId) -> Option<EntryMut<'_>> {
        self.entries
            .contains_key(&id)
            .then(move || EntryMut::new(self, id))
    }

    /// Get an immutable reference to the group with the given ID, if it exists
    pub fn group(&self, id: GroupId) -> Option<GroupRef<'_>> {
        self.groups
            .contains_key(&id)
            .then(move || GroupRef::new(self, id))
    }

    /// Get a mutable reference to the group with the given ID, if it exists
    pub fn group_mut(&mut self, id: GroupId) -> Option<GroupMut<'_>> {
        self.groups
            .contains_key(&id)
            .then(move || GroupMut::new(self, id))
    }

    /// Replace sibling order with an exact permutation, preserving all group metadata.
    pub fn reorder_groups(
        &mut self,
        parent_id: GroupId,
        order: &[GroupId],
    ) -> Result<(), &'static str> {
        let parent = self
            .groups
            .get_mut(&parent_id)
            .ok_or("Parent group not found")?;
        let next: indexmap::IndexSet<GroupId> = order.iter().copied().collect();
        if next.len() != order.len()
            || next.len() != parent.groups.len()
            || !next.iter().all(|id| parent.groups.contains(id))
        {
            return Err("Invalid sibling order");
        }
        parent.groups = next;
        Ok(())
    }
}

fn remap_import_references(text: &str, ids: &HashMap<Uuid, Uuid>) -> zeroize::Zeroizing<String> {
    let mut output = zeroize::Zeroizing::new(String::new());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        output.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = match rest.find('}') {
            Some(end) => end + 1,
            None => break,
        };
        let token = &rest[..end];
        let replacement = token
            .get(..5)
            .filter(|p| p.eq_ignore_ascii_case("{REF:"))
            .and_then(|_| token.get(5..token.len() - 1))
            .and_then(|body| body.split_once('@'))
            .filter(|(field, _)| field.len() == 1)
            .and_then(|(field, search)| {
                search
                    .split_once(':')
                    .filter(|(kind, _)| kind.eq_ignore_ascii_case("I"))
                    .map(|(_, id)| (field, id))
            })
            .and_then(|(field, id)| {
                Uuid::parse_str(id)
                    .ok()
                    .and_then(|id| ids.get(&id))
                    .map(|id| {
                        format!(
                            "{{REF:{}@I:{}}}",
                            field,
                            id.simple().to_string().to_uppercase()
                        )
                    })
            });
        output.push_str(replacement.as_deref().unwrap_or(token));
        rest = &rest[end..];
    }
    output.push_str(rest);
    output
}

#[cfg(test)]
mod secpivot_group_order_tests {
    use super::*;
    #[test]
    fn secpivot_group_order_validates_permutation_and_preserves_metadata() {
        let mut db = Database::new();
        let root = db.root().id();
        let a = db.root_mut().add_group().id();
        let b = db.root_mut().add_group().id();
        let c = db.group_mut(a).unwrap().add_group().id();
        let original = db.clone();
        for order in [vec![a], vec![a, a], vec![a, c], vec![a, b, c]] {
            assert!(db.reorder_groups(root, &order).is_err());
            assert_eq!(db, original);
        }
        assert!(db.reorder_groups(c, &[a, b]).is_err());
        assert_eq!(db, original);
        db.reorder_groups(root, &[b, a]).unwrap();
        assert_eq!(
            db.root().groups().map(|g| g.id()).collect::<Vec<_>>(),
            vec![b, a]
        );
        assert_eq!(db.groups.get(&a), original.groups.get(&a));
        assert_eq!(db.groups.get(&b), original.groups.get(&b));
        db.reorder_groups(root, &[a, b]).unwrap();
        assert_eq!(db, original);
    }
}

#[cfg(all(test, feature = "_merge"))]
mod secpivot_merge_attachment_tests {
    use super::*;
    #[test]
    fn secpivot_merge_rejects_missing_payload_without_mutating_clones() {
        let mut dest = Database::new();
        let mut source = dest.clone();
        let id = source.root_mut().add_entry().id();
        source
            .entries
            .get_mut(&id)
            .unwrap()
            .attachments
            .insert("synthetic.txt".into(), AttachmentId::new(999));
        let old_dest = dest.clone();
        let old_source = source.clone();
        assert!(matches!(
            dest.prepare_attachment_merge(&mut source),
            Err(AttachmentMergeError::MissingPayload)
        ));
        assert_eq!(dest, old_dest);
        assert_eq!(source, old_source);
    }
    #[test]
    fn secpivot_merge_same_bytes_deduplicate_only_with_equal_protection() {
        let mut dest = Database::new();
        let a = dest.root_mut().add_entry().id();
        dest.entry_mut(a)
            .unwrap()
            .add_attachment("same.txt", Value::protected(b"synthetic".to_vec()));
        let mut source = Database::new_with_root_id(dest.root);
        let b = source.root_mut().add_entry().id();
        source
            .entry_mut(b)
            .unwrap()
            .add_attachment("same.txt", Value::unprotected(b"synthetic".to_vec()));
        let c = source.root_mut().add_entry().id();
        source
            .entry_mut(c)
            .unwrap()
            .add_attachment("same.txt", Value::protected(b"synthetic".to_vec()));
        dest.prepare_attachment_merge(&mut source).unwrap();
        assert_eq!(dest.num_attachments(), 2);
        let original = dest
            .entry(a)
            .unwrap()
            .attachment_by_name("same.txt")
            .unwrap()
            .id();
        assert_ne!(
            source
                .entry(b)
                .unwrap()
                .attachment_by_name("same.txt")
                .unwrap()
                .id(),
            original
        );
        assert_eq!(
            source
                .entry(c)
                .unwrap()
                .attachment_by_name("same.txt")
                .unwrap()
                .id(),
            original
        );
    }
}

#[cfg(all(test, feature = "_merge"))]
mod secpivot_merge_lifetime_tests {
    use super::*;
    #[test]
    fn secpivot_merge_finalization_preserves_original_orphan_aliases_and_later_headers() {
        for orphan_first in [false, true] {
            let mut dest = Database::new();
            let active = dest.root_mut().add_entry().id();
            let orphan = dest.root_mut().add_entry().id();
            let mut orphan_id = None;
            for entry in if orphan_first {
                [orphan, active]
            } else {
                [active, orphan]
            } {
                let id = dest
                    .entry_mut(entry)
                    .unwrap()
                    .add_attachment("same.txt", Value::protected(b"synthetic-same".to_vec()))
                    .id();
                if entry == orphan {
                    orphan_id = Some(id);
                }
            }
            dest.entries.get_mut(&orphan).unwrap().attachments.clear();
            dest.rebuild_attachment_references();
            let mut source = dest.clone();
            let state = dest.prepare_attachment_merge(&mut source).unwrap();
            dest.entry_mut(active).unwrap().remove();
            dest.complete_attachment_merge(&source, &crate::db::merge::MergeLog::default());
            let late = dest.root_mut().add_entry().id();
            let late_id = dest
                .entry_mut(late)
                .unwrap()
                .add_attachment("later.txt", Value::unprotected(b"synthetic-later".to_vec()))
                .id();
            dest.entries.get_mut(&late).unwrap().attachments.clear();
            dest.rebuild_attachment_references();
            dest.finalize_attachment_merge(state).unwrap();
            assert_eq!(dest.num_attachments(), 2);
            assert_eq!(
                dest.attachment(orphan_id.unwrap())
                    .unwrap()
                    .get()
                    .as_slice(),
                b"synthetic-same"
            );
            assert_eq!(
                dest.attachment(late_id).unwrap().get().as_slice(),
                b"synthetic-later"
            );
        }
    }

    #[test]
    fn secpivot_merge_finalization_waits_for_late_nested_history_owners() {
        let mut dest = Database::new();
        let entry = dest.root_mut().add_entry().id();
        let payload = dest
            .entry_mut(entry)
            .unwrap()
            .add_attachment(
                "synthetic.txt",
                Value::protected(b"synthetic-history".to_vec()),
            )
            .id();
        let mut source = dest.clone();
        let state = dest.prepare_attachment_merge(&mut source).unwrap();
        dest.entries.get_mut(&entry).unwrap().attachments.clear();
        dest.complete_attachment_merge(&source, &crate::db::merge::MergeLog::default());
        assert!(
            dest.attachment(payload).is_some(),
            "version unions have not yet installed their owners"
        );
        let mut historical = Entry::new(dest.root);
        historical
            .attachments
            .insert("synthetic.txt".into(), payload);
        let mut outer = Entry::new(dest.root);
        outer
            .history
            .get_or_insert_default()
            .entries
            .push(historical);
        dest.entries
            .get_mut(&entry)
            .unwrap()
            .history
            .get_or_insert_default()
            .entries
            .push(outer);
        dest.finalize_attachment_merge(state).unwrap();
        assert_eq!(dest.num_attachments(), 1);
        assert_eq!(
            dest.attachment(payload).unwrap().get().as_slice(),
            b"synthetic-history"
        );
    }

    #[test]
    fn secpivot_merge_finalization_refuses_active_leases_and_missing_payloads() {
        for missing in [false, true] {
            let mut dest = Database::new();
            let entry = dest.root_mut().add_entry().id();
            let payload = dest
                .entry_mut(entry)
                .unwrap()
                .add_attachment(
                    "synthetic.txt",
                    Value::protected(b"synthetic-owned".to_vec()),
                )
                .id();
            let mut source = dest.clone();
            let state = dest.prepare_attachment_merge(&mut source).unwrap();
            if missing {
                dest.complete_attachment_merge(&source, &crate::db::merge::MergeLog::default());
                dest.attachments.remove(&payload);
            }
            let before = dest.clone();
            let leases = dest.pending_history_attachments.clone();
            let error = dest.finalize_attachment_merge(state).unwrap_err();
            assert!(matches!(
                (missing, error),
                (true, AttachmentMergeError::MissingPayload)
                    | (false, AttachmentMergeError::PendingHistory)
            ));
            assert_eq!(dest.entries, before.entries);
            assert_eq!(dest.attachments, before.attachments);
            assert_eq!(dest.pending_history_attachments, leases);
        }
    }

    #[test]
    fn secpivot_merge_shared_created_owner_survives_local_deletion() {
        let mut dest = Database::new();
        let old = {
            let mut root = dest.root_mut();
            let mut entry = root.add_entry();
            entry.add_attachment("same.txt", Value::protected(b"synthetic-shared".to_vec()));
            entry.times.last_modification = Some(Times::epoch());
            entry.id()
        };
        let mut source = dest.clone();
        source.entry_mut(old).unwrap().track_changes().remove();
        let new = source.root_mut().add_entry().id();
        source
            .entry_mut(new)
            .unwrap()
            .add_attachment("same.txt", Value::protected(b"synthetic-shared".to_vec()));
        dest.prepare_attachment_merge(&mut source).unwrap();
        let log = dest.merge(&source).unwrap();
        dest.complete_attachment_merge(&source, &log);
        assert!(dest.entry(old).is_none());
        assert!(
            dest.entry(new)
                .unwrap()
                .attachment_by_name("same.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"synthetic-shared"
        );
        assert!(dest.pending_history_attachments.is_empty());
    }
    #[test]
    fn secpivot_remove_deduplicated_attachment_names_without_panic() {
        let mut dest = Database::new();
        let id = dest.root_mut().add_entry().id();
        for name in ["first.txt", "second.txt"] {
            dest.entry_mut(id)
                .unwrap()
                .add_attachment(name, Value::protected(b"synthetic-identical".to_vec()));
        }
        let mut source = dest.clone();
        dest.prepare_attachment_merge(&mut source).unwrap();
        let log = dest.merge(&source).unwrap();
        dest.complete_attachment_merge(&source, &log);
        let entry = dest.entry(id).unwrap();
        assert_eq!(
            entry.attachment_by_name("first.txt").unwrap().id(),
            entry.attachment_by_name("second.txt").unwrap().id()
        );
        dest.entry_mut(id).unwrap().remove();
        assert_eq!(dest.num_entries(), 0);
        dest.reindex_attachment_history();
        assert_eq!(dest.num_attachments(), 0);
    }
    #[test]
    fn secpivot_merge_refuses_existing_leases_without_changing_inputs() {
        let mut dest = Database::new();
        dest.pending_history_attachments
            .insert(AttachmentId::new(7), 1);
        let mut source = Database::new();
        let old_dest = dest.clone();
        let old_source = source.clone();
        assert!(matches!(
            dest.prepare_attachment_merge(&mut source),
            Err(AttachmentMergeError::PendingHistory)
        ));
        assert_eq!(dest.entries, old_dest.entries);
        assert_eq!(source, old_source);
        assert_eq!(
            dest.pending_history_attachments.get(&AttachmentId::new(7)),
            Some(&1)
        );
    }
}

#[cfg(test)]
mod resource_history_verification_tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    fn exact(db: &Database) -> Database {
        let mut copy = db.clone();
        copy.pending_history_attachments = db.pending_history_attachments.clone();
        copy.pending_history_icons = db.pending_history_icons.clone();
        copy
    }

    fn seed() -> (Database, EntryId, CustomIconId, CustomIconId, AttachmentId) {
        let mut db = Database::new();
        db.config.kdf_config = crate::config::KdfConfig::Aes { rounds: 1 };
        let a = db.create_custom_icon(b"synthetic-icon-a".to_vec()).id();
        let b = db.create_custom_icon(b"synthetic-icon-b".to_vec()).id();
        let id = db.root_mut().add_entry().id();
        let binary;
        {
            let mut entry = db.entry_mut(id).unwrap();
            entry.set_protected("Password", "synthetic-retained-secret");
            entry.set_unprotected("Title", "current");
            entry.tags = vec!["literal tag".into(), "same".into()];
            entry.set_icon_builtin(7);
            entry.set_icon_custom(a).unwrap();
            binary = entry
                .add_attachment("one", Value::protected(vec![1, 2, 255]))
                .id();
        }
        db.entries
            .get_mut(&id)
            .unwrap()
            .attachments
            .insert("alias".into(), binary);
        db.root_mut().set_icon_builtin(48);
        db.root_mut().set_icon_custom(a).unwrap();
        db.rebuild_attachment_references();
        (db, id, a, b, binary)
    }

    fn raw_version(
        db: &Database,
        owner: EntryId,
        name: &str,
        icon: CustomIconId,
        builtin: usize,
    ) -> Entry {
        let mut version = db.entries[&owner].clone();
        version.id = EntryId::from_uuid(Uuid::new_v4());
        version
            .fields
            .insert("Title".into(), Value::unprotected(name.to_owned()));
        version.icon = Some(Icon::Custom(icon));
        version.builtin_icon = Some(builtin);
        version.history = None;
        version
    }

    fn branched() -> (Database, EntryId, CustomIconId, CustomIconId, AttachmentId) {
        let (mut db, owner, a, b, binary) = seed();
        let mut left = raw_version(&db, owner, "left", a, 11);
        left.history = Some(History {
            entries: vec![raw_version(&db, owner, "left-child", b, 12)],
        });
        let mut right = raw_version(&db, owner, "right", b, 21);
        right.history = Some(History {
            entries: vec![
                raw_version(&db, owner, "right-zero", a, 22),
                raw_version(&db, owner, "right-one", a, 23),
            ],
        });
        db.entries.get_mut(&owner).unwrap().history = Some(History {
            entries: vec![left, right],
        });
        db.rebuild_attachment_references();
        (db, owner, a, b, binary)
    }

    fn icon_paths(db: &Database, id: CustomIconId) -> BTreeSet<(Uuid, Vec<usize>, Uuid)> {
        db.custom_icon(id)
            .unwrap()
            .entries(true)
            .map(|e| {
                (
                    e.owner_id().uuid(),
                    e.history_path().to_vec(),
                    e.id().uuid(),
                )
            })
            .collect()
    }

    #[test]
    fn secpivot_resource_paths_resolve_relative_branches_and_real_different_uuids() {
        let (mut db, owner, a, b, binary) = branched();
        let current = db.entry(owner).unwrap();
        assert_eq!(current.history_path(), &[] as &[usize]);
        let right = current.historical(1).unwrap();
        let leaf = right.historical(1).unwrap();
        assert_eq!(leaf.get_title(), Some("right-one"));
        assert_eq!(leaf.history_path(), &[1, 1]);
        assert_eq!(leaf.owner_id(), owner);
        assert_ne!(leaf.id(), owner);
        assert_ne!(right.id(), leaf.id());
        assert!(right.historical(2).is_none());
        assert!(current.historical(2).is_none());
        let a_paths = icon_paths(&db, a)
            .into_iter()
            .map(|(_, path, _)| path)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            a_paths,
            vec![vec![], vec![0], vec![1, 0], vec![1, 1]]
                .into_iter()
                .collect()
        );
        assert_eq!(db.custom_icon(a).unwrap().entries(false).count(), 1);
        assert_eq!(db.custom_icon(b).unwrap().entries(false).count(), 0);
        assert_eq!(db.attachment(binary).unwrap().entries(false).count(), 1);
        assert_eq!(db.attachment(binary).unwrap().entries(true).count(), 6);
        let before = db.entries[&owner].clone();
        {
            let mut current = db.entry_mut(owner).unwrap();
            let mut right = current.historical(1).unwrap();
            let mut leaf = right.historical(1).unwrap();
            assert_eq!(leaf.as_ref().history_path(), &[1, 1]);
            leaf.set_icon_builtin(68);
            leaf.set_unprotected("Title", "targeted-leaf");
        }
        let mut expected = before;
        let leaf = &mut expected.history.as_mut().unwrap().entries[1]
            .history
            .as_mut()
            .unwrap()
            .entries[1];
        leaf.icon = Some(Icon::BuiltIn(68));
        leaf.builtin_icon = None;
        leaf.fields.insert(
            "Title".into(),
            Value::unprotected("targeted-leaf".to_owned()),
        );
        assert_eq!(db.entries[&owner], expected);
        assert_eq!(db.custom_icon(a).unwrap().entries(true).count(), 3);
    }

    #[test]
    fn secpivot_resource_paths_skip_stale_resource_mismatches_and_recheck_callback_shifts() {
        let (mut db, owner, a, b, binary) = branched();
        db.custom_icons
            .get_mut(&a)
            .unwrap()
            .entries
            .insert((owner, vec![1]));
        db.custom_icons
            .get_mut(&a)
            .unwrap()
            .entries
            .insert((owner, vec![99]));
        db.attachments
            .get_mut(&binary)
            .unwrap()
            .entries
            .insert((owner, vec![99]));
        assert_eq!(db.custom_icon(a).unwrap().entries(true).count(), 4);
        assert_eq!(db.attachment(binary).unwrap().entries(true).count(), 6);
        let mut visited = BTreeSet::new();
        db.custom_icon_mut(a).unwrap().foreach_entry_mut(
            |mut e| {
                assert_eq!(e.icon(), Some(&Icon::Custom(a)));
                assert!(visited.insert((e.owner_id().uuid(), e.history_path().to_vec())));
                // The first callback invalidates multiple other captured paths.
                if visited.len() == 1 {
                    let db = e.database_mut();
                    db.entries
                        .get_mut(&owner)
                        .unwrap()
                        .history
                        .as_mut()
                        .unwrap()
                        .retain_indices(|i| i == 1);
                }
            },
            true,
        );
        assert!(visited.len() <= 4);
        for (_, path, _) in icon_paths(&db, a) {
            let e = EntryRef::new_historical_path(&db, owner, path).unwrap();
            assert_eq!(e.icon(), Some(&Icon::Custom(a)));
        }
        assert_eq!(db.custom_icon(b).unwrap().entries(true).count(), 1);
        let mut count = 0;
        db.attachment_mut(binary).unwrap().foreach_entry_mut(
            |mut e| {
                assert!(e.attachments.values().any(|id| *id == binary));
                count += 1;
                e.remove_attachment_by_name("one");
            },
            true,
        );
        assert_eq!(count, 4);
        assert!(
            db.attachment(binary).is_some(),
            "alias still owns the payload in every survivor"
        );
    }

    #[test]
    fn secpivot_resource_paths_preserve_depth65_and_survivor_identity_after_index_retention() {
        let (mut db, owner, a, _, binary) = seed();
        let mut leaf = raw_version(&db, owner, "depth-leaf", a, 37);
        for i in 0..64 {
            let mut parent = raw_version(&db, owner, &format!("depth-{i}"), a, i % 69);
            parent.history = Some(History {
                entries: vec![leaf],
            });
            leaf = parent;
        }
        db.entries.get_mut(&owner).unwrap().history = Some(History {
            entries: vec![raw_version(&db, owner, "remove", a, 1), leaf],
        });
        db.rebuild_attachment_references();
        assert_eq!(db.custom_icon(a).unwrap().entries(true).count(), 67);
        assert_eq!(db.attachment(binary).unwrap().entries(true).count(), 67);
        let deepest = db
            .custom_icon(a)
            .unwrap()
            .entries(true)
            .map(|e| e.history_path().len())
            .max()
            .unwrap();
        assert_eq!(deepest, 65);
        let before = db.entries[&owner].history.as_ref().unwrap().entries[1].clone();
        db.entry_mut(owner)
            .unwrap()
            .history
            .as_mut()
            .unwrap()
            .retain_indices(|i| i == 1);
        db.entry_mut(owner).unwrap().reindex_attachment_history();
        assert_eq!(
            db.entries[&owner].history.as_ref().unwrap().entries[0],
            before
        );
        assert!(db
            .custom_icon(a)
            .unwrap()
            .entries(true)
            .all(|e| e.history_path().first().is_none_or(|i| *i == 0)));
        let e = EntryRef::new_historical_path(&db, owner, vec![0; 65]).unwrap();
        assert_eq!(e.get_title(), Some("depth-leaf"));
        assert_eq!(e.history_path().len(), 65);
    }

    #[test]
    fn secpivot_icon_history_leases_count_nested_same_and_different_guards_and_refuse_atomically() {
        for same in [true, false] {
            let (mut db, owner, a, b, _) = seed();
            {
                let mut entry = db.entry_mut(owner).unwrap();
                let mut outer = entry.track_changes();
                if !same {
                    outer.set_icon_custom(b).unwrap();
                }
                {
                    let mut view = outer.as_mut();
                    let mut inner = view.track_changes();
                    let mut view = inner.as_mut();
                    let db = view.database_mut();
                    assert_eq!(db.pending_history_icons[&a], if same { 2 } else { 1 });
                    if !same {
                        assert_eq!(db.pending_history_icons[&b], 1);
                    }
                    for icon in if same { vec![a] } else { vec![a, b] } {
                        let before = exact(db);
                        assert!(db.custom_icon_mut(icon).unwrap().try_remove().is_err());
                        assert_eq!(db, &before);
                        db.custom_icon_mut(icon).unwrap().remove();
                        assert_eq!(db, &before);
                    }
                }
                let mut view = outer.as_mut();
                let db = view.database_mut();
                assert_eq!(db.pending_history_icons[&a], 1);
                if !same {
                    assert!(!db.pending_history_icons.contains_key(&b));
                }
                assert!(db.has_pending_history());
            }
            assert!(!db.has_pending_history());
            assert!(db.pending_history_icons.is_empty());
            assert_eq!(
                db.entry(owner)
                    .unwrap()
                    .history
                    .as_ref()
                    .unwrap()
                    .get_entries()
                    .len(),
                2
            );
            assert!(db.custom_icon(a).is_some());
            assert!(db.custom_icon(b).is_some());
            assert!(db.deleted_objects.is_empty());
        }
    }

    #[test]
    fn secpivot_icon_history_leases_release_on_drop_remove_and_panic_without_collecting_pool() {
        for mode in 0..3 {
            let (mut db, owner, a, b, binary) = seed();
            let outcome = catch_unwind(AssertUnwindSafe(|| {
                let mut entry = db.entry_mut(owner).unwrap();
                let mut tracked = entry.track_changes();
                tracked.set_icon_builtin(43);
                assert!(tracked
                    .as_mut()
                    .database_mut()
                    .custom_icon_mut(a)
                    .unwrap()
                    .try_remove()
                    .is_err());
                tracked
                    .as_mut()
                    .database_mut()
                    .attachment_mut(binary)
                    .unwrap()
                    .remove();
                assert!(tracked.as_mut().database_mut().attachment(binary).is_some());
                match mode {
                    1 => tracked.remove(),
                    2 => panic!("synthetic lease unwind"),
                    _ => drop(tracked),
                }
            }));
            assert_eq!(outcome.is_err(), mode == 2);
            assert!(!db.has_pending_history());
            assert!(db.custom_icon(a).is_some());
            assert!(db.custom_icon(b).is_some());
            assert!(!db.deleted_objects.contains_key(&a.uuid()));
            assert_eq!(db.entry(owner).is_none(), mode == 1);
            if mode != 1 {
                let current = db.entry(owner).unwrap();
                let prior = current.historical(0).unwrap();
                assert_eq!(prior.icon(), Some(&Icon::Custom(a)));
                assert_eq!(prior.icon_builtin(), Some(7));
                assert!(prior.attachment(binary).is_some());
            }
        }
    }

    #[test]
    fn secpivot_icon_only_leases_refuse_clone_export_duplicate_import_and_merge_preparation() {
        let (mut db, owner, a, _, _) = seed();
        db.entries.get_mut(&owner).unwrap().attachments.clear();
        db.rebuild_attachment_references();
        let mut source = Database::new();
        {
            let mut entry = db.entry_mut(owner).unwrap();
            let mut tracked = entry.track_changes();
            tracked.set_icon_builtin(4);
            let mut view = tracked.as_mut();
            let db = view.database_mut();
            assert!(db.pending_history_attachments.is_empty());
            assert_eq!(db.pending_history_icons[&a], 1);
            let before = exact(db);
            assert!(db.clone_export_database().is_err());
            assert!(db.duplicate_entry(owner, true).is_err());
            assert!(db.import_group_tree(source.clone(), db.root).is_err());
            #[cfg(feature = "_merge")]
            assert!(db.prepare_attachment_merge(&mut source).is_err());
            assert_eq!(db, &before);
            let copy = db.clone();
            assert!(!copy.has_pending_history());
            assert_eq!(copy.entries, db.entries);
            assert_eq!(copy.custom_icons, db.custom_icons);
            #[cfg(feature = "serialization")]
            {
                let encoded = serde_json::to_value(&*db).unwrap();
                assert!(encoded.get("pending_history_icons").is_none());
                assert!(encoded.get("pending_history_attachments").is_none());
            }
        }
        assert!(!db.has_pending_history());
    }

    #[test]
    fn secpivot_resource_paths_recover_other_unindexed_nested_alias_owners_before_collection() {
        let (mut db, owner, a, b, binary) = seed();
        let other = db.root_mut().add_entry().id();
        let mut nested = raw_version(&db, owner, "unindexed-owner", b, 9);
        nested.parent = db.root;
        nested.history = Some(History {
            entries: vec![raw_version(&db, owner, "deep-shared", a, 8)],
        });
        db.entries.get_mut(&other).unwrap().history = Some(History {
            entries: vec![nested],
        });
        // Deliberately leave the other owner's reverse index stale.
        db.entry_mut(owner)
            .unwrap()
            .remove_attachment_by_name("one");
        assert!(db.attachment(binary).is_some());
        db.entry_mut(owner)
            .unwrap()
            .remove_attachment_by_name("alias");
        assert!(
            db.attachment(binary).is_some(),
            "actual nested owners must be recovered before collection"
        );
        assert_eq!(db.attachment(binary).unwrap().entries(true).count(), 2);
        let orphan = db.create_custom_icon(b"synthetic-orphan".to_vec()).id();
        db.entry_mut(owner).unwrap().remove();
        assert!(db.attachment(binary).is_some());
        assert!(db.custom_icon(a).is_some());
        assert!(db.custom_icon(orphan).is_some());
        assert!(db
            .custom_icon(a)
            .unwrap()
            .entries(true)
            .all(|e| e.owner_id() != owner));
        db.attachment_mut(binary).unwrap().remove();
        assert!(db.attachment(binary).is_none());
        assert!(entry_versions(&db.entries[&other]).all(|(_, e)| e.attachments.is_empty()));
    }

    #[test]
    fn secpivot_resource_paths_duplicate_and_import_keep_nested_tree_resources_and_reject_missing_leaf(
    ) {
        let (mut db, owner, a, _, binary) = branched();
        let original = db.entries[&owner].clone();
        let duplicate = db.duplicate_entry(owner, true).unwrap();
        let copy = &db.entries[&duplicate];
        assert_eq!(
            entry_versions(copy).count(),
            entry_versions(&original).count()
        );
        for (path, version) in entry_versions(copy) {
            assert_eq!(version.id(), duplicate);
            assert_eq!(
                version.icon_builtin(),
                entry_versions(&original)
                    .find(|(p, _)| p == &path)
                    .unwrap()
                    .1
                    .icon_builtin()
            );
            assert!(version
                .attachments
                .values()
                .all(|id| db.attachments.contains_key(id)));
        }
        assert_eq!(db.attachment(binary).unwrap().entries(true).count(), 12);
        assert!(db
            .custom_icon(a)
            .unwrap()
            .entries(true)
            .any(|e| e.owner_id() == duplicate && e.history_path() == [1, 1]));
        let mut destination = Database::new();
        let root = destination.root;
        let imported = destination.import_group_tree(db.clone(), root).unwrap();
        assert!(destination.group(imported).is_some());
        assert!(destination
            .iter_all_entries()
            .all(|e| e.history.as_ref().unwrap().get_entries()[1]
                .history
                .as_ref()
                .unwrap()
                .get_entries()
                .len()
                == 2));
        assert_eq!(
            destination
                .iter_all_attachments()
                .next()
                .unwrap()
                .entries(true)
                .count(),
            12
        );
        let mut broken = db.clone();
        broken
            .entries
            .get_mut(&owner)
            .unwrap()
            .history
            .as_mut()
            .unwrap()
            .entries[1]
            .history
            .as_mut()
            .unwrap()
            .entries[1]
            .attachments
            .insert("missing".into(), AttachmentId::new(usize::MAX));
        let before = destination.clone();
        assert!(destination.import_group_tree(broken, root).is_err());
        assert_eq!(destination, before);
        let before = exact(&db);
        db.custom_icons.remove(&a);
        let missing_before = exact(&db);
        assert!(db.duplicate_entry(owner, true).is_err());
        assert_eq!(db, missing_before);
        assert_ne!(db, before);
    }

    #[test]
    fn secpivot_resource_paths_kdbx_and_plain_xml_reopen_preserve_nested_ids_icons_aliases_and_fallbacks(
    ) {
        let (db, owner, a, b, binary) = branched();
        let mut encrypted = Vec::new();
        db.save(
            &mut encrypted,
            crate::DatabaseKey::new().with_password("synthetic-master"),
        )
        .unwrap();
        let reopened = Database::open(
            &mut encrypted.as_slice(),
            crate::DatabaseKey::new().with_password("synthetic-master"),
        )
        .unwrap();
        for candidate in [&db, &reopened] {
            assert_eq!(
                candidate
                    .entry(owner)
                    .unwrap()
                    .historical(1)
                    .unwrap()
                    .historical(1)
                    .unwrap()
                    .history_path(),
                &[1, 1]
            );
            assert_eq!(
                candidate
                    .entry(owner)
                    .unwrap()
                    .historical(1)
                    .unwrap()
                    .historical(1)
                    .unwrap()
                    .get_title(),
                Some("right-one")
            );
            assert_eq!(
                candidate
                    .entry(owner)
                    .unwrap()
                    .historical(1)
                    .unwrap()
                    .historical(1)
                    .unwrap()
                    .icon_builtin(),
                Some(23)
            );
            assert_eq!(candidate.custom_icon(a).unwrap().entries(true).count(), 4);
            assert_eq!(candidate.custom_icon(b).unwrap().entries(true).count(), 2);
            assert_eq!(
                candidate.attachment(binary).unwrap().entries(true).count(),
                6
            );
            assert_eq!(
                candidate.entry(owner).unwrap().attachments_named().count(),
                2
            );
        }
        let xml = db.export_plain_xml().unwrap();
        let xml = Database::from_unencrypted_inner_xml(&xml, &[Value::protected(vec![1, 2, 255])])
            .unwrap();
        assert_eq!(
            xml.entry(owner)
                .unwrap()
                .historical(0)
                .unwrap()
                .historical(0)
                .unwrap()
                .get_title(),
            Some("left-child")
        );
        assert_ne!(xml.entry(owner).unwrap().historical(0).unwrap().id(), owner);
        assert_eq!(xml.custom_icon(a).unwrap().entries(true).count(), 4);
        assert_eq!(
            xml.iter_all_attachments()
                .next()
                .unwrap()
                .entries(true)
                .count(),
            6
        );
        let mut removed = reopened;
        removed.custom_icon_mut(a).unwrap().try_remove().unwrap();
        assert_eq!(removed.root().icon(), Some(&Icon::BuiltIn(48)));
        assert_eq!(
            removed.entry(owner).unwrap().icon(),
            Some(&Icon::BuiltIn(7))
        );
        assert_eq!(
            removed
                .entry(owner)
                .unwrap()
                .historical(1)
                .unwrap()
                .historical(1)
                .unwrap()
                .icon(),
            Some(&Icon::BuiltIn(23))
        );
        assert_eq!(removed.custom_icon(b).unwrap().entries(true).count(), 2);
        assert!(removed
            .entry(owner)
            .unwrap()
            .historical(1)
            .unwrap()
            .historical(1)
            .unwrap()
            .attachment(binary)
            .is_some());
    }
}
