//! Persist only selected-subtree expansion flags, without cloning vault contents.
use super::helpers::{recycle_bin_id, resolve_group_id};
use super::{EntryQuickEditOffer, MutationDelta, VaultSession};
use keepass::db::GroupId;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_GROUPS: usize = 100_000;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupExpansionResult {
    pub changed: usize,
    pub delta: MutationDelta,
}

impl VaultSession {
    pub(crate) fn group_expansion_offer(
        &self,
        revision: u64,
    ) -> Result<EntryQuickEditOffer, String> {
        let lifetime = self.custom_icon_catalog_origin(revision)?;
        Ok(EntryQuickEditOffer {
            token: lifetime.to_string(),
            revision,
        })
    }

    pub(crate) fn set_group_subtree_expanded(
        &mut self,
        uuid: &str,
        expanded: bool,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<GroupExpansionResult, String> {
        if self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("分组展开来源已改变；未修改任何内容".into());
        }
        let db = self.require_db()?;
        if db.has_pending_history() || db.num_groups() > MAX_GROUPS {
            return Err("分组展开来源尚未就绪或对象过多；未修改任何内容".into());
        }
        let source = resolve_group_id(db, uuid)?;
        let bin = recycle_bin_id(db);
        let root = db.root().id();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut pending = vec![(root, None, false)];
        let mut seen = HashSet::new();
        let mut targets: Vec<GroupId> = Vec::new();
        let mut changes = Vec::new();
        let mut source_has_descendants = false;
        while let Some((id, parent, inherited_scope)) = pending.pop() {
            if !seen.insert(id) || seen.len() > MAX_GROUPS || Instant::now() >= deadline {
                return Err("分组展开层级无效或分析超限；未修改任何内容".into());
            }
            let group = db.group(id).ok_or("分组展开来源不存在")?;
            if group.parent().map(|group| group.id()) != parent {
                return Err("分组展开层级无效；未修改任何内容".into());
            }
            let in_scope = inherited_scope || id == source;
            // build_group omits the configured empty leaf bin from snapshots.
            // Keep its unseen flag untouched and its UUID out of the delta.
            let hidden_empty_bin = Some(id) == bin
                && group.group_ids().next().is_none()
                && group.entry_ids().next().is_none();
            if in_scope && id != source && !hidden_empty_bin {
                source_has_descendants = true;
            }
            if in_scope && id != root && !hidden_empty_bin {
                targets.push(id);
                if group.is_expanded != expanded {
                    changes.push(id);
                }
            }
            for child in group.group_ids() {
                if pending.len() >= MAX_GROUPS {
                    return Err("分组展开处理量超限；未修改任何内容".into());
                }
                pending.push((child, Some(id), in_scope));
            }
        }
        if !seen.contains(&source) || seen.len() != db.num_groups() {
            return Err("分组展开来源不属于完整数据库树；未修改任何内容".into());
        }
        // Disabled leaf actions are harmless when invoked directly too.
        if !source_has_descendants {
            targets.clear();
            changes.clear();
        }
        let groups: HashMap<String, bool> = targets
            .into_iter()
            .map(|id| (id.to_string(), expanded))
            .collect();
        let changed = changes.len();
        if Instant::now() >= deadline || (changed > 0 && revision == u64::MAX) {
            return Err("分组展开分析超限；未修改任何内容".into());
        }
        // Domain validation and the target map precede the first flag write.
        // Read-only save fallback still permits non-dirty display state changes.
        if changed > 0 {
            let db = self.require_db_mut()?;
            for id in changes {
                db.group_mut(id)
                    .expect("validated expansion group")
                    .is_expanded = expanded;
            }
            self.bump_revision();
        }
        Ok(GroupExpansionResult {
            changed,
            delta: MutationDelta::GroupsExpanded {
                revision: self.revision,
                status: self.mutation_status(),
                groups,
            },
        })
    }
}
