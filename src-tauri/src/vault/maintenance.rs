use super::{VaultSession, VaultState};
use keepass::db::{CustomIconId, GroupId, Icon};
use keepass::Database;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use uuid::Uuid;

#[path = "maintenance_duplicates.rs"]
mod duplicates;
#[path = "maintenance_tags.rs"]
mod tags;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DatabaseMaintenanceKind {
    DuplicateEntries,
    EmptyGroups,
    UnusedIcons,
    RepairTags,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseMaintenanceOffer {
    pub token: String,
    pub revision: u64,
}

/// Bounds analysis before the source database is cloned or changed. Fingerprints
/// and borrowed plaintext stay in this native request and never enter a DTO.
struct MaintenanceBudget {
    deadline: Instant,
    steps: usize,
    bytes: usize,
}

impl MaintenanceBudget {
    fn new(db: &Database) -> Result<Self, String> {
        if db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库维护对象过多；未修改任何内容".to_owned());
        }
        Ok(Self {
            deadline: Instant::now() + Duration::from_secs(5),
            steps: 2_000_000,
            bytes: 128 * 1024 * 1024,
        })
    }

    fn check(&mut self) -> Result<(), String> {
        self.steps = self
            .steps
            .checked_sub(1)
            .ok_or("数据库维护处理量超限；未修改任何内容")?;
        if Instant::now() >= self.deadline {
            return Err("数据库维护分析超时；未修改任何内容".to_owned());
        }
        Ok(())
    }

