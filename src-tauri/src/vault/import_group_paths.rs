//! Import-only exact paths; groups and entries share one candidate publication.
use super::{ImportEntryInput, VaultSession, VaultState};
use keepass::db::{Database, GroupId};
use std::collections::HashMap;
use uuid::Uuid;
use zeroize::Zeroize;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupPathImportInput {
    pub group_parts: Vec<String>,
    pub entry: ImportEntryInput,
}

impl Drop for GroupPathImportInput {
    fn drop(&mut self) {
        self.group_parts.zeroize();
        let input = &mut self.entry.input;
        input.password.zeroize();
        input.username.zeroize();
        input.title.zeroize();
        input.url.zeroize();
        input.notes.zeroize();
        input.totp.zeroize();
        for field in &mut input.custom_fields {
            field.name.zeroize();
            field.value.zeroize();
        }
        for attachment in &mut input.attachments {
            attachment.data.zeroize();
        }
    }
}

pub(crate) fn validate_group_import_inputs(inputs: &[GroupPathImportInput]) -> Result<(), String> {
    let paths: Vec<&[String]> = inputs
        .iter()
        .map(|row| row.group_parts.as_slice())
        .collect();
    validate_group_paths(&paths)?;
    let mut bytes = 0usize;
    let mut fields = 0usize;
    for row in inputs {
        let input = &row.entry.input;
        if input.custom_fields.len() > 4096 || input.attachments.len() > 4096 {
            return Err("导入字段数量超限；未导入任何内容".into());
        }
        fields += input.custom_fields.len() + input.attachments.len();
        let values = [
            &input.group_uuid,
            &input.title,
            &input.username,
            &input.password,
            &input.url,
            &input.notes,
        ];
        let optional = [
            input.totp.as_deref(),
            input.expires.as_deref(),
            input.custom_icon.as_deref(),
            input.color.as_deref(),
            input.tags.as_deref(),
        ];
        for value in values
            .into_iter()
            .map(String::as_str)
            .chain(optional.into_iter().flatten())
            .chain(
                input
                    .custom_fields
                    .iter()
                    .flat_map(|field| [field.name.as_str(), field.value.as_str()]),
            )
            .chain(input.attachments.iter().flat_map(|attachment| {
                [Some(attachment.name.as_str()), attachment.data.as_deref()]
                    .into_iter()
                    .flatten()
            }))
        {
            if value.len() > 8 * 1024 * 1024 {
                return Err("导入字段内容超限；未导入任何内容".into());
            }
            bytes += value.len();
            if bytes > 64 * 1024 * 1024 {
                return Err("导入内容总量超限；未导入任何内容".into());
            }
        }
        if fields > 65_536 {
            return Err("导入字段总量超限；未导入任何内容".into());
        }
    }
    Ok(())
}

pub(crate) fn validate_group_paths(paths: &[&[String]]) -> Result<(), String> {
    let mut segments = 0usize;
    let mut bytes = 0usize;
    if paths.len() > 8192 {
        return Err("导入条目数量超限；未导入任何内容".into());
    }
    for parts in paths {
        if parts.len() > 64 {
            return Err("导入分组层级超限；未导入任何内容".into());
        }
        segments += parts.len();
        for name in *parts {
            if name.len() > 4096 || name.chars().any(|c| c.is_control()) {
                return Err("导入分组名称无效；未导入任何内容".into());
            }
            bytes += name.len();
        }
        if segments > 65_536 || bytes > 8 * 1024 * 1024 {
            return Err("导入分组处理量超限；未导入任何内容".into());
        }
    }
    Ok(())
}

pub(super) fn resolve_group_paths(
    candidate: &mut Database,
    bases: &[GroupId],
    paths: &[&[String]],
) -> Result<Vec<GroupId>, String> {
    validate_group_paths(paths)?;
    if bases.len() != paths.len() || candidate.num_groups() > 100_000 {
        return Err("导入分组请求无效；未导入任何内容".into());
    }
    let mut children: HashMap<GroupId, HashMap<String, GroupId>> = HashMap::new();
    let mut targets = Vec::with_capacity(paths.len());
    let mut work = 0usize;
    for (base, parts) in bases.iter().zip(paths) {
        let mut parent = *base;
        // KeePass's FindCreateSubTree omits only empty strings. Names remain
        // exact, including padded/whitespace-only names and literal slashes.
        for name in parts.iter().filter(|name| !name.is_empty()) {
            if let std::collections::hash_map::Entry::Vacant(slot) = children.entry(parent) {
                let group = candidate.group(parent).ok_or("导入目标分组不存在")?;
                let mut index = HashMap::new();
                for child in group.groups() {
                    work += 1;
                    if work > 200_000 {
                        return Err("导入分组处理量超限；未导入任何内容".into());
                    }
                    // The first exact child wins when the database contains
                    // duplicate names, matching the official tree lookup.
                    index.entry(child.name.clone()).or_insert(child.id());
                }
                slot.insert(index);
            }
            let index = children.get_mut(&parent).ok_or("导入分组索引无效")?;
            parent = match index.get(name) {
                Some(id) => *id,
                None => {
                    if candidate.num_groups() >= 100_000 {
                        return Err("数据库分组数量超限；未导入任何内容".into());
                    }
                    let mut group = candidate.group_mut(parent).ok_or("导入目标分组不存在")?;
                    let mut child = group.add_group();
                    child.name = name.clone();
                    let id = child.id();
                    index.insert(name.clone(), id);
                    id
                }
            };
        }
        targets.push(parent);
    }
    Ok(targets)
}

impl VaultSession {
    pub(crate) fn import_entries_with_group_paths(
        &mut self,
        inputs: &[GroupPathImportInput],
        revision: u64,
        token: Uuid,
    ) -> Result<VaultState, String> {
        self.check_entry_quick_edit_origin(revision, token)?;
        validate_group_import_inputs(inputs)?;
        let paths: Vec<&[String]> = inputs
            .iter()
            .map(|row| row.group_parts.as_slice())
            .collect();
        let entries: Vec<_> = inputs
            .iter()
            .map(|row| {
                (
                    &row.entry.input,
                    row.entry.quality_check,
                    row.entry.favorite,
                )
            })
            .collect();
        self.add_entries_with_metadata_and_paths(&entries, Some(&paths))
    }
}

#[cfg(test)]
#[path = "import_group_paths_tests.rs"]
mod tests;
