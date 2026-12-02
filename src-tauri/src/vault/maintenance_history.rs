//! Explicit age-based top-level history membership removal.
use super::MaintenanceBudget;
use chrono::NaiveDateTime;
use keepass::db::{EntryId, Times};
use keepass::Database;
use std::collections::HashSet;

pub(super) struct HistoryPlan {
    entries: Vec<(EntryId, HashSet<usize>)>,
    pub deleted: usize,
}

pub(super) fn plan(
    db: &Database,
    days: u32,
    budget: &mut MaintenanceBudget,
) -> Result<HistoryPlan, String> {
    let cutoff: NaiveDateTime = Times::now()
        .checked_sub_signed(chrono::Duration::days(i64::from(days)))
        .ok_or("历史维护日期无效；未修改任何内容")?;
    let mut plan = HistoryPlan {
        entries: Vec::new(),
        deleted: 0,
    };
    for entry in db.iter_all_entries() {
        budget.check()?;
        let Some(history) = &entry.history else {
            continue;
        };
        let mut removed = HashSet::new();
        for (index, version) in history.get_entries().iter().enumerate() {
            budget.check()?;
            // Missing dates never acquire a fabricated age. Equality is old
            // enough; a future version remains even with a zero-day interval.
            if version
                .times
                .last_modification
                .is_some_and(|date| date <= cutoff)
            {
                budget.charge(std::mem::size_of::<usize>())?;
                removed.insert(index);
                plan.deleted += 1;
            }
            let mut nested = vec![version];
            while let Some(item) = nested.pop() {
                budget.check()?;
                if let Some(child) = &item.history {
                    if nested.len().saturating_add(child.get_entries().len()) > 2_000_000 {
                        return Err("数据库历史版本过多；未修改任何内容".to_owned());
                    }
                    nested.extend(child.get_entries().iter());
                }
            }
        }
        if !removed.is_empty() {
            plan.entries.push((entry.id(), removed));
        }
    }
    budget.check()?;
    Ok(plan)
}

pub(super) fn apply(
    db: &mut Database,
    plan: &HistoryPlan,
    budget: &mut MaintenanceBudget,
) -> Result<(), String> {
    let mut deleted = 0;
    for (id, removed) in &plan.entries {
        budget.check()?;
        let mut entry = db.entry_mut(*id).ok_or("条目结构无效")?;
        let history = entry.history.as_mut().ok_or("历史维护来源已改变")?;
        if removed
            .iter()
            .any(|index| *index >= history.get_entries().len())
        {
            return Err("历史维护来源已改变；未修改任何内容".to_owned());
        }
        deleted += history.retain_indices(|index| !removed.contains(&index));
        entry.reindex_attachment_history();
    }
    budget.check()?;
    if deleted != plan.deleted {
        return Err("历史维护来源已改变；未修改任何内容".to_owned());
    }
    Ok(())
}
