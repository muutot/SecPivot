//! Read-only list projections from the already-public snapshot field policy.
//! Passwords, protected custom values and dynamic aliases remain masked.

use super::{
    helpers, linked_fields, VaultSession, FIELD_NOTES, FIELD_PASSWORD, FIELD_TITLE, FIELD_URL,
    FIELD_USERNAME, RESERVED_FIELDS,
};
use keepass::db::{EntryId, GroupId, GroupRef};
use keepass::Database;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EntryListDerefOptions {
    pub enabled: bool,
    pub asynchronous: bool,
    pub and_refs: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EntryListCell {
    pub entry_id: String,
    pub column_id: String,
    pub value: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EntryListValuesResult {
    pub revision: u64,
    pub options: EntryListDerefOptions,
    pub cells: Vec<EntryListCell>,
}

struct Projection<'a> {
    db: &'a Database,
    sources: Vec<EntryId>,
    public: HashMap<EntryId, PublicEntry>,
    stack: Vec<(EntryId, String)>,
    deadline: Instant,
    steps: usize,
    bytes: usize,
    cancelled: &'a dyn Fn() -> bool,
}

#[derive(Clone)]
struct PublicField {
    name: String,
    value: Zeroizing<String>,
    protected: bool,
}

#[derive(Clone)]
struct PublicEntry {
    title: Zeroizing<String>,
    username: Zeroizing<String>,
    url: Zeroizing<String>,
    notes: Zeroizing<String>,
    has_password: bool,
    custom_fields: Vec<PublicField>,
}

impl Projection<'_> {
    fn step(&mut self, bytes: usize) -> Result<(), String> {
        self.steps += 1;
        self.bytes = self.bytes.saturating_add(bytes);
        if (self.cancelled)() {
            return Err("ENTRY_LIST_CANCELLED".into());
        }
        if self.steps > 200_000 || self.bytes > 8 * 1024 * 1024 || Instant::now() >= self.deadline {
            return Err("ENTRY_LIST_LIMIT".into());
        }
        Ok(())
    }

    fn collect(
        &mut self,
        group: GroupRef<'_>,
        bin: Option<GroupId>,
        inherited: bool,
        depth: usize,
    ) -> Result<(), String> {
        self.step(0)?;
        if depth > 64 {
            return Err("ENTRY_LIST_LIMIT".into());
        }
        if Some(group.id()) == bin {
            return Ok(());
        }
        let enabled = helpers::group_searching_enabled(group.enable_searching, inherited);
        if enabled {
            for entry in group.entries() {
                self.step(0)?;
                if self.sources.len() >= 100_000 {
                    return Err("ENTRY_LIST_LIMIT".into());
                }
                self.sources.push(entry.id());
            }
        }
        for child in group.groups() {
            self.collect(child, bin, enabled, depth + 1)?;
        }
        Ok(())
    }

    fn entry(&mut self, id: EntryId) -> Result<PublicEntry, String> {
        self.step(0)?;
        if !self.public.contains_key(&id) {
            if self.public.len() >= 512 {
                return Err("ENTRY_LIST_LIMIT".into());
            }
            let db = self.db;
            let entry = db.entry(id).ok_or("ENTRY_LIST_STALE")?;
            if entry.fields.len() > 4096 {
                return Err("ENTRY_LIST_LIMIT".into());
            }
            // Match build_entry's public-field policy without its attachment,
            // history-size, metadata or Auto-Type work on the list-read path.
            // Protected fields are measured but their values are never copied.
            for (name, value) in &entry.fields {
                self.step(name.len().saturating_add(value.get().len()))?;
                if name.len() > 64 * 1024 || value.get().len() > 64 * 1024 {
                    return Err("ENTRY_LIST_LIMIT".into());
                }
            }
            let links = linked_fields::read(&entry);
            let invalid_links = links.is_err();
            let links = links.ok().flatten();
            let mut custom_fields = Vec::new();
            for (name, value) in &entry.fields {
                if name.is_empty() || RESERVED_FIELDS.contains(&name.as_str()) {
                    continue;
                }
                let protected = value.is_protected()
                    || super::otp_fields::is_otp_secret_field(name)
                    || invalid_links
                    || links
                        .as_ref()
                        .is_some_and(|set| set.links.iter().any(|link| link.name == *name));
                custom_fields.push(PublicField {
                    name: name.clone(),
                    value: Zeroizing::new(if protected {
                        String::new()
                    } else {
                        value.get().clone()
                    }),
                    protected,
                });
            }
            custom_fields.sort_by(|a, b| a.name.cmp(&b.name));
            self.public.insert(
                id,
                PublicEntry {
                    title: Zeroizing::new(entry.get_title().unwrap_or_default().to_owned()),
                    username: Zeroizing::new(
                        entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                    ),
                    url: Zeroizing::new(entry.get(FIELD_URL).unwrap_or_default().to_owned()),
                    notes: Zeroizing::new(entry.get(FIELD_NOTES).unwrap_or_default().to_owned()),
                    has_password: !entry.get(FIELD_PASSWORD).unwrap_or_default().is_empty(),
                    custom_fields,
                },
            );
        }
        Ok(self.public.get(&id).expect("cached public entry").clone())
    }

    fn field(entry: &PublicEntry, name: &str) -> Result<String, String> {
        let value = match name.to_ascii_uppercase().as_str() {
            "TITLE" => &entry.title,
            "USERNAME" => &entry.username,
            "URL" => &entry.url,
            "NOTES" => &entry.notes,
            "PASSWORD" => {
                return Ok(if entry.has_password {
                    "••••••"
                } else {
                    ""
                }
                .to_owned())
            }
            _ => {
                let mut fields = entry
                    .custom_fields
                    .iter()
                    .filter(|field| field.name.eq_ignore_ascii_case(name));
                let Some(field) = fields.next() else {
                    return Ok(String::new());
                };
                if fields.next().is_some() {
                    return Err("ENTRY_LIST_FIELD_AMBIGUOUS".into());
                }
                if field.protected {
                    return Ok("••••••".into());
                }
                &field.value
            }
        };
        Ok(value.as_str().to_owned())
    }

    /// Track the destination field, so aliases and root self-references retain
    /// their literal token without compiling the same field's suffix twice.
    fn compile_field(
        &mut self,
        owner: EntryId,
        name: &str,
        depth: usize,
    ) -> Result<Option<Zeroizing<String>>, String> {
        let key = name.to_ascii_uppercase();
        if self
            .stack
            .iter()
            .any(|(id, field)| *id == owner && field == &key)
        {
            return Ok(None);
        }
        let entry = self.entry(owner)?;
        let value = Zeroizing::new(Self::field(&entry, name)?);
        self.stack.push((owner, key));
        let result = self.compile(owner, &value, depth);
        self.stack.pop();
        result.map(Some)
    }

    fn compile(
        &mut self,
        owner: EntryId,
        text: &str,
        depth: usize,
    ) -> Result<Zeroizing<String>, String> {
        self.step(text.len())?;
        if depth >= 32 || text.len() > 64 * 1024 {
            return Err("ENTRY_LIST_LIMIT".into());
        }
        let mut output = Zeroizing::new(String::new());
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            self.step(0)?;
            output.push_str(&rest[..start]);
            rest = &rest[start..];
            let Some(end) = rest.find('}') else {
                break;
            };
            let token = &rest[1..end];
            if let Some(value) = self.resolve(owner, token, depth)? {
                output.push_str(&value);
            } else {
                output.push_str(&rest[..=end]);
            }
            if output.len() > 64 * 1024 {
                return Err("ENTRY_LIST_LIMIT".into());
            }
            rest = &rest[end + 1..];
        }
        output.push_str(rest);
        if output.len() > 64 * 1024 {
            return Err("ENTRY_LIST_LIMIT".into());
        }
        Ok(output)
    }

    fn resolve(
        &mut self,
        owner: EntryId,
        token: &str,
        depth: usize,
    ) -> Result<Option<Zeroizing<String>>, String> {
        let upper = token.to_ascii_uppercase();
        if matches!(
            upper.as_str(),
            "TITLE" | "USERNAME" | "PASSWORD" | "URL" | "NOTES"
        ) || upper.starts_with("S:")
        {
            let name = if upper.starts_with("S:") {
                &token[2..]
            } else {
                token
            };
            return self.compile_field(owner, name, depth + 1);
        }
        if let Some(part) = upper.strip_prefix("URL:").filter(|part| {
            [
                "RMVSCM", "SCM", "HOST", "PORT", "PATH", "QUERY", "USERINFO", "USERNAME",
                "PASSWORD",
            ]
            .contains(part)
        }) {
            let Some(value) = self.compile_field(owner, FIELD_URL, depth + 1)? else {
                return Ok(None);
            };
            return Ok(Some(super::quick_find::url_special(&value, part)));
        }
        if !upper.starts_with("REF:") {
            return Ok(None);
        }
        let Ok(spec) = crate::platform::autotype::parse_ref(&token[4..]) else {
            return Ok(None);
        };
        // Password-value searches could disclose an oracle from masked list
        // values. Keep these references literal, even when a target is public.
        if spec.search.eq_ignore_ascii_case("P") {
            return Ok(None);
        }
        let needle = spec.text.to_lowercase();
        for index in 0..self.sources.len() {
            self.step(0)?;
            let id = self.sources[index];
            let entry = self.entry(id)?;
            let matched = match spec.search.to_ascii_uppercase().as_str() {
                "T" => entry.title.to_lowercase().contains(&needle),
                "U" => entry.username.to_lowercase().contains(&needle),
                "A" => entry.url.to_lowercase().contains(&needle),
                "N" => entry.notes.to_lowercase().contains(&needle),
                "I" => id
                    .uuid()
                    .simple()
                    .to_string()
                    .contains(&needle.replace('-', "")),
                "O" => entry
                    .custom_fields
                    .iter()
                    .any(|field| !field.protected && field.value.to_lowercase().contains(&needle)),
                _ => return Ok(None),
            };
            if !matched {
                continue;
            }
            let name = match spec.field.to_ascii_uppercase().as_str() {
                "T" => FIELD_TITLE,
                "U" => FIELD_USERNAME,
                "A" => FIELD_URL,
                "N" => FIELD_NOTES,
                "P" => FIELD_PASSWORD,
                "I" => {
                    return Ok(Some(Zeroizing::new(
                        id.uuid().simple().to_string().to_ascii_uppercase(),
                    )))
                }
                _ => spec.field,
            };
            return self.compile_field(id, name, depth + 1);
        }
        Ok(None)
    }
}

