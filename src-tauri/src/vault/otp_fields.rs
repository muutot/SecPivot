//! KeePass EntryUtil's native split OTP fields, decoded only in the session.

use crate::crypto::otp::{HashAlgo, OtpKind, OtpSpec};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use keepass::db::Entry;
use zeroize::{Zeroize, Zeroizing};

pub(crate) const HOTP_COUNTER: &str = "HmacOtp-Counter";
const HOTP_SECRETS: [&str; 4] = [
    "HmacOtp-Secret",
    "HmacOtp-Secret-Hex",
    "HmacOtp-Secret-Base32",
    "HmacOtp-Secret-Base64",
];
const TOTP_SECRETS: [&str; 4] = [
    "TimeOtp-Secret",
    "TimeOtp-Secret-Hex",
    "TimeOtp-Secret-Base32",
    "TimeOtp-Secret-Base64",
];

pub(crate) struct SensitiveOtpSpec(pub(crate) OtpSpec);

impl Drop for SensitiveOtpSpec {
    fn drop(&mut self) {
        self.0.secret.zeroize();
    }
}

/// Only known seed fields are masked; similarly prefixed user labels stay ordinary.
pub(crate) fn is_otp_secret_field(name: &str) -> bool {
    HOTP_SECRETS.contains(&name)
        || TOTP_SECRETS.contains(&name)
        || matches!(name, "otp" | "TimeOtp" | "HmacOtp" | "SteamOtp" | "steam")
}

fn fields(kind: OtpKind) -> &'static [&'static str] {
    match kind {
        OtpKind::Hotp => &HOTP_SECRETS,
        OtpKind::Totp => &TOTP_SECRETS,
        OtpKind::Steam => &[],
    }
}

pub(crate) fn has_official_otp(entry: &Entry, kind: OtpKind) -> bool {
    fields(kind)
        .iter()
        .any(|name| entry.get(name).is_some_and(|value| !value.is_empty()))
}

fn hex_digit(value: u8) -> Result<u8, String> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        b'A'..=b'F' => Ok(value - b'A' + 10),
        _ => Err("OTP_SECRET_INVALID".into()),
    }
}

fn decode_secret(value: &str, encoding: usize) -> Result<Vec<u8>, String> {
    if value.len() > 65536 {
        return Err("OTP_SECRET_TOO_LARGE".into());
    }
    let mut decoded = Zeroizing::new(Vec::new());
    match encoding {
        0 => decoded.extend_from_slice(value.as_bytes()),
        1 => {
            if !value.len().is_multiple_of(2) {
                return Err("OTP_SECRET_INVALID".into());
            }
            for pair in value.as_bytes().chunks_exact(2) {
                decoded.push((hex_digit(pair[0])? << 4) | hex_digit(pair[1])?);
            }
        }
        2 => {
            let mut bits = 0u32;
            let mut accumulator = 0u32;
            for ch in value
                .chars()
                .filter(|ch| !ch.is_whitespace() && !matches!(*ch, '-' | '='))
            {
                let index = match ch.to_ascii_uppercase() {
                    'A'..='Z' => ch.to_ascii_uppercase() as u32 - 'A' as u32,
                    '2'..='7' => ch as u32 - '2' as u32 + 26,
                    _ => return Err("OTP_SECRET_INVALID".into()),
                };
                accumulator = (accumulator << 5) | index;
                bits += 5;
                if bits >= 8 {
                    bits -= 8;
                    decoded.push((accumulator >> bits) as u8);
                }
            }
        }
        3 => {
            let filtered = Zeroizing::new(
                value
                    .chars()
                    .filter(|ch| !ch.is_ascii_whitespace())
                    .collect::<String>(),
            );
            *decoded = STANDARD
                .decode(filtered.as_bytes())
                .map_err(|_| "OTP_SECRET_INVALID")?;
        }
        _ => return Err("OTP_SECRET_INVALID".into()),
    }
    if decoded.is_empty() {
        return Err("OTP_SECRET_EMPTY".into());
    }
    Ok(std::mem::take(&mut *decoded))
}