    fn charge(&mut self, bytes: usize) -> Result<(), String> {
        self.check()?;
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or("数据库维护比较数据超限；未修改任何内容")?;
        Ok(())
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseMaintenanceResult {
    pub kind: DatabaseMaintenanceKind,
    pub deleted: usize,
    /// Tag lists changed by explicit repair; no objects are deleted for this kind.
    pub changed: usize,
    pub state: VaultState,
}

fn empty_groups(db: &Database, budget: &mut MaintenanceBudget) -> Result<Vec<GroupId>, String> {
    let root = db.root().id();
    let mut stack = vec![(root, false)];
    let mut seen = HashSet::new();
    let mut removed = HashSet::new();
    let mut ordered = Vec::new();
    while let Some((id, visited)) = stack.pop() {
        budget.check()?;
        let group = db.group(id).ok_or_else(|| "分组结构无效".to_owned())?;
        if visited {
            if id != root
                && group.entries().next().is_none()
                && group.groups().all(|child| removed.contains(&child.id()))
            {
                removed.insert(id);
                ordered.push(id);
            }
        } else {
            if !seen.insert(id) {
                return Err("分组结构无效".to_owned());
            }
            stack.push((id, true));
            stack.extend(group.groups().map(|child| (child.id(), false)));
        }
    }
    budget.check()?;
    Ok(ordered)
}

fn unused_icons(
    db: &Database,
    budget: &mut MaintenanceBudget,
) -> Result<Vec<CustomIconId>, String> {
    let mut used = HashSet::new();
    for group in db.iter_all_groups() {
        budget.check()?;
        if let Some(Icon::Custom(id)) = group.icon() {
            used.insert(*id);
        }
    }
    for entry in db.iter_all_entries() {
        budget.check()?;
        let mut versions = vec![&*entry];
        while let Some(version) = versions.pop() {
            budget.check()?;
            if let Some(Icon::Custom(id)) = version.icon() {
                used.insert(*id);
            }
            if let Some(history) = &version.history {
                if versions.len().saturating_add(history.get_entries().len()) > 2_000_000 {
                    return Err("数据库历史版本过多；未修改任何内容".to_owned());
                }
                versions.extend(history.get_entries().iter());
            }
        }
    }
    let mut unused = Vec::new();
    for icon in db.iter_all_custom_icons() {
        budget.check()?;
        if !used.contains(&icon.id())
            && icon.entries(true).next().is_none()
            && icon.groups().next().is_none()
        {
            unused.push(icon.id());
        }
    }
    budget.check()?;
    Ok(unused)
}

impl VaultSession {
    pub(crate) fn database_maintenance_offer(
        &self,
        expected_revision: u64,
    ) -> Result<DatabaseMaintenanceOffer, String> {
        self.ensure_writable()?;
        self.require_db()?;
        if self.revision != expected_revision || self.history_lifetime.is_nil() {
            return Err("数据库已改变，请重新确认维护操作".to_owned());
        }
        Ok(DatabaseMaintenanceOffer {
            token: self.history_lifetime.to_string(),
            revision: self.revision,
        })
    }

    pub(crate) fn check_database_maintenance(
        &self,
        expected_revision: u64,
        lifetime: Uuid,
    ) -> Result<(), String> {
        self.database_maintenance_offer(expected_revision)?;
        if self.history_lifetime != lifetime {
            return Err("数据库已改变，请重新确认维护操作".to_owned());
        }
        Ok(())
    }

    pub(crate) fn maintain_database(
        &mut self,
        kind: DatabaseMaintenanceKind,
        expected_revision: u64,
        lifetime: Uuid,
    ) -> Result<DatabaseMaintenanceResult, String> {
        self.check_database_maintenance(expected_revision, lifetime)?;
        let db = self.require_db()?;
        let mut budget = MaintenanceBudget::new(db)?;
        let (candidate, deleted, changed, include_icons) = match kind {
            DatabaseMaintenanceKind::DuplicateEntries => {
                let ids = duplicates::duplicate_entries(db, &mut budget)?;
                if ids.is_empty() {
                    return Ok(DatabaseMaintenanceResult {
                        kind,
                        deleted: 0,
                        changed: 0,
                        state: self.snapshot_without_icons()?,
                    });
                }
                let mut candidate = db.clone();
                for id in &ids {
                    candidate
                        .entry_mut(*id)
                        .ok_or_else(|| "条目结构无效".to_owned())?
                        .track_changes()
                        .remove();
                }
                (candidate, ids.len(), 0, false)
            }
            DatabaseMaintenanceKind::EmptyGroups => {
                let ids = empty_groups(db, &mut budget)?;
                if ids.is_empty() {
                    return Ok(DatabaseMaintenanceResult {
                        kind,
                        deleted: 0,
                        changed: 0,
                        state: self.snapshot_without_icons()?,
                    });
                }
                let mut candidate = db.clone();
                for id in &ids {
                    let mut group = candidate
                        .group_mut(*id)
                        .ok_or_else(|| "分组结构无效".to_owned())?;
                    group
                        .track_changes()
                        .remove()
                        .map_err(|_| "不能删除根分组".to_owned())?;
                }
                (candidate, ids.len(), 0, false)
            }
            DatabaseMaintenanceKind::UnusedIcons => {
                let ids = unused_icons(db, &mut budget)?;
                if ids.is_empty() {
                    return Ok(DatabaseMaintenanceResult {
                        kind,
                        deleted: 0,
                        changed: 0,
                        state: self.snapshot_without_icons()?,
                    });
                }
                let mut candidate = db.clone();
                for id in &ids {
                    candidate
                        .custom_icon_mut(*id)
                        .ok_or_else(|| "图标不存在".to_owned())?
                        .remove();
                }
                (candidate, ids.len(), 0, true)
            }
            DatabaseMaintenanceKind::RepairTags => {
                let plan = tags::plan(db, &mut budget)?;
                if plan.changed == 0 {
                    return Ok(DatabaseMaintenanceResult {
                        kind,
                        deleted: 0,
                        changed: 0,
                        state: self.snapshot_without_icons()?,
                    });
                }
                let mut candidate = db.clone();
                tags::apply(&mut candidate, &plan, &mut budget)?;
                (candidate, 0, plan.changed, false)
            }
        };
        let state = self.publish_entry_candidate_snapshot(candidate, include_icons)?;
        Ok(DatabaseMaintenanceResult {
            kind,
            deleted,
            changed,
            state,
        })
    }
}
