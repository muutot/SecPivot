//! Pure UTF-8 text transformations; results enter as terminal, escaped text.
//! Raw/key execution, nested conversions and deferred HOTP are unsupported.

use super::{AutotypeError, MAX_EXPANDED_BYTES, MAX_PLACEHOLDERS};
use base64::Engine;
use std::iter::Peekable;
use zeroize::Zeroizing;

fn invalid() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_TRANSFORM_INVALID".into())
}
fn limit() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into())
}

pub(super) fn part(
    chars: &mut impl Iterator<Item = char>,
    separator: char,
) -> Result<Zeroizing<String>, AutotypeError> {
    let mut text = Zeroizing::new(String::new());
    for ch in chars {
        if ch == separator {
            return Ok(text);
        }
        text.push(ch);
        if text.len() > MAX_EXPANDED_BYTES {
            return Err(limit());
        }
    }
    Err(invalid())
}

pub(super) fn read_separator(
    chars: &mut impl Iterator<Item = char>,
) -> Result<char, AutotypeError> {
    let separator = chars.next().ok_or_else(invalid)?;
    if separator.is_ascii_alphanumeric()
        || separator.is_whitespace()
        || matches!(separator, '{' | '}')
    {
        return Err(invalid());
    }
    Ok(separator)
}

pub(super) fn read_value<I: Iterator<Item = char>>(
    chars: &mut Peekable<I>,
    resolve: &mut impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    count: &mut usize,
) -> Result<String, AutotypeError> {
    let separator = read_separator(chars)?;
    // Parse source parameters before resolving values: a field containing the
    // delimiter cannot change the conversion command or its parameter count.
    let source = part(chars, separator)?;
    let mode = part(chars, separator)?;
    if chars.next() != Some('}') {
        return Err(invalid());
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
        return Err(invalid());
    }
    let input = parameter_value(&source, resolve, count)?;
    convert_text(&input, &mode)
}

/// Pure conversion shared with read-only reports. This does not parse keys,
/// resolve values, escape input, display a picker or consume an OTP counter.
pub(super) fn convert_text(input: &str, mode: &str) -> Result<String, AutotypeError> {
    if input.len() > MAX_EXPANDED_BYTES {
        return Err(limit());
    }
    match mode {
        "u" | "upper" => case_output(input.chars().flat_map(char::to_uppercase)),
        "l" | "lower" => case_output(input.chars().flat_map(char::to_lowercase)),
        "base64" => {
            let size = input.len().saturating_add(2) / 3 * 4;
            if size > MAX_EXPANDED_BYTES {
                return Err(limit());
            }
            Ok(base64::engine::general_purpose::STANDARD.encode(input.as_bytes()))
        }
        "base64-dec" => decode_base64(input),
        "hex" => encode_hex(input),
        "hex-dec" => decode_hex(input),
        "uri" => encode_uri(input),
        "uri-dec" => decode_uri(input),
        _ => Err(invalid()),
    }
}

fn case_output(chars: impl Iterator<Item = char>) -> Result<String, AutotypeError> {
    let mut out = Zeroizing::new(String::new());
    for ch in chars {
        if out.len().saturating_add(ch.len_utf8()) > MAX_EXPANDED_BYTES {
            return Err(limit());
        }
        out.push(ch);
    }
    Ok(std::mem::take(&mut *out))
}

fn decoded_utf8(bytes: &[u8]) -> Result<String, AutotypeError> {
    // Keep the caller's owned bytes zeroizing on invalid UTF-8 too.
    Ok(std::str::from_utf8(bytes)
        .map_err(|_| invalid())?
        .to_owned())
}

fn decode_base64(input: &str) -> Result<String, AutotypeError> {
    let mut out = Zeroizing::new(Vec::new());
    // decode_vec may write a partial result before refusing malformed input;
    // the owned zeroizing buffer covers both success and failure.
    base64::engine::general_purpose::STANDARD
        .decode_vec(input.as_bytes(), &mut out)
        .map_err(|_| invalid())?;
    if out.len() > MAX_EXPANDED_BYTES {
        return Err(limit());
    }
    decoded_utf8(&out)
}

fn decode_hex(input: &str) -> Result<String, AutotypeError> {
    if !input.len().is_multiple_of(2) {
        return Err(invalid());
    }
    let mut out = Zeroizing::new(Vec::with_capacity(input.len() / 2));
    for pair in input.as_bytes().chunks_exact(2) {
        let hi = hex_digit(pair[0]).ok_or_else(invalid)?;
        let lo = hex_digit(pair[1]).ok_or_else(invalid)?;
        out.push(hi * 16 + lo);
    }
    decoded_utf8(&out)
}

