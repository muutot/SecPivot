//! Duplicate-password groups expose current IDs only, never values or digests.
use super::quick_find::{Budget, Dereferencer};
use super::{VaultSession, FIELD_PASSWORD};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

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
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let rows = super::password_find_rows::collect_rows(
            db,
            &mut budget,
            "DUPLICATE_PASSWORD_FIND_LIMIT",
            "DUPLICATE_PASSWORD_FIND_UNAVAILABLE",
        )?;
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
            let entry = db
                .entry(row.id)
                .ok_or("DUPLICATE_PASSWORD_FIND_UNAVAILABLE")?;
            let password =
                resolver.compile_entry(&entry, entry.get(FIELD_PASSWORD).unwrap_or_default(), 0)?;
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
        Ok(DuplicatePasswordFindResult {
            revision: self.revision,
            groups: result,
        })
    }
}
