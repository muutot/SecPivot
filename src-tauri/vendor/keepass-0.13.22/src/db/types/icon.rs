use std::{
    collections::HashSet,
    ops::{Deref, DerefMut},
};

use chrono::NaiveDateTime;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    db::{EntryId, EntryMut, EntryRef, GroupId, GroupMut, GroupRef},
    Database,
};

/// Icon specification for an [Entry][crate::db::Entry] or [Group][crate::db::Group].
#[derive(Debug, Eq, PartialEq, Clone)]
#[cfg_attr(feature = "serialization", derive(serde::Serialize))]
pub enum Icon {
    /// The icon is a built-in icon specified by an index
    BuiltIn(usize),

    /// The icon is a custom icon specified by a [CustomIconId]
    Custom(CustomIconId),
}

/// A unique identifier for a [CustomIcon]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialization", derive(serde::Serialize))]
pub struct CustomIconId(Uuid);

impl std::fmt::Display for CustomIconId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl CustomIconId {
    pub(crate) fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub(crate) const fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Get the Uuid contained inside
    pub fn uuid(&self) -> Uuid {
        self.0
    }
}

/// A custom icon stored in the database, containing raw image data.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serialization", derive(serde::Serialize))]
pub struct CustomIcon {
    pub(crate) id: CustomIconId,

    pub(crate) entries: HashSet<(EntryId, Vec<usize>)>,
    pub(crate) groups: HashSet<GroupId>,

    /// Filename for the icon
    pub name: Option<String>,

    /// Last modification timestamp
    pub last_modification_time: Option<NaiveDateTime>,

    /// The raw image data
    pub data: Vec<u8>,
}

impl CustomIcon {
    /// Get the ID of this custom icon
    pub fn id(&self) -> CustomIconId {
        self.id
    }
}

impl Database {
    /// Create an unreferenced custom icon without manufacturing an entry or
    /// group. Caller owns image validation, metadata and candidate publication.
    pub fn create_custom_icon(&mut self, data: Vec<u8>) -> CustomIconMut<'_> {
        let id = loop {
            let id = CustomIconId::new();
            if !self.custom_icons.contains_key(&id)
                && !self.deleted_objects.contains_key(&id.uuid())
            {
                break id;
            }
        };
        self.custom_icons.insert(
            id,
            CustomIcon {
                id,
                entries: HashSet::new(),
                groups: HashSet::new(),
                name: None,
                last_modification_time: None,
                data,
            },
        );
        CustomIconMut::new(self, id)
    }
}

impl Deref for CustomIcon {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for CustomIcon {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

/// An immutable reference to a [CustomIcon]. Implements [Deref] to [&CustomIcon][CustomIcon]
pub struct CustomIconRef<'a> {
    database: &'a Database,
    id: CustomIconId,
}

impl CustomIconRef<'_> {
    pub(crate) fn new(database: &Database, id: CustomIconId) -> CustomIconRef<'_> {
        CustomIconRef { database, id }
    }

    /// Get an immutable reference to the database that owns this custom icon.
    pub fn database(&self) -> &Database {
        self.database
    }

    /// Get an iterator over the entries that reference this custom icon.
    ///
    /// If `include_historical` is false, only returns entries that currently reference this
    /// icon. If `include_historical` is true, also returns old versions of entries that
    /// reference this icon, even if they have been modified to no longer reference it.
    pub fn entries(&self, include_historical: bool) -> impl Iterator<Item = EntryRef<'_>> {
        self.entries.iter().filter_map(move |(id, history_path)| {
            if !include_historical && !history_path.is_empty() {
                return None;
            }
            EntryRef::new_historical_path(self.database, *id, history_path.clone())
                .filter(|entry| entry.icon == Some(Icon::Custom(self.id)))
        })
    }

    /// Get an iterator over the groups that reference this custom icon.
    pub fn groups(&self) -> impl Iterator<Item = GroupRef<'_>> {
        self.groups
            .iter()
            .map(move |&id| GroupRef::new(self.database, id))
    }
}

impl Deref for CustomIconRef<'_> {
    type Target = CustomIcon;

    #[allow(clippy::expect_used)] // CustomIconRef should only be created with valid CustomIconIds
    fn deref(&self) -> &Self::Target {
        self.database
            .custom_icons
            .get(&self.id)
            .expect("Custom icon ID always valid")
    }
}

/// A mutable reference to a [CustomIcon]. Implements [DerefMut] to [&mut CustomIcon][CustomIcon]
pub struct CustomIconMut<'a> {
    database: &'a mut Database,
    id: CustomIconId,
}