fn display_value(value: &str) -> String {
    let mut value = value.replace("\r\n", " ").replace(['\r', '\n'], " ");
    if value.len() > 4096 {
        let mut end = 4093;
        while !value.is_char_boundary(end) {
            end -= 1;
        }
        value.truncate(end);
        value.push('…');
    }
    value
}

impl VaultSession {
    pub(crate) fn entry_list_values(
        &self,
        ids: &[String],
        columns: &[String],
        options: EntryListDerefOptions,
        expected_revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<EntryListValuesResult, String> {
        if !options.enabled {
            return Err("ENTRY_LIST_DISABLED".into());
        }
        if expected_revision != self.revision {
            return Err("ENTRY_LIST_STALE".into());
        }
        if ids.len() > 256
            || columns.len() > 32
            || columns.iter().any(|column| {
                column.len() > 1024
                    || (!matches!(column.as_str(), "title" | "username" | "url" | "notes")
                        && !column.starts_with("custom:"))
            })
        {
            return Err("ENTRY_LIST_INVALID_REQUEST".into());
        }
        let db = self.require_db()?;
        let mut projection = Projection {
            db,
            sources: Vec::new(),
            public: HashMap::new(),
            stack: Vec::new(),
            deadline: Instant::now() + Duration::from_millis(250),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        projection.collect(db.root(), helpers::recycle_bin_id(db), true, 0)?;
        let mut cells = Vec::new();
        let mut result_bytes = 0usize;
        let mut unique = HashSet::new();
        for uuid in ids {
            let id = helpers::parse_entry_id(uuid)?;
            if !unique.insert(id) {
                continue;
            }
            let entry = projection.entry(id)?;
            for column in columns {
                projection.step(0)?;
                let name = match column.as_str() {
                    "title" => FIELD_TITLE,
                    "username" => FIELD_USERNAME,
                    "url" => FIELD_URL,
                    "notes" => FIELD_NOTES,
                    _ => column
                        .strip_prefix("custom:")
                        .ok_or("ENTRY_LIST_INVALID_REQUEST")?,
                };
                let original = Zeroizing::new(Projection::field(&entry, name)?);
                if !original.contains('{') {
                    continue;
                }
                projection.stack.push((id, name.to_ascii_uppercase()));
                let expanded = projection.compile(id, &original, 0);
                projection.stack.pop();
                let expanded = expanded?;
                let text = Zeroizing::new(
                    if options.and_refs && expanded.as_str() != original.as_str() {
                        format!("{} - {}", expanded.as_str(), original.as_str())
                    } else {
                        expanded.to_string()
                    },
                );
                let value = display_value(&text);
                result_bytes = result_bytes.saturating_add(value.len());
                if result_bytes > 1024 * 1024 {
                    return Err("ENTRY_LIST_LIMIT".into());
                }
                cells.push(EntryListCell {
                    entry_id: id.uuid().to_string(),
                    column_id: column.clone(),
                    value,
                });
            }
        }
        projection.step(0)?;
        Ok(EntryListValuesResult {
            revision: self.revision,
            options,
            cells,
        })
    }
}
