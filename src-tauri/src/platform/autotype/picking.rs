//! Native character-selection plans. Source values never become executable syntax.

use super::{AutotypeContext, AutotypeError, AutotypeToken, SpecialKey};
use base64::Engine;
use std::collections::HashMap;
use zeroize::{Zeroize, Zeroizing};

#[cfg(desktop)]
pub(crate) mod prompt;

pub(crate) const PREFIX: &str = "SECPIVOT-PICK:";
pub(crate) const MAX_CHARACTERS: usize = 4096;
const MAX_OUTPUT: usize = 256 * 1024;

fn invalid() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_CHARACTER_SELECTION_INVALID".into())
}
fn limit() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_CHARACTER_SELECTION_LIMIT".into())
}

pub(crate) struct PickRequest {
    pub(crate) field: String,
    key: String,
    count: usize,
    hidden: Option<bool>,
    down: bool,
    offset: i32,
    layout: String,
}

/// Parse official PICKCHARS and its legacy password-only spelling. Options
/// use exactly one '=', trimmed case-insensitive keys and last-write wins.
pub(crate) fn request(name: &str) -> Result<Option<PickRequest>, AutotypeError> {
    let upper = Zeroizing::new(name.to_ascii_uppercase());
    let legacy = upper.as_str() == "PICKPASSWORDCHARS" || upper.starts_with("PICKPASSWORDCHARS:");
    if !legacy && upper.as_str() != "PICKCHARS" && !upper.starts_with("PICKCHARS:") {
        return Ok(None);
    }
    let mut result = PickRequest {
        field: "PASSWORD".into(),
        key: format!("placeholder:{}", name.to_ascii_lowercase()),
        count: 0,
        hidden: None,
        down: false,
        offset: 0,
        layout: String::new(),
    };
    if legacy {
        result.count = name
            .split(':')
            .nth(1)
            .unwrap_or_default()
            .parse::<u32>()
            .unwrap_or(0) as usize;
    } else if let Some((_, parameters)) = name.split_once(':') {
        let mut parts = parameters.split(':');
        let field = parts.next().unwrap_or_default().trim();
        if !field.is_empty() {
            result.field = match field.to_ascii_uppercase().as_str() {
                "PASSWORD" | "USERNAME" | "TITLE" | "URL" | "NOTES" => field.to_ascii_uppercase(),
                _ => format!("S:{field}"),
            };
        }
        let mut options = HashMap::new();
        for part in parts.next().unwrap_or_default().split(',') {
            let mut pair = part.split('=');
            if let (Some(key), Some(value), None) = (pair.next(), pair.next(), pair.next()) {
                options.insert(key.trim().to_ascii_lowercase(), value.trim());
            }
        }
        if let Some(id) = options.get("id").filter(|id| !id.is_empty()) {
            if id.len() > 512 {
                return Err(limit());
            }
            result.key = format!("id:{}", id.to_lowercase());
        }
        result.count = options
            .get("count")
            .or_else(|| options.get("c"))
            .and_then(|count| count.parse::<u32>().ok())
            .unwrap_or(0) as usize;
        result.hidden =
            options
                .get("hide")
                .and_then(|hide| match hide.to_ascii_lowercase().as_str() {
                    "true" | "yes" | "enabled" | "checked" | "1" => Some(true),
                    "false" | "no" | "disabled" | "unchecked" | "0" => Some(false),
                    _ => None,
                });
        result.down = options
            .get("conv")
            .is_some_and(|mode| mode.eq_ignore_ascii_case("d"));
        result.offset = options
            .get("conv-offset")
            .and_then(|offset| offset.parse().ok())
            .unwrap_or(0);
        result.layout = options
            .get("conv-fmt")
            .copied()
            .unwrap_or_default()
            .to_owned();
    }
    if result.count > MAX_CHARACTERS
        || result.layout.len() > MAX_CHARACTERS
        || result.key.len() > 2048
    {
        return Err(limit());
    }
    Ok(Some(result))
}

/// Only native compilation creates these opaque tokens; original input cannot
/// claim the reserved spelling. All serialized buffers remain zeroizing.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PickSpec {
    pub(crate) source: String,
    pub(crate) key: String,
    pub(crate) count: usize,
    pub(crate) hidden: Option<bool>,
    down: bool,
    offset: i32,
    layout: String,
}
impl std::fmt::Debug for PickSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PickSpec([redacted])")
    }
}
impl Zeroize for PickSpec {
    fn zeroize(&mut self) {
        self.source.zeroize();
        self.key.zeroize();
        self.layout.zeroize();
    }
}
impl Drop for PickSpec {
    fn drop(&mut self) {
        self.zeroize();
    }
}

