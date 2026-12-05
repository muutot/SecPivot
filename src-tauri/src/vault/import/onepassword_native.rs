//! Native 1PIF plans reuse the complete row parser and atomic entry publication.
use super::{parse_1pif, ImportRow};
use crate::vault::{CustomField, EntryInput, ImportEntryInput, VaultSession, VaultState};
use serde::Serialize;
use uuid::Uuid;
use zeroize::Zeroize;

const MAX_BYTES: usize = 8 * 1024 * 1024;
const LIMIT: &str = "1PIF 超过导入资源上限；未导入任何内容";

#[derive(Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnePifCounts {
    pub items: usize,
}

/// Deliberately no Debug/Serialize: all source values stay in native memory.
pub struct OnePifImport {
    inputs: Vec<ImportEntryInput>,
    counts: OnePifCounts,
}

impl OnePifImport {
    pub fn counts(&self) -> OnePifCounts {
        self.counts
    }
}

impl Drop for OnePifImport {
    fn drop(&mut self) {
        for row in &mut self.inputs {
            let input = &mut row.input;
            input.group_uuid.zeroize();
            input.title.zeroize();
            input.username.zeroize();
            input.password.zeroize();
            input.url.zeroize();
            input.notes.zeroize();
            input.totp.zeroize();
            for field in &mut input.custom_fields {
                field.name.zeroize();
                field.value.zeroize();
            }
        }
    }
}

// Conservative structural limits precede owned JSON allocation. The existing
// parser remains the validator and refuses repeated keys and partial results.
fn preflight(text: &str) -> Result<(), String> {
    if text.len() > MAX_BYTES {
        return Err(LIMIT.into());
    }
    let (mut records, mut tokens) = (0usize, 0usize);
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line
            .strip_prefix("***")
            .and_then(|s| s.strip_suffix("***"))
            .is_some_and(|id| Uuid::parse_str(id).is_ok())
        {
            continue;
        }
        records += 1;
        if records > 8192 {
            return Err(LIMIT.into());
        }
        let (mut quoted, mut escaped, mut depth) = (false, false, 0usize);
        for byte in line.bytes() {
            if quoted {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    quoted = false;
                }
                continue;
            }
            match byte {
                b'"' => quoted = true,
                b'{' | b'[' => {
                    depth += 1;
                    tokens += 1;
                    if depth >= 64 {
                        return Err(LIMIT.into());
                    }
                }
                b'}' | b']' => depth = depth.saturating_sub(1),
                b',' | b':' => tokens += 1,
                _ => {}
            }
            if tokens > 262_144 {
                return Err(LIMIT.into());
            }
        }
    }
    Ok(())
}

fn validate_rows(rows: &[ImportRow]) -> Result<(), String> {
    let (mut fields, mut bytes) = (0usize, 0usize);
    for row in rows {
        if !row.group.is_empty() || row.custom_fields.len() > 4096 {
            return Err(LIMIT.into());
        }
        fields = fields
            .checked_add(row.custom_fields.len())
            .filter(|n| *n <= 65_536)
            .ok_or(LIMIT)?;
        for value in [
            row.title.as_str(),
            row.username.as_str(),
            row.password.as_str(),
            row.url.as_str(),
            row.notes.as_str(),
            row.totp.as_deref().unwrap_or(""),
        ]
        .into_iter()
        .chain(
            row.custom_fields
                .iter()
                .flat_map(|field| [field.name.as_str(), field.value.as_str()]),
        ) {
            bytes = bytes
                .checked_add(value.len())
                .filter(|n| *n <= 64 * 1024 * 1024)
                .ok_or(LIMIT)?;
        }
    }
    Ok(())
}

pub fn prepare_1pif_import(bytes: &[u8]) -> Result<OnePifImport, String> {
    if bytes.len() > MAX_BYTES {
        return Err(LIMIT.into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "1PIF 文件不是有效 UTF-8；未导入任何内容")?;
    preflight(text)?;
    let rows = parse_1pif(text)?;
    validate_rows(&rows)?;
    let counts = OnePifCounts { items: rows.len() };
    let inputs = rows
        .into_iter()
        .map(|mut row| {
            let custom_fields = std::mem::take(&mut row.custom_fields)
                .into_iter()
                .map(|mut field| CustomField {
                    name: std::mem::take(&mut field.name),
                    value: std::mem::take(&mut field.value),
                    protected: field.protected,
                })
                .collect();
            ImportEntryInput {
                input: EntryInput {
                    group_uuid: String::new(),
                    title: std::mem::take(&mut row.title),
                    username: std::mem::take(&mut row.username),
                    password: std::mem::take(&mut row.password),
                    url: std::mem::take(&mut row.url),
                    notes: std::mem::take(&mut row.notes),
                    totp: row.totp.take().filter(|value| !value.is_empty()),
                    expires: None,
                    icon: None,
                    custom_icon: None,
                    custom_icon_fallback: None,
                    color: None,
                    tags: None,
                    custom_fields,
                    attachments: Vec::new(),
                },
                quality_check: row.quality_check,
                favorite: row.favorite,
            }
        })
        .collect();
    Ok(OnePifImport { inputs, counts })
}

impl VaultSession {
    pub(crate) fn import_1pif_for_lifetime(
        &mut self,
        mut plan: OnePifImport,
        target: &str,
        lifetime: Uuid,
    ) -> Result<VaultState, String> {
        if self.native_import_lifetime(target)? != lifetime {
            return Err("数据库会话已更换；未导入任何内容".into());
        }
        for row in &mut plan.inputs {
            row.input.group_uuid = target.to_owned();
        }
        // Existing entry candidate publication owns rollback, fresh IDs and
        // destination metadata. No group creation or automatic save is added.
        self.import_entries(&plan.inputs)
    }
}

#[cfg(test)]
#[path = "onepassword_native_tests.rs"]
mod tests;