fn number(entry: &Entry, field: &str, default: u64) -> Result<u64, String> {
    match entry.get(field).map(str::trim) {
        None | Some("") => Ok(default),
        Some(value) => value.parse().map_err(|_| "OTP_PARAMETER_INVALID".into()),
    }
}

/// Preserve KeePass's first-nonempty Secret/Hex/Base32/Base64 precedence.
/// Malformed chosen secrets do not fall through to a different identity.
pub(crate) fn parse_official_otp(entry: &Entry, kind: OtpKind) -> Option<Result<OtpSpec, String>> {
    let (encoding, value) = fields(kind).iter().enumerate().find_map(|(index, name)| {
        entry
            .get(name)
            .filter(|value| !value.is_empty())
            .map(|value| (index, value))
    })?;
    Some((|| {
        let mut spec = SensitiveOtpSpec(OtpSpec {
            kind,
            secret: decode_secret(value, encoding)?,
            algorithm: HashAlgo::Sha1,
            digits: 6,
            period: if kind == OtpKind::Hotp { 0 } else { 30 },
            counter: 0,
        });
        if kind == OtpKind::Hotp {
            spec.0.counter = number(entry, HOTP_COUNTER, 0)?;
        } else {
            let digits = number(entry, "TimeOtp-Length", 6)?;
            if digits > 8 {
                return Err("OTP_PARAMETER_INVALID".into());
            }
            spec.0.digits = if digits == 0 { 6 } else { digits as u32 };
            let period = number(entry, "TimeOtp-Period", 30)?;
            if period > u32::MAX as u64 {
                return Err("OTP_PARAMETER_INVALID".into());
            }
            spec.0.period = if period == 0 { 30 } else { period };
            spec.0.algorithm = match entry.get("TimeOtp-Algorithm").unwrap_or("") {
                "" | "HMAC-SHA-1" | "SHA1" => HashAlgo::Sha1,
                "HMAC-SHA-256" | "SHA256" => HashAlgo::Sha256,
                "HMAC-SHA-512" | "SHA512" => HashAlgo::Sha512,
                _ => return Err("OTP_PARAMETER_INVALID".into()),
            };
        }
        Ok(OtpSpec {
            secret: std::mem::take(&mut spec.0.secret),
            kind: spec.0.kind,
            algorithm: spec.0.algorithm,
            digits: spec.0.digits,
            period: spec.0.period,
            counter: spec.0.counter,
        })
    })())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::otp;
    use keepass::Database;

    fn parsed(fields: &[(&str, &str)], kind: OtpKind) -> Result<OtpSpec, String> {
        let mut db = Database::new();
        let id = db.root_mut().add_entry().id();
        for (name, value) in fields {
            db.entry_mut(id).unwrap().set_unprotected(*name, *value);
        }
        parse_official_otp(&db.entry(id).unwrap(), kind).unwrap()
    }

    #[test]
    fn separated_secrets_decode_all_encodings_and_hotp_rfc_counters() {
        let expected = [
            "755224", "287082", "359152", "969429", "338314", "254676", "287922", "162583",
            "399871", "520489",
        ];
        for (field, seed) in [
            ("HmacOtp-Secret", "12345678901234567890"),
            (
                "HmacOtp-Secret-Hex",
                "3132333435363738393031323334353637383930",
            ),
            ("HmacOtp-Secret-Base32", "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"),
            ("HmacOtp-Secret-Base64", "MTIzNDU2Nzg5MDEyMzQ1Njc4OTA="),
        ] {
            for (counter, code) in expected.iter().enumerate() {
                let counter = counter.to_string();
                let spec =
                    parsed(&[(field, seed), (HOTP_COUNTER, &counter)], OtpKind::Hotp).unwrap();
                assert_eq!(spec.secret, b"12345678901234567890");
                assert_eq!(otp::compute(&spec, 0).unwrap().code, *code);
            }
        }
        assert_eq!(
            parsed(&[("TimeOtp-Secret", "中文😀")], OtpKind::Totp)
                .unwrap()
                .secret,
            "中文😀".as_bytes()
        );
    }

    #[test]
    fn separated_secret_precedence_is_first_nonempty_without_invalid_fallback() {
        let mut db = Database::new();
        let id = db.root_mut().add_entry().id();
        assert!(parse_official_otp(&db.entry(id).unwrap(), OtpKind::Steam).is_none());
        assert!(parse_official_otp(&db.entry(id).unwrap(), OtpKind::Hotp).is_none());
        assert_eq!(
            parsed(
                &[
                    ("HmacOtp-Secret", "first"),
                    ("HmacOtp-Secret-Hex", "7365636f6e64")
                ],
                OtpKind::Hotp
            )
            .unwrap()
            .secret,
            b"first"
        );
        assert_eq!(
            parsed(
                &[
                    ("HmacOtp-Secret", ""),
                    ("HmacOtp-Secret-Hex", "7365636f6e64")
                ],
                OtpKind::Hotp
            )
            .unwrap()
            .secret,
            b"second"
        );
        assert!(parsed(
            &[
                ("HmacOtp-Secret-Hex", "gg"),
                ("HmacOtp-Secret-Base32", "MZXW6")
            ],
            OtpKind::Hotp
        )
        .is_err());
        assert_eq!(
            parsed(
                &[("HmacOtp-Secret", "hotp"), ("TimeOtp-Secret", "totp")],
                OtpKind::Totp
            )
            .unwrap()
            .secret,
            b"totp"
        );
    }

    #[test]
    fn separated_totp_parameters_defaults_aliases_and_invalid_values() {
        let base = ("TimeOtp-Secret", "12345678901234567890");
        for fields in [
            vec![base],
            vec![base, ("TimeOtp-Length", "0"), ("TimeOtp-Period", "0")],
            vec![base, ("TimeOtp-Length", ""), ("TimeOtp-Period", "")],
        ] {
            let spec = parsed(&fields, OtpKind::Totp).unwrap();
            assert_eq!(
                (spec.digits, spec.period, spec.algorithm),
                (6, 30, HashAlgo::Sha1)
            );
        }
        for (value, algorithm) in [
            ("HMAC-SHA-1", HashAlgo::Sha1),
            ("HMAC-SHA-256", HashAlgo::Sha256),
            ("HMAC-SHA-512", HashAlgo::Sha512),
            ("SHA1", HashAlgo::Sha1),
            ("SHA256", HashAlgo::Sha256),
            ("SHA512", HashAlgo::Sha512),
        ] {
            assert_eq!(
                parsed(&[base, ("TimeOtp-Algorithm", value)], OtpKind::Totp)
                    .unwrap()
                    .algorithm,
                algorithm
            );
        }
        for (field, values) in [
            ("TimeOtp-Length", vec!["-1", "9", "1.5", "bad"]),
            ("TimeOtp-Period", vec!["-1", "4294967296", "bad"]),
            ("TimeOtp-Algorithm", vec!["MD5", "sha1", " HMAC-SHA-1 "]),
        ] {
            for value in values {
                assert!(parsed(&[base, (field, value)], OtpKind::Totp).is_err());
            }
        }
        assert_eq!(
            parsed(
                &[
                    base,
                    ("TimeOtp-Length", "1"),
                    ("TimeOtp-Period", "4294967295")
                ],
                OtpKind::Totp
            )
            .unwrap()
            .period,
            u32::MAX as u64
        );
    }

    #[test]
    fn separated_secrets_enforce_bounds_exact_masks_and_encoding_errors() {
        for (field, value) in [
            ("HmacOtp-Secret-Hex", "0"),
            ("HmacOtp-Secret-Hex", "gg"),
            ("HmacOtp-Secret-Base32", "#"),
            ("HmacOtp-Secret-Base32", "A"),
            ("HmacOtp-Secret-Base64", "?"),
            ("HmacOtp-Secret-Base64", " "),
        ] {
            assert!(parsed(&[(field, value)], OtpKind::Hotp).is_err());
        }
        assert!(parsed(&[("HmacOtp-Secret", &"x".repeat(65536))], OtpKind::Hotp).is_ok());
        assert_eq!(
            parsed(&[("HmacOtp-Secret", &"x".repeat(65537))], OtpKind::Hotp).unwrap_err(),
            "OTP_SECRET_TOO_LARGE"
        );
        for field in HOTP_SECRETS.into_iter().chain(TOTP_SECRETS) {
            assert!(is_otp_secret_field(field));
        }
        for field in [
            "HmacOtp-Secret-label",
            "TimeOtp-SecretLabel",
            "hmacotp-secret",
            "TimeOtp-Counter",
            "TimeOtp-Algorithm",
        ] {
            assert!(!is_otp_secret_field(field));
        }
        assert_eq!(
            parsed(
                &[(
                    "HmacOtp-Secret-Base32",
                    "GEZD GNBV-GY3TQOJQ=GEZDGNBVGY3TQOJQ"
                )],
                OtpKind::Hotp
            )
            .unwrap()
            .secret,
            b"12345678901234567890"
        );
        assert_eq!(
            parsed(
                &[("HmacOtp-Secret-Base64", "MTIz\r\nNDU2Nzg5MDEyMzQ1Njc4OTA=")],
                OtpKind::Hotp
            )
            .unwrap()
            .secret,
            b"12345678901234567890"
        );
    }

    #[test]
    fn separated_fields_match_exact_official_secret_and_hmac_library_oracle() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/otp-comments-oracle.json"
        ))
        .unwrap();
        let mut compatible = 0;
        for row in oracle["secrets"].as_array().unwrap() {
            if row["compatible"] != true {
                continue;
            }
            let fields = row["fields"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str().unwrap()))
                .collect::<Vec<_>>();
            let kind = if row["prefix"] == "HmacOtp-" {
                OtpKind::Hotp
            } else {
                OtpKind::Totp
            };
            let spec = parsed(&fields, kind).unwrap();
            let hex = spec
                .secret
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<String>();
            assert_eq!(hex, row["expectedHex"].as_str().unwrap());
            compatible += 1;
        }
        assert_eq!(compatible, 18);
        for row in oracle["hotp"].as_array().unwrap() {
            let counter = row["counter"].as_u64().unwrap().to_string();
            let spec = parsed(
                &[
                    ("HmacOtp-Secret", "12345678901234567890"),
                    (HOTP_COUNTER, &counter),
                ],
                OtpKind::Hotp,
            )
            .unwrap();
            assert_eq!(
                otp::compute(&spec, 0).unwrap().code,
                row["code"].as_str().unwrap()
            );
        }
        for row in oracle["totp"].as_array().unwrap() {
            let algorithm = row["algorithm"].as_str().unwrap();
            let secret = match algorithm {
                "HMAC-SHA-1" => "12345678901234567890",
                "HMAC-SHA-256" => "12345678901234567890123456789012",
                _ => "1234567890123456789012345678901234567890123456789012345678901234",
            };
            let spec = parsed(
                &[
                    ("TimeOtp-Secret", secret),
                    ("TimeOtp-Length", "8"),
                    ("TimeOtp-Algorithm", algorithm),
                ],
                OtpKind::Totp,
            )
            .unwrap();
            assert_eq!(
                otp::compute(&spec, row["time"].as_u64().unwrap())
                    .unwrap()
                    .code,
                row["code"].as_str().unwrap()
            );
        }
    }
}
