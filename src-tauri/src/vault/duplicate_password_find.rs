//! Duplicate-password groups expose current IDs only, never values or digests.
use super::helpers::group_searching_enabled;
use super::quick_find::{Budget, Dereferencer, Row};
use super::{helpers, VaultSession, FIELD_PASSWORD};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

const MAX_OBJECTS: usize = 100_000;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DuplicatePasswordFindResult {
    pub revision: u64,
    pub groups: Vec<Vec<String>>,
}

// Keep each digest in a stable allocation when the index grows or rehashes.
// Both an unused lookup key and every retained key wipe their bytes on Drop.
struct PasswordDigest(Box<Zeroizing<[u8; 32]>>);
impl PartialEq for PasswordDigest {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_slice() == other.0.as_slice()
    }
}
impl Eq for PasswordDigest {}
impl Hash for PasswordDigest {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.as_slice().hash(state);
    }
}

impl VaultSession {
    pub(crate) fn find_duplicate_passwords(
        &self,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<DuplicatePasswordFindResult, String> {
        self.advanced_search_origin(revision)?;
        let db = self.require_db()?;
        if db.has_pending_history() || db.num_groups() > MAX_OBJECTS || db.num_entries() > MAX_OBJECTS {
            return Err("DUPLICATE_PASSWORD_FIND_LIMIT".into());
        }
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let bin = helpers::recycle_bin_id(db);
        let mut groups = HashSet::new();
        let mut entries = HashSet::new();
        let mut rows = Vec::new();
        let mut pending = vec![(db.root().id(), None, true, false)];
        // Validate the complete raw topology before reading any password.
        // Preorder is iterative, including disabled groups whose children can
        // explicitly enable searching again. Bin admission follows searching.
        while let Some((id, parent, inherited, recycled)) = pending.pop() {
            budget.step(0)?;
            if id.uuid().is_nil() || !groups.insert(id) || groups.len() > MAX_OBJECTS {
                return Err("DUPLICATE_PASSWORD_FIND_LIMIT".into());
            }
            let group = db.group(id).ok_or("DUPLICATE_PASSWORD_FIND_UNAVAILABLE")?;
            if group.parent_id() != parent {
                return Err("DUPLICATE_PASSWORD_FIND_UNAVAILABLE".into());
            }
            let searchable = group_searching_enabled(group.enable_searching, inherited);
            let recycled = recycled || bin == Some(id);
            for entry_id in group.entry_ids() {
                budget.step(0)?;
                if entry_id.uuid().is_nil() || !entries.insert(entry_id) || entries.len() > MAX_OBJECTS {
                    return Err("DUPLICATE_PASSWORD_FIND_LIMIT".into());
                }
                let entry = db.entry(entry_id).ok_or("DUPLICATE_PASSWORD_FIND_UNAVAILABLE")?;
                if entry.parent_id() != id {
                    return Err("DUPLICATE_PASSWORD_FIND_UNAVAILABLE".into());
                }
                // The shared pure resolver needs only identity and bin policy.
                // Do not copy titles, paths, tags, history or unrelated fields.
                rows.push(Row {
                    id: entry_id,
                    searchable,
                    recycled,
                    path: String::new(),
                    group_name: String::new(),
                    tags: Vec::new(),
                });
            }
            let mut children = Vec::new();
            for child in group.group_ids() {
                budget.step(0)?;
                if pending.len().saturating_add(children.len()) >= MAX_OBJECTS {
                    return Err("DUPLICATE_PASSWORD_FIND_LIMIT".into());
                }
                children.push(child);
            }
            for child in children.into_iter().rev() {
                pending.push((child, Some(id), searchable, recycled));
            }
        }
        if groups.len() != db.num_groups() || entries.len() != db.num_entries() {
            return Err("DUPLICATE_PASSWORD_FIND_UNAVAILABLE".into());
        }
        let mut resolver = Dereferencer {
            db,
            rows: &rows,
            budget: &mut budget,
            stack: Vec::new(),
            passive_values: Some(super::password_find_values::PasswordFindValues::new(
                self.path.as_deref().unwrap_or_default(),
            )),
        };
        let mut index: HashMap<PasswordDigest, Vec<usize>> = HashMap::new();
        for (position, row) in rows.iter().enumerate() {
            resolver.budget.step(0)?;
            if !row.searchable {
                continue;
            }
            let entry = db.entry(row.id).ok_or("DUPLICATE_PASSWORD_FIND_UNAVAILABLE")?;
            let password = resolver.compile_entry(
                &entry,
                entry.get(FIELD_PASSWORD).unwrap_or_default(),
                0,
            )?;
            // Quality-check flags, TAN titles and expiry do not exclude a
            // duplicate. Empty expanded passwords never form a group.
            if password.is_empty() {
                continue;
            }
            resolver.budget.step(password.len())?;
            let mut digest = Sha256::digest(password.as_bytes());
            let mut key = PasswordDigest(Box::new(Zeroizing::new([0u8; 32])));
            key.0.copy_from_slice(&digest);
            digest[..].zeroize();
            index.entry(key).or_default().push(position);
        }
        resolver.budget.step(0)?;
        let mut ordered = Vec::new();
        for (_, members) in index {
            resolver.budget.step(0)?;
            if members.len() >= 2 {
                ordered.push(members);
            }
        }
        // Official groups descend by size. Equal-size groups use their first
        // preorder member for a deterministic presentation in this client.
        ordered.sort_unstable_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
        let mut result = Vec::new();
        for members in ordered {
            let mut ids = Vec::new();
            for position in members {
                resolver.budget.step(0)?;
                ids.push(rows[position].id.uuid().to_string());
            }
            result.push(ids);
        }
        resolver.budget.step(0)?;
        Ok(DuplicatePasswordFindResult { revision: self.revision, groups: result })
    }
}