pub(crate) fn is_internal(name: &str) -> bool {
    name.get(..PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(PREFIX))
}

/// Compile read-only entry placeholders within a picker source once. The
/// selected result is still terminal text: keys, nested prompts, deferred
/// counters and reserved internal tokens cannot be hidden in a source field.
pub(crate) fn compile_source(
    source: &str,
    resolve: &mut dyn FnMut(&str) -> Result<Option<String>, AutotypeError>,
) -> Result<String, AutotypeError> {
    let expanded = Zeroizing::new(super::values::expand_values(source, |name| {
        if is_internal(name) || name.eq_ignore_ascii_case("HMACOTP") || request(name)?.is_some() {
            return Err(invalid());
        }
        resolve(name)
    })?);
    let tokens = Zeroizing::new(super::parse_sequence(
        &expanded,
        &AutotypeContext::default(),
    )?);
    let mut out = Zeroizing::new(String::new());
    for token in tokens.iter() {
        match token {
            AutotypeToken::Text(text) => out.push_str(text),
            AutotypeToken::Key(_) => return Err(invalid()),
        }
    }
    Ok(std::mem::take(&mut *out))
}

pub(crate) fn encode(request: PickRequest, source: String) -> Result<String, AutotypeError> {
    let spec = PickSpec {
        source,
        key: request.key,
        count: request.count,
        hidden: request.hidden,
        down: request.down,
        offset: request.offset,
        layout: request.layout,
    };
    spec.validate()?;
    let json = Zeroizing::new(serde_json::to_vec(&spec).map_err(|_| invalid())?);
    let encoded = Zeroizing::new(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&*json));
    Ok(format!("{{{PREFIX}{}}}", encoded.as_str()))
}

pub(crate) fn decode(name: &str) -> Result<PickSpec, AutotypeError> {
    if !is_internal(name) || name.len() > 64 * 1024 {
        return Err(invalid());
    }
    let json = Zeroizing::new(
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(&name[PREFIX.len()..])
            .map_err(|_| invalid())?,
    );
    let spec: PickSpec = serde_json::from_slice(&json).map_err(|_| invalid())?;
    spec.validate()?;
    Ok(spec)
}

impl PickSpec {
    fn validate(&self) -> Result<(), AutotypeError> {
        if self.source.len() > MAX_CHARACTERS * 4
            || self.source.encode_utf16().count() > MAX_CHARACTERS
            || self.count > MAX_CHARACTERS
            || self.key.len() > 2048
            || self.layout.len() > MAX_CHARACTERS
        {
            return Err(limit());
        }
        Ok(())
    }

    /// Position and repeat order follow .NET char indexing. An incomplete
    /// surrogate pair cannot be sent through the UTF-8 input API.
    pub(crate) fn selected(&self, indices: &[usize]) -> Result<String, AutotypeError> {
        if indices.len() > MAX_CHARACTERS || (self.count > 0 && indices.len() != self.count) {
            return Err(invalid());
        }
        let source = Zeroizing::new(self.source.encode_utf16().collect::<Vec<_>>());
        let mut selected = Zeroizing::new(Vec::with_capacity(indices.len()));
        for &index in indices {
            let unit = *source.get(index).ok_or_else(invalid)?;
            if unit == 0 {
                return Err(invalid());
            }
            selected.push(unit);
        }
        String::from_utf16(&selected).map_err(|_| invalid())
    }

    pub(crate) fn output(&self, selected: &str) -> Result<Vec<AutotypeToken>, AutotypeError> {
        if !self.down {
            return Ok(vec![AutotypeToken::Text(selected.to_owned())]);
        }
        let mut map = HashMap::<u16, i32>::new();
        let mut next = 0i32;
        fn add(map: &mut HashMap<u16, i32>, first: u8, last: u8, next: &mut i32) {
            for unit in first..=last {
                map.entry(u16::from(unit)).or_insert(*next);
                *next += 1;
            }
        }
        for unit in self.layout.chars() {
            match unit {
                '0' => add(&mut map, b'0', b'9', &mut next),
                '1' => {
                    add(&mut map, b'1', b'9', &mut next);
                    add(&mut map, b'0', b'0', &mut next);
                }
                'a' => {
                    add(&mut map, b'a', b'z', &mut next);
                    if !self.layout.contains('A') {
                        next -= 26;
                        add(&mut map, b'A', b'Z', &mut next);
                    }
                }
                'A' => {
                    add(&mut map, b'A', b'Z', &mut next);
                    if !self.layout.contains('a') {
                        next -= 26;
                        add(&mut map, b'a', b'z', &mut next);
                    }
                }
                '?' => next += 1,
                _ => {}
            }
        }
        if !map.contains_key(&u16::from(b'0')) {
            next = 0;
            add(&mut map, b'0', b'9', &mut next);
        }
        if !map.contains_key(&u16::from(b'a')) {
            next = 0;
            add(&mut map, b'a', b'z', &mut next);
            next = 0;
            add(&mut map, b'A', b'Z', &mut next);
        }
        let mut tokens = Vec::new();
        for unit in selected.encode_utf16() {
            let Some(index) = map.get(&unit) else {
                continue;
            };
            let repeats = (i64::from(*index) + i64::from(self.offset)).max(0) as usize;
            if tokens.len().saturating_add(repeats) > MAX_OUTPUT / 6 {
                return Err(limit());
            }
            tokens.extend((0..repeats).map(|_| AutotypeToken::Key(SpecialKey::Down)));
        }
        Ok(tokens)
    }
}