pub(super) fn parameter_value(
    source: &str,
    resolve: &mut impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    count: &mut usize,
) -> Result<Zeroizing<String>, AutotypeError> {
    parameter(source, resolve, count, ParameterSyntax::Text)
}

pub(super) fn pattern_value(
    source: &str,
    resolve: &mut impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    count: &mut usize,
) -> Result<Zeroizing<String>, AutotypeError> {
    parameter(source, resolve, count, ParameterSyntax::Regex)
}

pub(super) fn replacement_value(
    source: &str,
    resolve: &mut impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    count: &mut usize,
) -> Result<Zeroizing<String>, AutotypeError> {
    parameter(source, resolve, count, ParameterSyntax::Replacement)
}

#[derive(Clone, Copy)]
enum ParameterSyntax {
    Text,
    Regex,
    Replacement,
}

fn parameter(
    source: &str,
    resolve: &mut impl FnMut(&str) -> Result<Option<String>, AutotypeError>,
    count: &mut usize,
    syntax: ParameterSyntax,
) -> Result<Zeroizing<String>, AutotypeError> {
    let mut out = Zeroizing::new(String::new());
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '$' if matches!(syntax, ParameterSyntax::Replacement) && chars.peek() == Some(&'{') => {
                // Braced replacement groups are source syntax, not vault
                // placeholders. Ordinary {USERNAME}/{S:field}/REF still resolve.
                chars.next();
                out.push_str("${");
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '{' {
                        return Err(invalid());
                    }
                    out.push(inner);
                    if out.len() > MAX_EXPANDED_BYTES {
                        return Err(limit());
                    }
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err(invalid());
                }
            }
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut name = Zeroizing::new(String::new());
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    if inner == '{' {
                        return Err(invalid());
                    }
                    name.push(inner);
                }
                if !closed || name.eq_ignore_ascii_case("HMACOTP") {
                    return Err(invalid());
                }
                // Retain regex repetition/property braces as pattern syntax;
                // missing ordinary/custom/reference fields still refuse.
                if matches!(syntax, ParameterSyntax::Regex)
                    && ((!name.is_empty()
                        && name.bytes().all(|ch| ch.is_ascii_digit() || ch == b','))
                        || out.ends_with("\\p")
                        || out.ends_with("\\P"))
                {
                    out.push('{');
                    out.push_str(&name);
                    out.push('}');
                    if out.len() > MAX_EXPANDED_BYTES {
                        return Err(limit());
                    }
                    continue;
                }
                *count += 1;
                if *count > MAX_PLACEHOLDERS {
                    return Err(limit());
                }
                let value = Zeroizing::new(resolve(&name)?.ok_or_else(invalid)?);
                if out.len().saturating_add(value.len()) > MAX_EXPANDED_BYTES {
                    return Err(limit());
                }
                out.push_str(&value);
            }
            _ => out.push(ch),
        }
        if out.len() > MAX_EXPANDED_BYTES {
            return Err(limit());
        }
    }
    Ok(out)
}

const HEX: &[u8; 16] = b"0123456789ABCDEF";

fn encode_hex(input: &str) -> Result<String, AutotypeError> {
    let size = input.len().saturating_mul(2);
    if size > MAX_EXPANDED_BYTES {
        return Err(limit());
    }
    let mut out = Zeroizing::new(String::with_capacity(size));
    for byte in input.bytes() {
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 15)] as char);
    }
    Ok(std::mem::take(&mut *out))
}

fn unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

fn encode_uri(input: &str) -> Result<String, AutotypeError> {
    let size = input
        .bytes()
        .map(|byte| if unreserved(byte) { 1 } else { 3 })
        .sum::<usize>();
    if size > MAX_EXPANDED_BYTES {
        return Err(limit());
    }
    let mut out = Zeroizing::new(String::with_capacity(size));
    for byte in input.bytes() {
        if unreserved(byte) {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(HEX[usize::from(byte >> 4)] as char);
            out.push(HEX[usize::from(byte & 15)] as char);
        }
    }
    Ok(std::mem::take(&mut *out))
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_uri(input: &str) -> Result<String, AutotypeError> {
    let bytes = input.as_bytes();
    let mut out = Zeroizing::new(Vec::with_capacity(bytes.len()));
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hi = bytes
                .get(index + 1)
                .copied()
                .and_then(hex_digit)
                .ok_or_else(invalid)?;
            let lo = bytes
                .get(index + 2)
                .copied()
                .and_then(hex_digit)
                .ok_or_else(invalid)?;
            out.push(hi * 16 + lo);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    // Do not move bytes into FromUtf8Error: the owned temporary stays zeroizing
    // on invalid UTF-8 too. '+' is literal, not HTML form space decoding.
    decoded_utf8(&out)
}
