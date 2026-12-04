//! One-pass native value substitution. Returned values are always literal.

use super::{escape_value, AutotypeError};
use zeroize::Zeroizing;

mod regex_replace;
mod transforms;

pub(crate) use regex_replace::Budget as TextReplacementBudget;

const MAX_EXPANDED_BYTES: usize = 256 * 1024;
const MAX_PLACEHOLDERS: usize = 1024;

pub(crate) fn convert_text(value: &str, mode: &str) -> Result<String, AutotypeError> {
    transforms::convert_text(value, mode)
}

pub(crate) fn replace_text(
    value: &str,
    pattern: &str,
    replacement: &str,
    budget: &mut TextReplacementBudget,
    check: &mut impl FnMut() -> Result<(), AutotypeError>,
) -> Result<String, AutotypeError> {
    regex_replace::replace_text(value, pattern, replacement, budget, check)
}

/// Keep unsupported tokens for the key parser. Escaped braces never invoke
/// the resolver, and replacement text is never scanned a second time.
pub(crate) fn expand_values(
    sequence: &str,
    resolve: impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
) -> Result<String, AutotypeError> {
    expand(sequence, resolve, false, false)
}

/// Picker source text is literal apart from its existing read-only value
/// placeholders. Raw modifier/group characters cannot become executable.
pub(crate) fn expand_literal_values(
    sequence: &str,
    resolve: impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
) -> Result<String, AutotypeError> {
    expand(sequence, resolve, false, true)
}

/// Entry compilation alone can produce interactive native tokens. Later
/// HOTP/validation passes preserve them without reinterpreting field values.
pub(crate) fn expand_values_with_picks(
    sequence: &str,
    resolve: impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
) -> Result<String, AutotypeError> {
    expand(sequence, resolve, true, false)
}

fn expand(
    sequence: &str,
    mut resolve: impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    allow_picks: bool,
    literal_text: bool,
) -> Result<String, AutotypeError> {
    if sequence.len() > MAX_EXPANDED_BYTES {
        return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
    }
    let mut out = Zeroizing::new(String::with_capacity(sequence.len()));
    let mut chars = sequence.chars().peekable();
    let mut count = 0;
    let mut replacement_budget = regex_replace::Budget::default();
    while let Some(ch) = chars.next() {
        match ch {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push_str("{{");
                if chars.peek() == Some(&'}') {
                    chars.next();
                    out.push('}');
                }
            }
            '{' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push_str("{}");
                if chars.peek() == Some(&'}') {
                    chars.next();
                    out.push('}');
                }
            }
            '{' => {
                // Literal escapes from a prior terminal expansion neither
                // resolve fields nor consume configured-placeholder budget.
                let mut lookahead = chars.clone();
                let literal = lookahead.next().is_some_and(|ch| {
                    matches!(ch, '^' | '+' | '%' | '~' | '(' | ')' | '{' | '}')
                        && lookahead.next() == Some('}')
                });
                if !literal {
                    count += 1;
                    if count > MAX_PLACEHOLDERS {
                        return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
                    }
                }
                let mut name = Zeroizing::new(String::new());
                let mut transformed = None;
                let mut closed = false;
                while let Some(inner) = chars.next() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    name.push(inner);
                    if name.eq_ignore_ascii_case("T-CONV:") {
                        transformed = Some(transforms::read_value(
                            &mut chars,
                            &mut resolve,
                            &mut count,
                        )?);
                        closed = true;
                        break;
                    }
                    if name.eq_ignore_ascii_case("T-REPLACE-RX:") {
                        transformed = Some(regex_replace::read_value(
                            &mut chars,
                            &mut resolve,
                            &mut count,
                            &mut replacement_budget,
                        )?);
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err(AutotypeError::UnclosedPlaceholder);
                }
                if super::syntax::is_literal_escape(&name) {
                    out.push('{');
                    out.push_str(&name);
                    out.push('}');
                    continue;
                }
                if name.eq_ignore_ascii_case("CLEARFIELD") {
                    if literal_text {
                        return Err(AutotypeError::Policy(
                            "AUTOTYPE_CHARACTER_SELECTION_INVALID".into(),
                        ));
                    }
                    // Only configured syntax reaches the fixed native macro;
                    // resolved fields remain escaped terminal values.
                    out.push_str("{CLEARFIELD}");
                    continue;
                }
                if allow_picks && super::picking::is_internal(&name) {
                    return Err(AutotypeError::Policy(
                        "AUTOTYPE_CHARACTER_SELECTION_INVALID".into(),
                    ));
                }
                if transformed.is_none() {
                    if let Some(request) = super::picking::request(&name)? {
                        if !allow_picks {
                            return Err(AutotypeError::Policy(
                                "AUTOTYPE_CHARACTER_SELECTION_INVALID".into(),
                            ));
                        }
                        let source = Zeroizing::new(resolve(&request.field)?.ok_or_else(|| {
                            AutotypeError::Policy("AUTOTYPE_CHARACTER_SOURCE_MISSING".into())
                        })?);
                        let source = super::picking::compile_source(&source, &mut resolve)?;
                        let token = Zeroizing::new(super::picking::encode(request, source)?);
                        if out.len().saturating_add(token.len()) > MAX_EXPANDED_BYTES {
                            return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
                        }
                        out.push_str(&token);
                        continue;
                    }
                }
                let resolved = match transformed {
                    Some(value) => Some(value),
                    None => resolve(&name)?,
                };
                if let Some(value) = resolved {
                    let value = Zeroizing::new(value);
                    // Check before allocating the escaped copy.
                    let extra = value
                        .chars()
                        .map(|ch| {
                            if matches!(ch, '^' | '+' | '%' | '~' | '(' | ')' | '{' | '}') {
                                2
                            } else {
                                0
                            }
                        })
                        .sum::<usize>();
                    if out.len().saturating_add(value.len()).saturating_add(extra)
                        > MAX_EXPANDED_BYTES
                    {
                        return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
                    }
                    let escaped = Zeroizing::new(escape_value(&value));
                    out.push_str(&escaped);
                } else {
                    out.push('{');
                    out.push_str(&name);
                    out.push('}');
                }
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push_str("}}");
            }
            '^' | '+' | '%' | '~' | '(' | ')' if literal_text => {
                out.push('{');
                out.push(ch);
                out.push('}');
            }
            _ => out.push(ch),
        }
        if out.len() > MAX_EXPANDED_BYTES {
            return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
        }
    }
    if out.len() > MAX_EXPANDED_BYTES {
        return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
    }
    Ok(std::mem::take(&mut *out))
}

#[cfg(test)]
#[path = "values_tests.rs"]
mod tests;