pub(crate) enum ReplayStep {
    Tokens(Vec<AutotypeToken>),
    Pick(PickSpec),
}
impl Zeroize for ReplayStep {
    fn zeroize(&mut self) {
        match self {
            Self::Tokens(tokens) => tokens.zeroize(),
            Self::Pick(spec) => spec.zeroize(),
        }
    }
}
impl Drop for ReplayStep {
    fn drop(&mut self) {
        self.zeroize();
    }
}

pub(crate) fn plan(
    sequence: &str,
    context: &AutotypeContext,
) -> Result<Vec<ReplayStep>, AutotypeError> {
    let filtered = Zeroizing::new(super::comments::split_sequence_comments(sequence, false)?.0);
    let mut steps = Vec::new();
    let mut segment = Zeroizing::new(String::new());
    let mut chars = filtered.chars().peekable();
    fn flush(
        steps: &mut Vec<ReplayStep>,
        segment: &mut String,
        context: &AutotypeContext,
    ) -> Result<(), AutotypeError> {
        if !segment.is_empty() {
            steps.push(ReplayStep::Tokens(super::parse_sequence(segment, context)?));
            segment.zeroize();
            segment.clear();
        }
        Ok(())
    }
    while let Some(ch) = chars.next() {
        match ch {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                segment.push_str("{{");
            }
            '{' => {
                let mut name = Zeroizing::new(String::new());
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    name.push(inner);
                }
                if !closed {
                    return Err(AutotypeError::UnclosedPlaceholder);
                }
                if is_internal(&name) {
                    flush(&mut steps, &mut segment, context)?;
                    steps.push(ReplayStep::Pick(decode(&name)?));
                } else {
                    segment.push('{');
                    segment.push_str(&name);
                    segment.push('}');
                }
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                segment.push_str("}}");
            }
            _ => segment.push(ch),
        }
    }
    flush(&mut steps, &mut segment, context)?;
    if steps.len() > 2048 {
        return Err(limit());
    }
    Ok(steps)
}

pub(crate) fn resolve(
    steps: &[ReplayStep],
    mut choose: impl FnMut(&PickSpec) -> Result<Option<Vec<usize>>, AutotypeError>,
) -> Result<Option<Vec<AutotypeToken>>, AutotypeError> {
    let mut tokens = Vec::new();
    let mut cache: Vec<(Zeroizing<String>, Zeroizing<String>)> = Vec::new();
    let mut output_bytes = 0usize;
    for step in steps {
        let resolved = match step {
            ReplayStep::Tokens(part) => part.clone(),
            ReplayStep::Pick(spec) => {
                let selected = if spec.source.is_empty() {
                    if let Some((_, value)) =
                        cache.iter_mut().find(|(key, _)| key.as_str() == spec.key)
                    {
                        value.zeroize();
                        value.clear();
                    } else {
                        cache.push((
                            Zeroizing::new(spec.key.clone()),
                            Zeroizing::new(String::new()),
                        ));
                    }
                    Zeroizing::new(String::new())
                } else if let Some((_, value)) =
                    cache.iter().find(|(key, _)| key.as_str() == spec.key)
                {
                    Zeroizing::new(value.to_string())
                } else {
                    let Some(indices) = choose(spec)? else {
                        return Ok(None);
                    };
                    let selected = Zeroizing::new(spec.selected(&indices)?);
                    cache.push((
                        Zeroizing::new(spec.key.clone()),
                        Zeroizing::new(selected.to_string()),
                    ));
                    selected
                };
                spec.output(&selected)?
            }
        };
        for token in &resolved {
            output_bytes = output_bytes.saturating_add(match token {
                AutotypeToken::Text(text) => text.len(),
                AutotypeToken::Key(_) => 6,
            });
            if output_bytes > MAX_OUTPUT {
                return Err(limit());
            }
        }
        tokens.extend(resolved);
    }
    Ok(Some(tokens))
}