impl CustomIconMut<'_> {
    pub(crate) fn new(database: &mut Database, id: CustomIconId) -> CustomIconMut<'_> {
        CustomIconMut { database, id }
    }

    /// Get an immutable reference to this custom icon.
    pub fn as_ref(&self) -> CustomIconRef<'_> {
        CustomIconRef {
            database: self.database,
            id: self.id,
        }
    }

    /// Edit this custom icon using a closure. The closure is passed a mutable reference to this
    /// custom icon.
    pub fn edit(&mut self, f: impl FnOnce(&mut CustomIconMut<'_>)) -> &mut Self {
        f(self);
        self
    }

    /// Get a mutable reference to the database that owns this custom icon.
    pub fn database_mut(&mut self) -> &mut Database {
        self.database
    }

    /// Apply a closure to each entry that references this custom icon.
    ///
    /// The closure is passed a mutable reference to each entry. If `include_historical` is false,
    /// only applies the closure to entries that currently reference this icon.
    /// If `include_historical` is true, also applies the closure to old versions of entries that
    /// reference this icon, even if they have been modified to no longer reference it.
    pub fn foreach_entry_mut<F>(&mut self, mut f: F, include_historical: bool)
    where
        F: FnMut(EntryMut<'_>),
    {
        let icon_id = self.id;
        let entries: Vec<_> = self.entries.iter().cloned().collect();
        for (id, history_path) in entries {
            if !include_historical && !history_path.is_empty() {
                continue;
            }
            // A previous callback can remove or shift another stored version.
            // Resolve and check each real owner before constructing its handle.
            let matches = EntryRef::new_historical_path(self.database, id, history_path.clone())
                .is_some_and(|entry| entry.icon == Some(Icon::Custom(icon_id)));
            if matches {
                if let Some(entry) = EntryMut::new_historical_path(self.database, id, history_path)
                {
                    f(entry);
                }
                self.database.reindex_entry_attachments(id);
            }
        }
    }

    /// Apply a closure to each group that references this custom icon.
    pub fn foreach_group_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(GroupMut<'_>),
    {
        let groups: Vec<GroupId> = self.groups.iter().copied().collect();
        for id in groups {
            f(GroupMut::new(self.database, id));
        }
    }

    /// Remove this custom icon and its stored references. A pending tracked
    /// snapshot retains the icon; use try_remove to observe that refusal.
    pub fn remove(self) {
        let _ = self.try_remove();
    }

    /// Remove a custom icon atomically, refusing pending history owners before
    /// changing stored entries, groups, fallbacks or the icon pool.
    pub fn try_remove(self) -> Result<(), CustomIconPendingHistoryError> {
        let id = self.id;
        if self.database.pending_history_icons.contains_key(&id) {
            return Err(CustomIconPendingHistoryError(id));
        }

        // Stored history can be nested and the flat reverse index can be stale.
        // Visit the owned records, leaving all other fields and history intact.
        let mut pending: Vec<_> = self.database.entries.values_mut().collect();
        while let Some(entry) = pending.pop() {
            if entry.icon == Some(Icon::Custom(id)) {
                entry.icon = entry.builtin_icon.take().map(Icon::BuiltIn);
            }
            if let Some(history) = entry.history.as_mut() {
                pending.extend(history.entries.iter_mut());
            }
        }
        for group in self.database.groups.values_mut() {
            if group.icon == Some(Icon::Custom(id)) {
                group.icon = group.builtin_icon.take().map(Icon::BuiltIn);
            }
        }

        self.database.custom_icons.remove(&id);
        Ok(())
    }
}

impl Deref for CustomIconMut<'_> {
    type Target = CustomIcon;

    #[allow(clippy::expect_used)] // CustomIconMut should only be created with valid CustomIconIds
    fn deref(&self) -> &Self::Target {
        self.database
            .custom_icons
            .get(&self.id)
            .expect("Custom icon ID always valid")
    }
}

impl DerefMut for CustomIconMut<'_> {
    #[allow(clippy::expect_used)] // CustomIconMut should only be created with valid CustomIconIds
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.database
            .custom_icons
            .get_mut(&self.id)
            .expect("Custom icon ID always valid")
    }
}

/// Error type for when a [CustomIconId] is provided that does not exist in the database
#[derive(Error, Debug)]
#[error("Custom icon {0} not found")]
pub struct CustomIconNotFoundError(pub(crate) CustomIconId);

/// A not-yet-appended tracked snapshot still owns this custom icon.
#[derive(Error, Debug)]
#[error("Custom icon {0} has a pending history owner")]
pub struct CustomIconPendingHistoryError(pub(crate) CustomIconId);
