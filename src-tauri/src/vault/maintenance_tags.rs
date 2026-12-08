//! Explicit repair of only tag arrays that the shared serializer would refuse.
use super::MaintenanceBudget;
use crate::vault::group_sorting::SortName;
use keepass::db::{EntryId, GroupId};
use keepass::Database;
use std::cmp::Ordering;
use std::collections::HashSet;

pub(super) struct RepairPlan {
    groups: Vec<GroupId>,
    entries: Vec<EntryId>,
    pub changed: usize,
}

fn invalid_tag(tag: &str) -> bool {
    tag.trim() != tag || tag.contains([',', ';', '\t'])
}

/// Official `StrUtil.NormalizeTags` order: trimmed, separator-free, unique and
/// naturally sorted (the same comparator KeePass uses on this platform).
fn normalized(tags: &[String]) -> bool {
    if tags.iter().any(|tag| invalid_tag(tag) || tag.is_empty()) {
        return false;
    }
    let mut unique = HashSet::new();
    if tags.iter().any(|tag| !unique.insert(tag.as_str())) {
        return false;
    }
    tags.windows(2)
        .all(|pair| SortName::new(&pair[0]).compare(&SortName::new(&pair[1])) != Ordering::Greater)
}

fn needs_repair(tags: &[String], budget: &mut MaintenanceBudget) -> Result<bool, String> {
    budget.check()?;
    if tags.len() > 4096 {
        return Err("标签维护处理量超限；未修改任何内容".to_owned());
    }
    let mut invalid = tags.len() == 1 && tags[0].is_empty();
    for tag in tags {
        if tag.len() > 64 * 1024 {
            return Err("标签维护处理量超限；未修改任何内容".to_owned());
        }
        budget.charge(tag.len())?;
        invalid |= invalid_tag(tag) || tag.is_empty();
    }
    Ok(invalid || !normalized(tags))
}

pub(super) fn plan(db: &Database, budget: &mut MaintenanceBudget) -> Result<RepairPlan, String> {
    let mut plan = RepairPlan {
        groups: Vec::new(),
        entries: Vec::new(),
        changed: 0,
    };
    for group in db.iter_all_groups() {
        if needs_repair(&group.tags, budget)? {
            plan.groups.push(group.id());
            plan.changed += 1;
        }
    }
    for entry in db.iter_all_entries() {
        let mut affected = false;
        let mut versions = vec![&*entry];
        while let Some(version) = versions.pop() {
            if needs_repair(&version.tags, budget)? {
                affected = true;
                plan.changed += 1;
            }
            if let Some(history) = &version.history {
                if versions.len().saturating_add(history.get_entries().len()) > 2_000_000 {
                    return Err("数据库历史版本过多；未修改任何内容".to_owned());
                }
                versions.extend(history.get_entries().iter());
            }
        }
        if affected {
            plan.entries.push(entry.id());
        }
    }
    budget.check()?;
    Ok(plan)
}

fn repair(tags: &mut Vec<String>, budget: &mut MaintenanceBudget) -> Result<usize, String> {
    if !needs_repair(tags, budget)? {
        return Ok(0);
    }
    for tag in tags.iter_mut() {
        if invalid_tag(tag) {
            *tag = tag
                .trim()
                .chars()
                .map(|ch| {
                    if matches!(ch, ',' | ';' | '\t') {
                        '.'
                    } else {
                        ch
                    }
                })
                .collect();
        }
    }
    // Official NormalizeTags: drop empties, deduplicate, natural sort.
    tags.retain(|tag| !tag.is_empty());
    let mut seen = HashSet::new();
    tags.retain(|tag| seen.insert(tag.clone()));
    let mut keyed: Vec<(SortName, String)> = tags
        .drain(..)
        .map(|tag| {
            let key = SortName::new(&tag);
            (key, tag)
        })
        .collect();
    keyed.sort_by(|a, b| a.0.compare(&b.0).then_with(|| a.1.cmp(&b.1)));
    tags.extend(keyed.into_iter().map(|(_, tag)| tag));
    Ok(1)
}

pub(super) fn apply(
    db: &mut Database,
    plan: &RepairPlan,
    budget: &mut MaintenanceBudget,
) -> Result<(), String> {
    let mut changed = 0;
    for id in &plan.groups {
        let mut group = db.group_mut(*id).ok_or("分组结构无效")?;
        changed += repair(&mut group.tags, budget)?;
    }
    for id in &plan.entries {
        let mut entry = db.entry_mut(*id).ok_or("条目结构无效")?;
        changed += repair(&mut entry.tags, budget)?;
        if let Some(history) = &mut entry.history {
            history.try_visit_tags_mut(|tags| {
                changed += repair(tags, budget)?;
                Ok::<(), String>(())
            })?;
        }
    }
    budget.check()?;
    if changed != plan.changed {
        return Err("标签维护来源已改变；未修改任何内容".to_owned());
    }
    Ok(())
}
