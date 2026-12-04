//! Bounded T-REPLACE-RX. All parameters resolve once; output stays terminal text.
use super::transforms::{parameter_value, part, pattern_value, read_separator, replacement_value};
use super::{AutotypeError, MAX_EXPANDED_BYTES};
use regex::{Captures, Regex, RegexBuilder};
use std::iter::Peekable;
use zeroize::Zeroizing;

const MAX_PATTERN_BYTES: usize = 4096;
const MAX_CAPTURES: usize = 64;
const MAX_MATCHES: usize = 1024;
const MAX_WORK: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub(crate) struct Budget {
    matches: usize,
    work: usize,
}

fn invalid() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_TRANSFORM_INVALID".into())
}
fn limit() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into())
}

fn append(out: &mut String, text: &str) -> Result<(), AutotypeError> {
    if out.len().saturating_add(text.len()) > MAX_EXPANDED_BYTES {
        return Err(limit());
    }
    out.push_str(text);
    Ok(())
}

pub(super) fn read_value<I: Iterator<Item = char>>(
    chars: &mut Peekable<I>,
    resolve: &mut impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    count: &mut usize,
    budget: &mut Budget,
) -> Result<String, AutotypeError> {
    let separator = read_separator(chars)?;
    // Finish syntax before any resolver call, including optional replacement.
    let source = part(chars, separator)?;
    let pattern = part(chars, separator)?;
    let replacement = if chars.peek() == Some(&'}') {
        Zeroizing::new(String::new())
    } else {
        part(chars, separator)?
    };
    if chars.next() != Some('}') {
        return Err(invalid());
    }
    let input = parameter_value(&source, resolve, count)?;
    let pattern = pattern_value(&pattern, resolve, count)?;
    let replacement = replacement_value(&replacement, resolve, count)?;
    replace_text(&input, &pattern, &replacement, budget, &mut || Ok(()))
}

pub(super) fn replace_text(
    input: &str,
    pattern: &str,
    replacement: &str,
    budget: &mut Budget,
    check: &mut impl FnMut() -> Result<(), AutotypeError>,
) -> Result<String, AutotypeError> {
    check()?;
    if input.len() > MAX_EXPANDED_BYTES || replacement.len() > MAX_EXPANDED_BYTES {
        return Err(limit());
    }
    if pattern.len() > MAX_PATTERN_BYTES {
        return Err(limit());
    }
    let regex = RegexBuilder::new(pattern)
        .size_limit(256 * 1024)
        .dfa_size_limit(64 * 1024)
        .nest_limit(32)
        .build()
        .map_err(|_| invalid())?;
    if regex.captures_len().saturating_sub(1) > MAX_CAPTURES {
        return Err(limit());
    }
    // .NET numbers unnamed groups first, then named groups in source order.
    // Rust numbers all groups lexically; retain only this index translation.
    let mut numbers = vec![0];
    for named in [false, true] {
        numbers.extend(
            regex
                .capture_names()
                .enumerate()
                .skip(1)
                .filter_map(|(index, name)| (name.is_some() == named).then_some(index)),
        );
    }
    let mut out = Zeroizing::new(String::new());
    let mut cursor = 0;
    let mut matches = regex.captures_iter(input);
    loop {
        check()?;
        // A conservative finite work admission, shared by all replacements in
        // one compilation. This is not a wall-clock deadline or heap guarantee.
        let work = input
            .len()
            .saturating_sub(cursor)
            .saturating_add(1)
            .saturating_mul(pattern.len().max(1));
        budget.work = budget.work.saturating_add(work);
        if budget.work > MAX_WORK {
            return Err(limit());
        }
        let Some(captures) = matches.next() else {
            break;
        };
        budget.matches += 1;
        if budget.matches > MAX_MATCHES {
            return Err(limit());
        }
        budget.work = budget.work.saturating_add(replacement.len());
        if budget.work > MAX_WORK {
            return Err(limit());
        }
        let matched = captures.get(0).ok_or_else(invalid)?;
        append(&mut out, &input[cursor..matched.start()])?;
        substitute(&mut out, replacement, input, &regex, &captures, &numbers)?;
        cursor = matched.end();
    }
    append(&mut out, &input[cursor..])?;
    Ok(std::mem::take(&mut *out))
}

fn number(value: &str) -> Option<usize> {
    if value.is_empty() || !value.bytes().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    value.bytes().try_fold(0usize, |number, ch| {
        number.checked_mul(10)?.checked_add(usize::from(ch - b'0'))
    })
}

fn substitute(
    out: &mut String,
    replacement: &str,
    input: &str,
    regex: &Regex,
    captures: &Captures<'_>,
    numbers: &[usize],
) -> Result<(), AutotypeError> {
    let matched = captures.get(0).ok_or_else(invalid)?;
    let bytes = replacement.as_bytes();
    let mut cursor = 0;
    while cursor < bytes.len() {
        let Some(relative) = replacement[cursor..].find('$') else {
            return append(out, &replacement[cursor..]);
        };
        let dollar = cursor + relative;
        append(out, &replacement[cursor..dollar])?;
        cursor = dollar + 1;
        let Some(&next) = bytes.get(cursor) else {
            return append(out, "$");
        };
        let direct = match next {
            b'$' => Some("$"),
            b'&' => Some(matched.as_str()),
            b'\x60' => Some(&input[..matched.start()]),
            b'\'' => Some(&input[matched.end()..]),
            b'_' => Some(input),
            b'+' => Some(
                captures
                    .get(*numbers.last().ok_or_else(invalid)?)
                    .map_or("", |value| value.as_str()),
            ),
            _ => None,
        };
        if let Some(text) = direct {
            append(out, text)?;
            cursor += 1;
            continue;
        }
        let token = if next == b'{' {
            replacement[cursor + 1..]
                .find('}')
                .map(|end| (cursor + 1, cursor + 1 + end, cursor + 2 + end))
        } else if next.is_ascii_digit() {
            let end = cursor
                + bytes[cursor..]
                    .iter()
                    .take_while(|ch| ch.is_ascii_digit())
                    .count();
            Some((cursor, end, end))
        } else {
            None
        };
        let Some((start, end, after)) = token else {
            append(out, "$")?;
            continue;
        };
        let name = &replacement[start..end];
        let index = if name.bytes().all(|ch| ch.is_ascii_digit()) {
            number(name).and_then(|value| numbers.get(value).copied())
        } else if next == b'{' {
            regex.capture_names().position(|value| value == Some(name))
        } else {
            None
        };
        if let Some(index) = index {
            append(out, captures.get(index).map_or("", |value| value.as_str()))?;
        } else {
            // Unknown/overflowing groups are literal, rather than a fallback
            // to a shorter numeric group or Rust's empty expansion.
            append(out, &replacement[dollar..after])?;
        }
        cursor = after;
    }
    Ok(())
}
