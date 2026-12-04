//! Read-only Quick Find: passwords/expanded values never enter its result DTO.
use super::password_find_values::PasswordFindValues;
use super::{
    helpers, VaultSession, FIELD_NOTES, FIELD_PASSWORD, FIELD_URL, FIELD_USERNAME, RESERVED_FIELDS,
};
use keepass::db::{Entry, EntryId, GroupId, GroupRef};
use keepass::Database;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const LIMIT: &str = "QUICK_FIND_LIMIT";
const CANCELLED: &str = "QUICK_FIND_CANCELLED";
const MAX_ENTRIES: usize = 100_000;
const MAX_VALUE: usize = 64 * 1024;

// url::Url owns a serialized buffer that may include credentials. Reclaim that
// buffer into Zeroizing on every return path instead of leaving it to plain Drop.
struct TransientUrl(Option<url::Url>);
impl Drop for TransientUrl {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            let _value = Zeroizing::new(String::from(value));
        }
    }
}

pub(super) fn url_special(value: &str, part: &str) -> Zeroizing<String> {
    if part == "RMVSCM" {
        let tail = value
            .split_once(':')
            .map_or(value, |(_, tail)| tail.strip_prefix("//").unwrap_or(tail));
        return Zeroizing::new(tail.to_owned());
    }
    if part == "SCM" {
        let scheme = value.split_once(':').map_or("", |(scheme, _)| scheme);
        return Zeroizing::new(scheme.to_owned());
    }
    let Ok(parsed) = url::Url::parse(value) else {
        return Zeroizing::new(String::new());
    };
    let parsed = TransientUrl(Some(parsed));
    let Some(uri) = parsed.0.as_ref() else {
        return Zeroizing::new(String::new());
    };
    let mut result = Zeroizing::new(String::new());
    match part {
        "HOST" => result.push_str(uri.host_str().unwrap_or_default()),
        "PORT" => {
            // .NET Uri reports -1 when the scheme has no registered default.
            let port = uri.port_or_known_default().map_or(-1, i32::from);
            result.push_str(&port.to_string());
        }
        "PATH" => result.push_str(uri.path()),
        "QUERY" => {
            if let Some(query) = uri.query().filter(|query| !query.is_empty()) {
                result.push('?');
                result.push_str(query);
            }
        }
        "USERINFO" => {
            result.push_str(uri.username());
            if let Some(password) = uri.password() {
                result.push(':');
                result.push_str(password);
            }
        }
        "USERNAME" => result.push_str(uri.username()),
        "PASSWORD" => result.push_str(uri.password().unwrap_or_default()),
        _ => {}
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QuickFindOptions {
    pub search_in_passwords: bool,
    pub deref_data: bool,
    pub exclude_expired: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QuickFindResult {
    pub revision: u64,
    pub options: QuickFindOptions,
    pub entry_ids: Vec<String>,
}

pub(super) struct Budget<'a> {
    pub(super) deadline: Instant,
    pub(super) steps: usize,
    pub(super) bytes: usize,
    pub(super) cancelled: &'a dyn Fn() -> bool,
}

impl Budget<'_> {
    pub(super) fn step(&mut self, bytes: usize) -> Result<(), String> {
        if (self.cancelled)() {
            return Err(CANCELLED.to_owned());
        }
        self.steps += 1;
        self.bytes = self.bytes.saturating_add(bytes);
        if self.steps > 2_000_000
            || self.bytes > 64 * 1024 * 1024
            || Instant::now() >= self.deadline
        {
            return Err(LIMIT.to_owned());
        }
        Ok(())
    }
}

pub(super) struct Row {
    pub(super) id: EntryId,
    pub(super) searchable: bool,
    pub(super) path: String,
    pub(super) group_name: String,
    pub(super) tags: Vec<String>,
    pub(super) recycled: bool,
}

struct CollectionContext<'cancel, 'state> {
    bin: Option<GroupId>,
    rows: &'state mut Vec<Row>,
    budget: &'state mut Budget<'cancel>,
}

fn collect(
    group: GroupRef<'_>,
    inherited: bool,
    path: &str,
    tags: &[String],
    depth: usize,
    context: &mut CollectionContext<'_, '_>,
) -> Result<(), String> {
    context.budget.step(group.name.len())?;
    if depth > 64 {
        return Err(LIMIT.to_owned());
    }
    if context.bin == Some(group.id()) {
        return Ok(());
    }
    let enabled = helpers::group_searching_enabled(group.enable_searching, inherited);
    let path = if path.is_empty() {
        group.name.clone()
    } else {
        format!("{path}\n{}", group.name)
    };
    let mut inherited_tags = tags.to_vec();
    context
        .budget
        .step(group.tags.iter().map(String::len).sum())?;
    inherited_tags.extend(group.tags.iter().cloned());
    let tag_bytes = inherited_tags.iter().map(String::len).sum::<usize>();
    if path.len() > MAX_VALUE || tag_bytes > MAX_VALUE || inherited_tags.len() > 4096 {
        return Err(LIMIT.to_owned());
    }
    for entry in group.entries() {
        context.budget.step(0)?;
        if context.rows.len() >= MAX_ENTRIES {
            return Err(LIMIT.to_owned());
        }
        context.budget.step(
            path.len()
                + group.name.len()
                + tag_bytes
                + entry.tags.iter().map(String::len).sum::<usize>(),
        )?;
        let mut tags = inherited_tags.clone();
        tags.extend(entry.tags.iter().cloned());
        if tags.len() > 4096 || tags.iter().map(String::len).sum::<usize>() > MAX_VALUE {
            return Err(LIMIT.to_owned());
        }
        context.rows.push(Row {
            id: entry.id(),
            searchable: enabled,
            path: path.clone(),
            group_name: group.name.clone(),
            tags,
            recycled: false,
        });
    }
    for child in group.groups() {
        collect(child, enabled, &path, &inherited_tags, depth + 1, context)?;
    }
    Ok(())
}

struct Term {
    text: Zeroizing<String>,
    negative: bool,
}
enum Query {
    Terms(Vec<Term>),
    Regex(regex::Regex),
}

fn push_source(
    fields: &mut Vec<Zeroizing<String>>,
    value: &str,
    budget: &mut Budget<'_>,
) -> Result<(), String> {
    budget.step(value.len())?;
    if value.len() > MAX_VALUE {
        return Err(LIMIT.to_owned());
    }
    fields.push(Zeroizing::new(value.to_owned()));
    Ok(())
}

impl Query {
    fn new(value: &str, recognize_regex: bool) -> Result<Self, String> {
        if value.len() > 4096 || value.contains('\0') {
            return Err(LIMIT.to_owned());
        }
        if recognize_regex && value.len() > 4 && value.starts_with("//") && value.ends_with("//") {
            let pattern = &value[2..value.len() - 2];
            return regex::RegexBuilder::new(pattern)
                .case_insensitive(true)
                .size_limit(100_000)
                .build()
                .map(Self::Regex)
                .map_err(|_| "QUICK_FIND_REGEX_INVALID".to_owned());
        }
        let mut terms = Vec::new();
        let mut text = Zeroizing::new(String::new());
        let mut quoted = false;
        let push = |text: &mut Zeroizing<String>, terms: &mut Vec<Term>| {
            if text.is_empty() {
                return;
            }
            let negative = text.len() > 1 && text.starts_with('-');
            let term = Zeroizing::new(if negative {
                text[1..].to_lowercase()
            } else {
                text.to_lowercase()
            });
            terms.push(Term {
                text: term,
                negative,
            });
            text.clear();
        };
        for ch in value.chars() {
            if ch == '"' {
                quoted = !quoted;
            } else if matches!(ch, ' ' | '\t' | '\r' | '\n') && !quoted {
                push(&mut text, &mut terms);
            } else {
                text.push(ch);
            }
        }
        push(&mut text, &mut terms);
        if terms.len() > 128 {
            return Err(LIMIT.to_owned());
        }
        Ok(Self::Terms(terms))
    }

    fn test(&self, fields: &[Zeroizing<String>], budget: &mut Budget<'_>) -> Result<bool, String> {
        match self {
            Self::Regex(pattern) => {
                for value in fields {
                    budget.step(value.len())?;
                    if pattern.is_match(value) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Self::Terms(terms) => {
                for term in terms {
                    let mut matched = false;
                    for field in fields {
                        budget.step(field.len())?;
                        let lower = Zeroizing::new(field.to_lowercase());
                        if lower.contains(term.text.as_str()) {
                            matched = true;
                            break;
                        }
                    }
                    if matched == term.negative {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
        }
    }
}

pub(super) struct Dereferencer<'db, 'state, 'cancel> {
    pub(super) db: &'db Database,
    pub(super) rows: &'db [Row],
    pub(super) budget: &'state mut Budget<'cancel>,
    pub(super) stack: Vec<(EntryId, Zeroizing<String>)>,
    // Official Deref callers keep this absent; password reports opt into metadata.
    pub(super) passive_values: Option<PasswordFindValues<'db>>,
}

impl Dereferencer<'_, '_, '_> {
    fn compile(
        &mut self,
        owner: EntryId,
        text: &str,
        depth: usize,
    ) -> Result<Zeroizing<String>, String> {
        let Some(entry) = self.db.entry(owner) else {
            return Ok(Zeroizing::new(text.to_owned()));
        };
        self.compile_entry(&entry, text, depth)
    }

    // Historical self placeholders use the historical body; REF targets always
    // resolve from the live database. Never install a global historical override.
    pub(super) fn compile_entry(
        &mut self,
        entry: &Entry,
        text: &str,
        depth: usize,
    ) -> Result<Zeroizing<String>, String> {
        let owner = entry.id();
        self.budget.step(text.len())?;
        if depth >= 32 || text.len() > MAX_VALUE {
            return Err(LIMIT.to_owned());
        }
        let uncommented = if self.passive_values.is_some() {
            Some(super::password_find_values::remove_comments(
                text,
                self.budget,
            )?)
        } else {
            None
        };
        let text = uncommented.as_deref().map_or(text, |value| value.as_str());
        let mut out = Zeroizing::new(String::new());
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            if out.len().saturating_add(start) > MAX_VALUE {
                return Err(LIMIT.to_owned());
            }
            out.push_str(&rest[..start]);
            rest = &rest[start..];
            if self.passive_values.is_some() {
                if let Some(conversion) =
                    super::password_find_values::conversion(rest, self.budget)?
                {
                    let value = if conversion.replacement {
                        self.compile_replacement(entry, &conversion.parameters, depth)?
                    } else {
                        self.compile_conversion(entry, &conversion.parameters, depth)?
                    };
                    if out.len().saturating_add(value.len()) > MAX_VALUE {
                        return Err(LIMIT.to_owned());
                    }
                    out.push_str(&value);
                    rest = &rest[conversion.end..];
                    continue;
                }
            }
            let Some(end) = rest.find('}') else {
                break;
            };
            let literal = &rest[..=end];
            let token = &rest[1..end];
            if !self
                .stack
                .iter()
                .any(|(id, key)| *id == owner && key.eq_ignore_ascii_case(token))
            {
                self.stack.push((owner, Zeroizing::new(token.to_owned())));
                let resolved = self.resolve(entry, token, depth)?;
                self.stack.pop();
                if let Some(value) = resolved {
                    out.push_str(&value);
                } else {
                    out.push_str(literal);
                }
            } else {
                out.push_str(literal);
            }
            if out.len() > MAX_VALUE {
                return Err(LIMIT.to_owned());
            }
            rest = &rest[end + 1..];
        }
        out.push_str(rest);
        if out.len() > MAX_VALUE {
            return Err(LIMIT.to_owned());
        }
        if self.passive_values.is_some() {
            return self.compile_environment(entry, &out, depth);
        }
        Ok(out)
    }

    fn compile_conversion(
        &mut self,
        entry: &Entry,
        parameters: &[&str],
        depth: usize,
    ) -> Result<Zeroizing<String>, String> {
        if parameters.len() < 2 {
            for parameter in parameters {
                let _value = self.compile_entry(entry, parameter, depth + 1)?;
            }
            return Ok(Zeroizing::new(String::new()));
        }
        // Compile all supplied parameters, including ignored extras, in the
        // same current-entry context. No active Auto-Type parser is invoked.
        let input = self.compile_entry(entry, parameters[0], depth + 1)?;
        let mode = self.compile_entry(entry, parameters[1], depth + 1)?;
        for parameter in &parameters[2..] {
            let _value = self.compile_entry(entry, parameter, depth + 1)?;
        }
        let mode = Zeroizing::new(mode.to_ascii_lowercase());
        if !matches!(
            mode.as_str(),
            "u" | "upper"
                | "l"
                | "lower"
                | "base64"
                | "base64-dec"
                | "hex"
                | "hex-dec"
                | "uri"
                | "uri-dec"
        ) {
            // Official nonactive conversion treats raw/unknown modes as text.
            // Auto-Type retains its stricter execution-oriented whitelist.
            return Ok(input);
        }
        let value = crate::platform::autotype::values::convert_text(&input, &mode)
            .map_err(|_| "QUICK_FIND_UNAVAILABLE")?;
        let value = Zeroizing::new(value);
        self.budget.step(value.len())?;
        if value.len() > MAX_VALUE {
            return Err(LIMIT.to_owned());
        }
        Ok(value)
    }

    fn compile_replacement(
        &mut self,
        entry: &Entry,
        parameters: &[&str],
        depth: usize,
    ) -> Result<Zeroizing<String>, String> {
        if parameters.len() < 2 {
            for parameter in parameters {
                let _value = self.compile_entry(entry, parameter, depth + 1)?;
            }
            return Ok(Zeroizing::new(String::new()));
        }
        let input = self.compile_entry(entry, parameters[0], depth + 1)?;
        let pattern = self.compile_entry(entry, parameters[1], depth + 1)?;
        let replacement = if let Some(parameter) = parameters.get(2) {
            self.compile_entry(entry, parameter, depth + 1)?
        } else {
            Zeroizing::new(String::new())
        };
        for parameter in parameters.iter().skip(3) {
            let _value = self.compile_entry(entry, parameter, depth + 1)?;
        }
        let values = self
            .passive_values
            .as_mut()
            .ok_or("QUICK_FIND_UNAVAILABLE")?;
        let budget = &mut self.budget;
        let result = crate::platform::autotype::values::replace_text(
            &input,
            &pattern,
            &replacement,
            &mut values.replacements,
            &mut || {
                budget
                    .step(0)
                    .map_err(crate::platform::autotype::AutotypeError::Policy)
            },
        );
        let value = match result {
            Ok(value) => Zeroizing::new(value),
            Err(crate::platform::autotype::AutotypeError::Policy(code))
                if code == LIMIT || code == CANCELLED =>
            {
                return Err(code);
            }
            Err(_) => return Err("QUICK_FIND_UNAVAILABLE".into()),
        };
        self.budget.step(value.len())?;
        if value.len() > MAX_VALUE {
            return Err(LIMIT.to_owned());
        }
        Ok(value)
    }

    fn compile_environment(
        &mut self,
        entry: &Entry,
        text: &str,
        depth: usize,
    ) -> Result<Zeroizing<String>, String> {
        let mut out = Zeroizing::new(String::new());
        let mut rest = text;
        while let Some(start) = rest.find('%') {
            self.budget.step(0)?;
            if out.len().saturating_add(start) > MAX_VALUE {
                return Err(LIMIT.to_owned());
            }
            out.push_str(&rest[..start]);
            rest = &rest[start..];
            let Some(end) = rest[1..].find('%').map(|index| index + 1) else {
                break;
            };
            let literal = &rest[..=end];
            // Delimiters distinguish environment recursion from brace tokens.
            if self.stack.iter().any(|(id, key)| {
                *id == entry.id() && super::password_find_values::same_environment_key(key, literal)
            }) {
                if out.len().saturating_add(literal.len()) > MAX_VALUE {
                    return Err(LIMIT.to_owned());
                }
                out.push_str(literal);
                rest = &rest[end + 1..];
                continue;
            }
            let value = self
                .passive_values
                .as_mut()
                .ok_or("QUICK_FIND_UNAVAILABLE")?
                .environment(&rest[1..end], self.budget)?;
            if let Some(value) = value {
                self.stack
                    .push((entry.id(), Zeroizing::new(literal.to_owned())));
                let resolved = self.compile_entry(entry, &value, depth + 1);
                self.stack.pop();
                let resolved = resolved?;
                if out.len().saturating_add(resolved.len()) > MAX_VALUE {
                    return Err(LIMIT.to_owned());
                }
                out.push_str(&resolved);
                rest = &rest[end + 1..];
            } else {
                // Advance one delimiter on a miss so %unknown%KNOWN% can still
                // replace its overlapping %KNOWN% pair.
                if out.len() >= MAX_VALUE {
                    return Err(LIMIT.to_owned());
                }
                out.push('%');
                rest = &rest[1..];
            }
        }
        if out.len().saturating_add(rest.len()) > MAX_VALUE {
            return Err(LIMIT.to_owned());
        }
        out.push_str(rest);
        Ok(out)
    }

    fn resolve(
        &mut self,
        entry: &Entry,
        token: &str,
        depth: usize,
    ) -> Result<Option<Zeroizing<String>>, String> {
        let upper = Zeroizing::new(token.to_ascii_uppercase());
        let field = match upper.as_str() {
            "TITLE" => Some("Title"),
            "USERNAME" => Some(FIELD_USERNAME),
            "PASSWORD" => Some(FIELD_PASSWORD),
            "URL" => Some(FIELD_URL),
            "NOTES" => Some(FIELD_NOTES),
            _ => None,
        };
        if let Some(field) = field {
            return self
                .compile_entry(entry, entry.get(field).unwrap_or_default(), depth + 1)
                .map(Some);
        }
        if upper.starts_with("S:") {
            let name = &token[2..];
            if RESERVED_FIELDS
                .iter()
                .any(|field| field.eq_ignore_ascii_case(name))
            {
                return Ok(None);
            }
            if let Some((_, value)) = entry
                .fields
                .iter()
                .find(|(field, _)| field.eq_ignore_ascii_case(name))
            {
                return self.compile_entry(entry, value.get(), depth + 1).map(Some);
            }
            return Ok(Some(Zeroizing::new(String::new())));
        }
        if let Some(part) = upper.strip_prefix("URL:").filter(|part| {
            [
                "RMVSCM", "SCM", "HOST", "PORT", "PATH", "QUERY", "USERINFO", "USERNAME",
                "PASSWORD",
            ]
            .contains(part)
        }) {
            let value =
                self.compile_entry(entry, entry.get(FIELD_URL).unwrap_or_default(), depth + 1)?;
            return Ok(Some(url_special(&value, part)));
        }
        let passive = if let Some(values) = self.passive_values.as_mut() {
            values.resolve(self.db, entry, &upper, self.budget)?
        } else {
            None
        };
        if let Some(value) = passive {
            // Group name/notes/path values use the current entry context, with
            // the existing shared recursion stack/budget and zeroizing output.
            return self.compile_entry(entry, &value, depth + 1).map(Some);
        }
        if !upper.starts_with("REF:") {
            return Ok(None);
        }
        let Some((field, rest)) = token[4..].split_once('@') else {
            return Ok(None);
        };
        let Some((search, needle)) = rest.split_once(':') else {
            return Ok(None);
        };
        if field.is_empty() || search.len() != 1 || needle.is_empty() {
            return Ok(None);
        }
        let target_field = match field.to_ascii_uppercase().as_str() {
            "T" => "Title",
            "U" => FIELD_USERNAME,
            "P" => FIELD_PASSWORD,
            "A" => FIELD_URL,
            "N" => FIELD_NOTES,
            "I" => "",
            _ => field,
        };
        let reference_query = Query::new(needle, false)?;
        for row in self.rows {
            self.budget.step(0)?;
            if row.recycled {
                continue;
            }
            let Some(target) = self.db.entry(row.id) else {
                continue;
            };
            let mut sources = Vec::new();
            match search.to_ascii_uppercase().as_str() {
                "T" => push_source(
                    &mut sources,
                    target.get_title().unwrap_or_default(),
                    self.budget,
                )?,
                "U" => push_source(
                    &mut sources,
                    target.get(FIELD_USERNAME).unwrap_or_default(),
                    self.budget,
                )?,
                "P" => push_source(
                    &mut sources,
                    target.get(FIELD_PASSWORD).unwrap_or_default(),
                    self.budget,
                )?,
                "A" => push_source(
                    &mut sources,
                    target.get(FIELD_URL).unwrap_or_default(),
                    self.budget,
                )?,
                "N" => push_source(
                    &mut sources,
                    target.get(FIELD_NOTES).unwrap_or_default(),
                    self.budget,
                )?,
                "I" => sources.push(Zeroizing::new(row.id.uuid().simple().to_string())),
                "O" => {
                    for (name, value) in &target.fields {
                        if !RESERVED_FIELDS.contains(&name.as_str()) {
                            push_source(&mut sources, value.get(), self.budget)?;
                        }
                    }
                }
                _ => return Ok(None),
            }
            if !reference_query.test(&sources, self.budget)? {
                continue;
            }
            if field.eq_ignore_ascii_case("I") {
                return Ok(Some(Zeroizing::new(row.id.uuid().simple().to_string())));
            }
            if RESERVED_FIELDS
                .iter()
                .any(|field| field.eq_ignore_ascii_case(target_field))
                && ![
                    "Title",
                    FIELD_USERNAME,
                    FIELD_PASSWORD,
                    FIELD_URL,
                    FIELD_NOTES,
                ]
                .iter()
                .any(|field| field.eq_ignore_ascii_case(target_field))
            {
                return Ok(None);
            }
            let value = target
                .fields
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(target_field))
                .map(|(_, value)| value.get().as_str())
                .unwrap_or_default();
            return self.compile(row.id, value, depth + 1).map(Some);
        }
        Ok(None)
    }
}

impl VaultSession {
    pub(crate) fn quick_find(
        &self,
        text: &str,
        options: QuickFindOptions,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<QuickFindResult, String> {
        if self.revision != revision {
            return Err("QUICK_FIND_STALE".to_owned());
        }
        let db = self.require_db()?;
        let query = Query::new(text, true)?;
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
            &mut CollectionContext {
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
        let now = chrono::Utc::now().naive_utc();
        let mut entry_ids = Vec::new();
        for row in &rows {
            resolver.budget.step(0)?;
            if !row.searchable {
                continue;
            }
            let Some(entry) = db.entry(row.id) else {
                continue;
            };
            if options.exclude_expired
                && entry.times.expires == Some(true)
                && entry.times.expiry.is_some_and(|expiry| expiry <= now)
            {
                continue;
            }
            let mut fields = Vec::new();
            for (name, value) in &entry.fields {
                if name == FIELD_PASSWORD && !options.search_in_passwords {
                    continue;
                }
                if RESERVED_FIELDS.contains(&name.as_str())
                    && ![
                        "Title",
                        FIELD_USERNAME,
                        FIELD_PASSWORD,
                        FIELD_URL,
                        FIELD_NOTES,
                    ]
                    .contains(&name.as_str())
                {
                    continue;
                }
                if value.get().len() > MAX_VALUE {
                    return Err(LIMIT.to_owned());
                }
                resolver.budget.step(value.get().len())?;
                fields.push(if options.deref_data {
                    resolver.compile(row.id, value.get(), 0)?
                } else {
                    Zeroizing::new(value.get().to_owned())
                });
            }
            for value in row
                .tags
                .iter()
                .map(String::as_str)
                .chain([row.path.as_str(), row.group_name.as_str()])
            {
                resolver.budget.step(value.len())?;
                fields.push(if options.deref_data {
                    resolver.compile(row.id, value, 0)?
                } else {
                    Zeroizing::new(value.to_owned())
                });
            }
            fields.push(Zeroizing::new(row.id.uuid().simple().to_string()));
            if query.test(&fields, resolver.budget)? {
                entry_ids.push(row.id.uuid().to_string());
            }
        }
        resolver.budget.step(0)?;
        Ok(QuickFindResult {
            revision: self.revision,
            options,
            entry_ids,
        })
    }
}
