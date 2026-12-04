//! Session-local advanced search. Only IDs and the source revision leave Rust.
use super::quick_find::{Budget, Dereferencer, Row};
use super::{
    helpers, VaultSession, FIELD_FAVORITE, FIELD_FAVORITE_TRUE, FIELD_NOTES, FIELD_PASSWORD,
    FIELD_TITLE, FIELD_URL, FIELD_USERNAME, RESERVED_FIELDS,
};
use crate::config::AdvancedSearchQuery;
use keepass::db::{Entry, GroupId, GroupRef};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

const LIMIT: &str = "ADVANCED_SEARCH_LIMIT";
const INVALID: &str = "ADVANCED_SEARCH_INVALID_QUERY";
const MAX_VALUE: usize = 64 * 1024;
const SCOPES: [&str; 12] = [
    "all",
    "title",
    "username",
    "password",
    "url",
    "notes",
    "tags",
    "custom",
    "uuid",
    "groupName",
    "groupPath",
    "fieldNames",
];
const DEFAULT_SCOPES: [&str; 6] = ["title", "username", "url", "notes", "tags", "custom"];

/// Own transient IPC text without changing the persisted named-search type.
pub(crate) struct AdvancedSearchRequest(pub(crate) AdvancedSearchQuery);
impl Drop for AdvancedSearchRequest {
    fn drop(&mut self) {
        self.0.text.zeroize();
        self.0.tags.zeroize();
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeAdvancedSearchResult {
    pub revision: u64,
    pub entry_ids: Vec<String>,
}

fn js_trim(value: &str) -> &str {
    value.trim_matches(|ch: char| (ch.is_whitespace() && ch != '\u{0085}') || ch == '\u{feff}')
}

/// Positive exact-tag conditions; quote grouping never enables negation or escapes.
fn parse_tag_conditions(value: &str) -> Result<Vec<Zeroizing<String>>, String> {
    if value.encode_utf16().count() > 4096 || value.contains('\0') {
        return Err(INVALID.into());
    }
    let mut tags = Vec::new();
    let mut pending = Zeroizing::new(String::new());
    let mut quoted = false;
    let push = |pending: &mut Zeroizing<String>, tags: &mut Vec<Zeroizing<String>>| {
        if !pending.is_empty() {
            if tags.len() >= 128 {
                return Err(LIMIT.to_owned());
            }
            tags.push(std::mem::replace(pending, Zeroizing::new(String::new())));
        }
        Ok(())
    };
    for ch in value.chars() {
        if ch == '"' {
            quoted = !quoted;
        } else if !quoted && matches!(ch, ' ' | '\t' | '\r' | '\n' | ',' | ';' | '，') {
            push(&mut pending, &mut tags)?;
        } else {
            pending.push(ch);
        }
    }
    push(&mut pending, &mut tags)?;
    Ok(tags)
}

fn collect(
    group: GroupRef<'_>,
    inherited: bool,
    parent_path: &str,
    ancestor_tags: &[String],
    depth: usize,
    recycled: bool,
    context: &mut Collection<'_, '_>,
) -> Result<(), String> {
    context.budget.step(group.name.len())?;
    if depth > 64 {
        return Err(LIMIT.into());
    }
    let recycled = recycled || context.bin == Some(group.id());
    let searchable = helpers::group_searching_enabled(group.enable_searching, inherited);
    // Empty names still occupy a path segment, including the root.
    let path = if depth == 0 {
        group.name.clone()
    } else {
        format!("{parent_path}\n{}", group.name)
    };
    context
        .budget
        .step(group.tags.iter().map(String::len).sum())?;
    if ancestor_tags.len().saturating_add(group.tags.len()) > 4096 {
        return Err(LIMIT.into());
    }
    let mut tags = ancestor_tags.to_vec();
    tags.extend(group.tags.iter().cloned());
    let tag_bytes: usize = tags.iter().map(String::len).sum();
    if path.len() > MAX_VALUE || tags.len() > 4096 || tag_bytes > MAX_VALUE {
        return Err(LIMIT.into());
    }
    for entry in group.entries() {
        context
            .budget
            .step(path.len() + group.name.len() + tag_bytes)?;
        if context.rows.len() >= 100_000 {
            return Err(LIMIT.into());
        }
        context.rows.push(Row {
            id: entry.id(),
            searchable,
            path: path.clone(),
            group_name: group.name.clone(),
            tags: tags.clone(),
            recycled,
        });
    }
    for child in group.groups() {
        collect(
            child,
            searchable,
            &path,
            &tags,
            depth + 1,
            recycled,
            context,
        )?;
    }
    Ok(())
}

struct Collection<'cancel, 'state> {
    bin: Option<GroupId>,
    rows: &'state mut Vec<Row>,
    budget: &'state mut Budget<'cancel>,
}

struct Term {
    text: Zeroizing<String>,
    negative: bool,
}
struct Matcher {
    terms: Vec<Term>,
    required_tags: Vec<Zeroizing<String>>,
    pattern: Option<regex::Regex>,
    case_sensitive: bool,
    active: bool,
}

/// Use the exact matching-engine admission without reading a database.
pub(crate) fn validate_native_advanced_search(query: &AdvancedSearchQuery) -> Result<(), String> {
    Matcher::new(query).map(|_| ())
}

impl Matcher {
    fn new(query: &AdvancedSearchQuery) -> Result<Self, String> {
        if query.text.encode_utf16().count() > 4096
            || query.text.contains('\0')
            || query.tags.encode_utf16().count() > 4096
            || query.tags.contains('\0')
            || !SCOPES.contains(&query.field.as_str())
            || query.fields.as_ref().is_some_and(|fields| {
                fields.len() > 11
                    || fields
                        .iter()
                        .any(|scope| scope == "all" || !SCOPES.contains(&scope.as_str()))
            })
        {
            return Err(INVALID.into());
        }
        let required_tags = parse_tag_conditions(&query.tags)?;
        let text = js_trim(&query.text);
        let pattern = if query.regex && !text.is_empty() {
            Some(
                regex::RegexBuilder::new(text)
                    .case_insensitive(!query.case_sensitive)
                    .size_limit(100_000)
                    .build()
                    .map_err(|_| "ADVANCED_SEARCH_REGEX_INVALID".to_owned())?,
            )
        } else {
            None
        };
        let mut terms = Vec::new();
        let mut pending = Zeroizing::new(String::new());
        let mut quoted = false;
        let push = |pending: &mut Zeroizing<String>, terms: &mut Vec<Term>| {
            if pending.is_empty() {
                return;
            }
            let negative = pending.len() > 1 && pending.starts_with('-');
            let value = if negative {
                &pending[1..]
            } else {
                pending.as_str()
            };
            terms.push(Term {
                text: Zeroizing::new(if query.case_sensitive {
                    value.to_owned()
                } else {
                    value.to_lowercase()
                }),
                negative,
            });
            pending.zeroize();
        };
        if !query.regex && query.match_all_terms {
            for ch in query.text.chars() {
                if ch == '"' {
                    quoted = !quoted;
                } else if !quoted && matches!(ch, ' ' | '\t' | '\r' | '\n') {
                    push(&mut pending, &mut terms);
                } else {
                    pending.push(ch);
                }
                if terms.len() > 128 {
                    return Err(LIMIT.into());
                }
            }
            push(&mut pending, &mut terms);
            if terms.len() > 128 {
                return Err(LIMIT.into());
            }
        } else if !query.regex && !text.is_empty() {
            terms.push(Term {
                text: Zeroizing::new(if query.case_sensitive {
                    text.to_owned()
                } else {
                    text.to_lowercase()
                }),
                negative: false,
            });
        }
        let active = pattern.is_some() || !terms.is_empty();
        Ok(Self {
            terms,
            required_tags,
            pattern,
            case_sensitive: query.case_sensitive,
            active,
        })
    }

    fn test(&self, values: &[Zeroizing<String>], budget: &mut Budget<'_>) -> Result<bool, String> {
        if let Some(pattern) = &self.pattern {
            for value in values {
                budget.step(value.len())?;
                if pattern.is_match(value) {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        for term in &self.terms {
            let mut found = false;
            for value in values {
                budget.step(value.len())?;
                let normalized = Zeroizing::new(if self.case_sensitive {
                    value.to_string()
                } else {
                    value.to_lowercase()
                });
                if normalized.contains(term.text.as_str()) {
                    found = true;
                    break;
                }
            }
            if found == term.negative {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn push(
    values: &mut Vec<Zeroizing<String>>,
    entry: &Entry,
    raw: &str,
    deref: bool,
    resolver: &mut Dereferencer<'_, '_, '_>,
) -> Result<(), String> {
    resolver.budget.step(raw.len())?;
    if raw.len() > MAX_VALUE {
        return Err(LIMIT.into());
    }
    values.push(if deref {
        resolver.compile_entry(entry, raw, 0)?
    } else {
        Zeroizing::new(raw.to_owned())
    });
    Ok(())
}

fn append_values(
    entry: &Entry,
    row: &Row,
    scopes: &[&str],
    query: &AdvancedSearchQuery,
    values: &mut Vec<Zeroizing<String>>,
    resolver: &mut Dereferencer<'_, '_, '_>,
    depth: usize,
) -> Result<(), String> {
    resolver.budget.step(0)?;
    if depth > 64 {
        return Err(LIMIT.into());
    }
    for scope in scopes {
        let field = match *scope {
            "title" => Some(FIELD_TITLE),
            "username" => Some(FIELD_USERNAME),
            "password" => Some(FIELD_PASSWORD),
            "url" => Some(FIELD_URL),
            "notes" => Some(FIELD_NOTES),
            _ => None,
        };
        if let Some(field) = field {
            if let Some(raw) = entry.get(field) {
                push(values, entry, raw, query.deref_data, resolver)?;
            }
            continue;
        }
        match *scope {
            "custom" | "fieldNames" => {
                for (name, value) in &entry.fields {
                    resolver.budget.step(name.len())?;
                    let standard = [
                        FIELD_TITLE,
                        FIELD_USERNAME,
                        FIELD_PASSWORD,
                        FIELD_URL,
                        FIELD_NOTES,
                    ]
                    .contains(&name.as_str());
                    if name.is_empty() || (RESERVED_FIELDS.contains(&name.as_str()) && !standard) {
                        continue;
                    }
                    if *scope == "fieldNames" {
                        push(values, entry, name, query.deref_data, resolver)?;
                    } else if !standard {
                        push(values, entry, value.get(), query.deref_data, resolver)?;
                    }
                }
            }
            "tags" => {
                for tag in entry.tags.iter().chain(&row.tags) {
                    resolver.budget.step(tag.len())?;
                    if tag.len() > MAX_VALUE {
                        return Err(LIMIT.into());
                    }
                    let normalized = Zeroizing::new(js_trim(tag).replace([',', ';'], "."));
                    if !normalized.is_empty() {
                        push(values, entry, &normalized, query.deref_data, resolver)?;
                    }
                }
            }
            "uuid" => {
                push(
                    values,
                    entry,
                    &entry.id().uuid().to_string(),
                    query.deref_data,
                    resolver,
                )?;
                push(
                    values,
                    entry,
                    &entry.id().uuid().simple().to_string().to_uppercase(),
                    query.deref_data,
                    resolver,
                )?;
            }
            "groupName" => push(values, entry, &row.group_name, query.deref_data, resolver)?,
            "groupPath" => push(values, entry, &row.path, query.deref_data, resolver)?,
            _ => return Err(INVALID.into()),
        }
    }
    if query.search_in_history {
        if let Some(history) = &entry.history {
            for historical in history.get_entries() {
                append_values(historical, row, scopes, query, values, resolver, depth + 1)?;
            }
        }
    }
    Ok(())
}

impl VaultSession {
    pub(crate) fn advanced_search_origin(
        &self,
        revision: u64,
    ) -> Result<(uuid::Uuid, u64), String> {
        if !self.is_open() || self.revision != revision {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        Ok((self.history_lifetime, self.revision))
    }

    pub(crate) fn native_advanced_search(
        &self,
        query: &AdvancedSearchQuery,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeAdvancedSearchResult, String> {
        if self.revision != revision {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let matcher = Matcher::new(query)?;
        let db = self.require_db()?;
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let mut rows = Vec::new();
        collect(
            db.root(),
            true,
            "",
            &[],
            0,
            false,
            &mut Collection {
                bin: helpers::recycle_bin_id(db),
                rows: &mut rows,
                budget: &mut budget,
            },
        )?;
        let mut resolver = Dereferencer {
            db,
            rows: &rows,
            budget: &mut budget,
            stack: Vec::new(),
            passive_values: None,
        };
        let scopes: Vec<&str> = query
            .fields
            .as_ref()
            .map(|fields| fields.iter().map(String::as_str).collect())
            .unwrap_or_else(|| {
                if query.field == "all" {
                    DEFAULT_SCOPES.to_vec()
                } else {
                    vec![query.field.as_str()]
                }
            });
        let now = chrono::Utc::now().naive_utc();
        let mut entry_ids = Vec::new();
        for row in &rows {
            resolver.budget.step(0)?;
            if !row.searchable && !query.ignore_group_searching {
                continue;
            }
            let Some(entry) = db.entry(row.id) else {
                continue;
            };
            let expired = entry.times.expires == Some(true)
                && entry.times.expiry.is_some_and(|time| time <= now);
            if (query.only_expired && !expired)
                || (query.exclude_expired && expired)
                || (query.only_favorites && entry.get(FIELD_FAVORITE) != Some(FIELD_FAVORITE_TRUE))
                || (query.require_quality_check && !entry.quality_check)
            {
                continue;
            }
            if !matcher.required_tags.is_empty() {
                if entry.tags.len() > 4096 {
                    return Err(LIMIT.into());
                }
                let mut actual = HashSet::new();
                for raw in &entry.tags {
                    resolver.budget.step(raw.len())?;
                    if raw.len() > MAX_VALUE {
                        return Err(LIMIT.into());
                    }
                    actual.insert(raw.as_str());
                }
                let mut all_present = true;
                for tag in &matcher.required_tags {
                    resolver.budget.step(tag.len())?;
                    if !actual.contains(tag.as_str()) {
                        all_present = false;
                        break;
                    }
                }
                if !all_present {
                    continue;
                }
            }
            let matched = if matcher.active {
                let mut values = Vec::new();
                append_values(&entry, row, &scopes, query, &mut values, &mut resolver, 0)?;
                let found = matcher.test(&values, resolver.budget)?;
                if query.exclude {
                    !found
                } else {
                    found
                }
            } else {
                true
            };
            if matched {
                entry_ids.push(row.id.uuid().to_string());
            }
        }
        resolver.budget.step(0)?;
        Ok(NativeAdvancedSearchResult {
            revision: self.revision,
            entry_ids,
        })
    }
}
