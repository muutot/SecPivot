use super::{VaultSession, VaultState};
use keepass::db::{CustomIconId, GroupId, Icon};
use keepass::Database;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use uuid::Uuid;

#[cfg(test)]
mod tag_budget_tests {
    use super::*;

    fn database() -> (Database, keepass::db::EntryId) {
        let mut db = Database::new();
        db.root_mut().tags = vec![" invalid;root ".into()];
        let id = db.root_mut().add_entry().id();
        db.entry_mut(id).unwrap().tags = vec!["invalid,entry".into()];
        (db, id)
    }

    #[test]
    fn tag_repair_preflight_limits_refuse_without_source_changes() {
        for kind in ["steps", "bytes", "deadline", "tag-size", "tag-count"] {
            let (mut db, id) = database();
            if kind == "tag-size" {
                db.entry_mut(id).unwrap().tags = vec!["x".repeat(64 * 1024 + 1)];
            }
            if kind == "tag-count" {
                db.entry_mut(id).unwrap().tags = vec!["x".into(); 4097];
            }
            let before = db.clone();
            let mut budget = MaintenanceBudget::new(&db).unwrap();
            if kind == "steps" {
                budget.steps = 0;
            }
            if kind == "bytes" {
                budget.bytes = 0;
            }
            if kind == "deadline" {
                budget.deadline = Instant::now() - Duration::from_secs(1);
            }
            assert!(tags::plan(&db, &mut budget).is_err(), "{kind}");
            assert_eq!(db, before, "{kind}");
        }
    }

    #[test]
    fn tag_repair_follows_official_normalize_tags_deduplicate_and_natural_order() {
        let (mut db, id) = database();
        db.entry_mut(id).unwrap().tags = vec![
            "tag10".into(),
            "tag2".into(),
            "Tag1".into(),
            " tag2 ".into(),
            "".into(),
            "b,a".into(),
        ];
        let mut budget = MaintenanceBudget::new(&db).unwrap();
        let plan = tags::plan(&db, &mut budget).unwrap();
        assert_eq!(plan.changed, 2);
        let mut candidate = db.clone();
        tags::apply(&mut candidate, &plan, &mut budget).unwrap();
        // Official order: natural comparison (tag2 before tag10), case-insensitive
        // on this platform, separators replaced, duplicates and empties removed.
        let repaired = &candidate.entry(id).unwrap().tags;
        assert_eq!(repaired.len(), 4);
        assert_eq!(repaired.iter().filter(|tag| *tag == "tag2").count(), 1);
        assert!(!repaired.iter().any(|tag| tag.is_empty()));
        assert!(repaired.contains(&"b.a".into()));
        let position = |name: &str| repaired.iter().position(|tag| tag == name).unwrap();
        assert!(position("tag2") < position("tag10"));
        // A list already in official order is left untouched (no repair planned).
        db.entry_mut(id).unwrap().tags = vec!["a".into(), "b".into()];
        let mut budget = MaintenanceBudget::new(&db).unwrap();
        let plan = tags::plan(&db, &mut budget).unwrap();
        assert_eq!(plan.changed, 1, "only the root's invalid tag remains");
    }

    #[test]
    fn tag_repair_partial_application_is_confined_to_private_candidate_on_failure() {
        let (source, id) = database();
        let before = source.clone();
        let mut budget = MaintenanceBudget::new(&source).unwrap();
        let plan = tags::plan(&source, &mut budget).unwrap();
        assert_eq!(plan.changed, 2);
        let mut candidate = source.clone();
        candidate.entry_mut(id).unwrap().tags = vec!["x".repeat(64 * 1024 + 1)];
        assert!(tags::apply(&mut candidate, &plan, &mut budget).is_err());
        assert_eq!(
            candidate.root().tags,
            ["invalid.root"],
            "one candidate list was already repaired"
        );
        assert_eq!(
            source, before,
            "source is never adopted on candidate failure"
        );
    }

    #[test]
    fn tag_repair_changed_plan_and_shared_application_budget_refuse() {
        for kind in ["plan", "steps", "bytes", "deadline"] {
            let (source, id) = database();
            let mut budget = MaintenanceBudget::new(&source).unwrap();
            let plan = tags::plan(&source, &mut budget).unwrap();
            let mut candidate = source.clone();
            if kind == "plan" {
                candidate.entry_mut(id).unwrap().tags = vec!["valid".into()];
            }
            if kind == "steps" {
                budget.steps = 0;
            }
            if kind == "bytes" {
                budget.bytes = 0;
            }
            if kind == "deadline" {
                budget.deadline = Instant::now() - Duration::from_secs(1);
            }
            assert!(
                tags::apply(&mut candidate, &plan, &mut budget).is_err(),
                "{kind}"
            );
            assert_eq!(source.root().tags, [" invalid;root "]);
            assert_eq!(source.entry(id).unwrap().tags, ["invalid,entry"]);
        }
    }
}

#[path = "maintenance_duplicates.rs"]
mod duplicates;
#[path = "maintenance_history.rs"]
mod history;
#[path = "maintenance_tags.rs"]
mod tags;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DatabaseMaintenanceKind {
    DuplicateEntries,
    EmptyGroups,
    UnusedIcons,
    RepairTags,
    OldHistory,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseMaintenanceOffer {
    pub token: String,
    pub revision: u64,
    pub history_days: u32,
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
            history_days: self
                .require_db()?
                .meta
                .maintenance_history_days
                .and_then(|days| u32::try_from(days).ok())
                .filter(|days| *days <= 3650)
                .unwrap_or(365),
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
        self.maintain_database_with_history_days(kind, expected_revision, lifetime, None)
    }

    pub(crate) fn maintain_database_with_history_days(
        &mut self,
        kind: DatabaseMaintenanceKind,
        expected_revision: u64,
        lifetime: Uuid,
        history_days: Option<u32>,
    ) -> Result<DatabaseMaintenanceResult, String> {
        if history_days.is_some_and(|days| days > 3650)
            || (history_days.is_some() && !matches!(kind, DatabaseMaintenanceKind::OldHistory))
        {
            return Err("历史维护天数无效；未修改任何内容".to_owned());
        }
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
                let deleted_at = keepass::db::Times::now();
                for id in &ids {
                    candidate
                        .custom_icon_mut(*id)
                        .ok_or_else(|| "图标不存在".to_owned())?
                        .remove();
                    candidate
                        .deleted_objects
                        .insert(id.uuid(), Some(deleted_at));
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
            DatabaseMaintenanceKind::OldHistory => {
                let days = history_days.unwrap_or_else(|| {
                    db.meta
                        .maintenance_history_days
                        .and_then(|days| u32::try_from(days).ok())
                        .filter(|days| *days <= 3650)
                        .unwrap_or(365)
                });
                let plan = history::plan(db, days, &mut budget)?;
                let remember_days = db.meta.maintenance_history_days != Some(days as usize);
                if plan.deleted == 0 && !remember_days {
                    return Ok(DatabaseMaintenanceResult {
                        kind,
                        deleted: 0,
                        changed: 0,
                        state: self.snapshot_without_icons()?,
                    });
                }
                let mut candidate = db.clone();
                history::apply(&mut candidate, &plan, &mut budget)?;
                candidate.meta.maintenance_history_days = Some(days as usize);
                (candidate, plan.deleted, 0, false)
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
