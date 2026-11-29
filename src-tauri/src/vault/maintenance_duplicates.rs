//! KeePass field/binary equality with bounded native analysis. Remove all
//! duplicates in one pass; retain the latest non-recycled representative.
use super::MaintenanceBudget;
use chrono::{Datelike, NaiveDateTime, Timelike};
use keepass::db::{EntryId, EntryRef};
use keepass::Database;
use std::collections::{hash_map::RandomState, HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};

const STANDARD: [&str; 5] = ["Title", "UserName", "URL", "Notes", "Password"];

fn hash_bytes(
    hasher: &mut impl Hasher,
    value: &[u8],
    budget: &mut MaintenanceBudget,
) -> Result<(), String> {
    budget.charge(value.len())?;
    hasher.write_usize(value.len());
    for part in value.chunks(4096) {
        budget.check()?;
        hasher.write(part);
    }
    Ok(())
}

fn fingerprint(
    entry: &EntryRef<'_>,
    salt: &RandomState,
    budget: &mut MaintenanceBudget,
) -> Result<u64, String> {
    if entry.fields.len() > 4096 {
        return Err("条目字段过多；未修改任何内容".to_owned());
    }
    let mut hasher = salt.build_hasher();
    for name in STANDARD {
        hash_bytes(
            &mut hasher,
            entry.get(name).unwrap_or("").as_bytes(),
            budget,
        )?;
    }
    let mut custom: Vec<_> = entry
        .fields
        .iter()
        .filter(|(name, _)| !STANDARD.contains(&name.as_str()))
        .collect();
    custom.sort_unstable_by(|a, b| a.0.cmp(b.0));
    hasher.write_usize(custom.len());
    for (name, value) in custom {
        hash_bytes(&mut hasher, name.as_bytes(), budget)?;
        hash_bytes(&mut hasher, value.get().as_bytes(), budget)?;
    }
    let mut binaries: Vec<_> = entry.attachments_named().take(1025).collect();
    if binaries.len() > 1024 {
        return Err("条目附件过多；未修改任何内容".to_owned());
    }
    binaries.sort_unstable_by(|a, b| a.0.cmp(b.0));
    hasher.write_usize(binaries.len());
    for (name, value) in binaries {
        hash_bytes(&mut hasher, name.as_bytes(), budget)?;
        hash_bytes(&mut hasher, value.data.get(), budget)?;
    }
    Ok(hasher.finish())
}

fn same_bytes(a: &[u8], b: &[u8], budget: &mut MaintenanceBudget) -> Result<bool, String> {
    budget.check()?;
    if a.len() != b.len() {
        return Ok(false);
    }
    budget.charge(a.len())?;
    budget.charge(b.len())?;
    for (a, b) in a.chunks(4096).zip(b.chunks(4096)) {
        budget.check()?;
        if a != b {
            return Ok(false);
        }
    }
    Ok(true)
}

fn equal(
    a: &EntryRef<'_>,
    b: &EntryRef<'_>,
    budget: &mut MaintenanceBudget,
) -> Result<bool, String> {
    for name in STANDARD {
        if !same_bytes(
            a.get(name).unwrap_or("").as_bytes(),
            b.get(name).unwrap_or("").as_bytes(),
            budget,
        )? {
            return Ok(false);
        }
    }
    let mut custom_count = 0;
    for (name, value) in &a.fields {
        budget.check()?;
        if STANDARD.contains(&name.as_str()) {
            continue;
        }
        custom_count += 1;
        let Some(other) = b.fields.get(name) else {
            return Ok(false);
        };
        if !same_bytes(value.get().as_bytes(), other.get().as_bytes(), budget)? {
            return Ok(false);
        }
    }
    if custom_count
        != b.fields
            .keys()
            .filter(|name| !STANDARD.contains(&name.as_str()))
            .count()
    {
        return Ok(false);
    }
    if a.attachments_named().count() != b.attachments_named().count() {
        return Ok(false);
    }
    for (name, value) in a.attachments_named() {
        budget.check()?;
        let Some(other) = b.attachment_by_name(name) else {
            return Ok(false);
        };
        if !same_bytes(value.data.get(), other.data.get(), budget)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// KeePass 1.x unknown-time sentinel, including its documented zone-corruption
/// interval, ranks as past. Native absent dates also rank as unknown.
fn modification(time: Option<NaiveDateTime>) -> Option<NaiveDateTime> {
    time.filter(|time| {
        let value = (
            time.year(),
            time.month(),
            time.day(),
            time.hour(),
            time.minute(),
            time.second(),
        );
        !((2999, 12, 27, 23, 59, 59)..=(2999, 12, 29, 23, 59, 59)).contains(&value)
            || (value == (2999, 12, 29, 23, 59, 59) && time.nanosecond() != 0)
            || time.minute() != 59
            || time.second() != 59
    })
}

pub(super) fn duplicate_entries(
    db: &Database,
    budget: &mut MaintenanceBudget,
) -> Result<Vec<EntryId>, String> {
    let root = db.root().id();
    let bin = (db.meta.recyclebin_enabled != Some(false))
        .then_some(db.meta.recyclebin_uuid)
        .flatten();
    if bin == Some(root.uuid()) {
        return Err("回收站不能是根分组；未修改任何内容".to_owned());
    }
    let salt = RandomState::new();
    let mut buckets: HashMap<u64, Vec<(EntryId, bool)>> = HashMap::new();
    let mut removed = Vec::new();
    let mut groups = HashSet::new();
    let mut entries = HashSet::new();
    let mut stack = vec![(root, false)];
    while let Some((id, inherited_bin)) = stack.pop() {
        budget.check()?;
        if !groups.insert(id) {
            return Err("分组结构无效；未修改任何内容".to_owned());
        }
        let group = db.group(id).ok_or("分组结构无效；未修改任何内容")?;
        let recycled = inherited_bin || bin == Some(id.uuid());
        for entry in group.entries() {
            budget.check()?;
            if !entries.insert(entry.id()) {
                return Err("条目结构无效；未修改任何内容".to_owned());
            }
            let key = fingerprint(&entry, &salt, budget)?;
            let candidates = buckets.entry(key).or_default();
            let mut matched = false;
            for survivor in candidates.iter_mut() {
                budget.check()?;
                let previous = db.entry(survivor.0).ok_or("条目结构无效；未修改任何内容")?;
                // A salted fingerprint only narrows candidates; actual borrowed
                // values and binary bytes decide every deletion, including collisions.
                if !equal(&previous, &entry, budget)? {
                    continue;
                }
                let keep_new = if survivor.1 != recycled {
                    !recycled
                } else {
                    modification(entry.times.last_modification)
                        >= modification(previous.times.last_modification)
                };
                if keep_new {
                    removed.push(survivor.0);
                    *survivor = (entry.id(), recycled);
                } else {
                    removed.push(entry.id());
                }
                matched = true;
                break;
            }
            if !matched {
                candidates.push((entry.id(), recycled));
            }
        }
        // Reverse the stack insertion to preserve the official group/entry
        // order. On equal dates the later entry wins, including KDBX reopen.
        let children: Vec<_> = group.groups().map(|group| (group.id(), recycled)).collect();
        stack.extend(children.into_iter().rev());
    }
    if entries.len() != db.num_entries() || groups.len() != db.num_groups() {
        return Err("数据库包含未归属对象；未修改任何内容".to_owned());
    }
    budget.check()?;
    Ok(removed)
}
