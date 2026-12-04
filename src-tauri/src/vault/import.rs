//! Structured parsers and native Bitwarden/PlainXml/1Password 1PUX preparation.
//! a malformed or unexpected document fails with a readable error instead of
//! silently importing garbage.

use serde::Serialize;
use std::collections::HashMap;
use zeroize::{Zeroize, Zeroizing};

mod bitwarden_links;
mod bitwarden_native;
mod bitwarden_uris;
mod fields;
mod keepass_xml;
mod onepassword;
mod onepassword_native;
mod onepux;
mod onepux_archive;
mod tree;
pub use bitwarden_native::{prepare_bitwarden_import, BitwardenCounts, BitwardenImport};
pub(crate) use keepass_xml::{build_entries_exchange_document, prepare_entry_exchange_import};
pub use keepass_xml::{prepare_keepass_xml_import, KeePassXmlCounts, KeePassXmlImport};
pub use onepassword::parse_1pif;
pub use onepassword_native::{prepare_1pif_import, OnePifCounts, OnePifImport};
pub use onepux::{prepare_1pux_import, OnePuxCounts, OnePuxImport};
pub use onepux_archive::{parse_1pux_archive, OnePuxArchive};

#[cfg(test)]
mod bitwarden_tests;
#[cfg(test)]
mod onepassword_tests;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCustomField {
    pub name: String,
    pub value: String,
    pub protected: bool,
}

impl Drop for ImportCustomField {
    fn drop(&mut self) {
        self.name.zeroize();
        self.value.zeroize();
    }
}

/// One normalized import row shared by the CSV/KeePass-XML/Bitwarden paths.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRow {
    pub group: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totp: Option<String>,
    pub custom_fields: Vec<ImportCustomField>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality_check: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favorite: Option<bool>,
}

impl Drop for ImportRow {
    fn drop(&mut self) {
        self.group.zeroize();
        self.title.zeroize();
        self.username.zeroize();
        self.password.zeroize();
        self.url.zeroize();
        self.notes.zeroize();
        self.totp.zeroize();
    }
}

/// Parse an unencrypted Bitwarden `.json` export. Official item types 1–8 are
/// retained; specialized values become protected custom fields. Folders become the
/// group path, one default-mode URI becomes the URL, `login.totp` seeds TOTP, and
/// custom fields round-trip as entry fields.
pub fn parse_bitwarden_json(text: &str) -> Result<Vec<ImportRow>, String> {
    let root: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("不是有效的 Bitwarden JSON: {e}"))?;
    parse_bitwarden_rows(&root)
}

fn parse_bitwarden_rows(root: &serde_json::Value) -> Result<Vec<ImportRow>, String> {
    parse_bitwarden_rows_with_uris(root, default_login_uri, false)
}

fn parse_bitwarden_rows_with_uris(
    root: &serde_json::Value,
    uri: impl Fn(&serde_json::Value, usize) -> Result<String, String>,
    retain_links: bool,
) -> Result<Vec<ImportRow>, String> {
    for name in ["encrypted", "passwordProtected"] {
        match root.get(name) {
            Some(serde_json::Value::Bool(true)) => {
                return Err(
                    "这是加密的 Bitwarden 导出，请在 Bitwarden 中导出未加密 JSON 后重试".into(),
                );
            }
            Some(serde_json::Value::Bool(false)) | None => {}
            Some(_) => return Err("Bitwarden JSON 的加密标记无效".into()),
        }
    }
    let items = root
        .get("items")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "缺少 items 数组".to_owned())?;
    let mut folders = HashMap::new();
    for (index, folder) in optional_array(root.get("folders"))
        .map_err(|()| "Bitwarden 分组数组格式无效".to_owned())?
        .iter()
        .enumerate()
    {
        let invalid = || format!("第 {} 个 Bitwarden 分组格式无效", index + 1);
        let id = folder
            .get("id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(invalid)?;
        let name = optional_string(folder.get("name")).map_err(|()| invalid())?;
        folders.insert(id.to_owned(), name.to_owned());
    }

    let mut rows = Vec::new();
    let mut retained_link_bytes = 0usize;
    for (index, item) in items.iter().enumerate() {
        let invalid = || format!("第 {} 条不是受支持的有效 Bitwarden 记录", index + 1);
        let kind = item
            .get("type")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        if !(1..=8).contains(&kind) {
            return Err(invalid());
        }
        let favorite = match item.get("favorite") {
            None => None,
            Some(serde_json::Value::Bool(value)) => Some(*value),
            Some(_) => return Err(invalid()),
        };
        let mut title = Zeroizing::new(
            optional_string(item.get("name"))
                .map_err(|()| invalid())?
                .to_owned(),
        );
        let mut notes = Zeroizing::new(
            optional_string(item.get("notes"))
                .map_err(|()| invalid())?
                .to_owned(),
        );
        let folder_id = optional_string(item.get("folderId")).map_err(|()| invalid())?;
        let mut group = Zeroizing::new(folders.get(folder_id).cloned().unwrap_or_default());

        let mut username = Zeroizing::new(String::new());
        let mut password = Zeroizing::new(String::new());
        let mut url = Zeroizing::new(String::new());
        let mut totp = Zeroizing::new(String::new());
        if let Some(login) = item.get("login").filter(|value| !value.is_null()) {
            if !login.is_object() {
                return Err(invalid());
            }
            *url = uri(login, index)?;
            *username = optional_string(login.get("username"))
                .map_err(|()| invalid())?
                .to_owned();
            *password = optional_string(login.get("password"))
                .map_err(|()| invalid())?
                .to_owned();
            *totp = optional_string(login.get("totp"))
                .map_err(|()| invalid())?
                .to_owned();
        }

        let mut names = fields::FieldNames::new("Bitwarden");
        let mut aliases = Vec::new();
        let mut typed_targets = HashMap::new();
        let mut custom_fields: Vec<ImportCustomField> = optional_array(item.get("fields"))
            .map_err(|()| invalid())?
            .iter()
            .map(|field| -> Result<_, String> {
                if !field.is_object() {
                    return Err(invalid());
                }
                let name = optional_string(field.get("name")).map_err(|()| invalid())?;
                let source_value = optional_string(field.get("value")).map_err(|()| invalid())?;
                // Legacy missing type means Text; present metadata must be a
                // recognized numeric enum, never a guessed protection flag.
                let field_type = match field.get("type") {
                    None => 0,
                    Some(value) => value
                        .as_u64()
                        .filter(|value| *value <= 3)
                        .ok_or_else(invalid)?,
                };
                let value = if field_type == 3 {
                    bitwarden_links::resolve(item, kind, field.get("linkedId"))
                        .map_err(|()| invalid())?
                } else {
                    source_value.to_owned()
                };
                let mapped = names.field(name, value, matches!(field_type, 1 | 3));
                if retain_links && field_type == 3 {
                    aliases.push((
                        mapped.name.clone(),
                        field
                            .get("linkedId")
                            .and_then(serde_json::Value::as_i64)
                            .ok_or_else(invalid)?,
                    ));
                }
                Ok(mapped)
            })
            .collect::<Result<_, _>>()?;

        match item.get("passwordHistory") {
            None | Some(serde_json::Value::Null) => {}
            Some(value @ serde_json::Value::Array(history)) => {
                for value in history {
                    let value = value.as_object().ok_or_else(invalid)?;
                    if !value
                        .get("password")
                        .is_some_and(serde_json::Value::is_string)
                        || !matches!(
                            value.get("lastUsedDate"),
                            None | Some(serde_json::Value::Null | serde_json::Value::String(_))
                        )
                    {
                        return Err(invalid());
                    }
                }
                if !history.is_empty() {
                    // Source history contains passwords, not complete old entry
                    // versions. Archive it faithfully behind explicit reveal.
                    custom_fields.push(names.field("Password History", value.to_string(), true));
                }
            }
            Some(_) => return Err(invalid()),
        }

        if let Some((section, display, string_keys)) = typed_section(kind) {
            custom_fields.push(names.field("Item Type", display.to_owned(), false));
            match item.get(section) {
                None | Some(serde_json::Value::Null) => {}
                Some(serde_json::Value::Object(values)) => {
                    for (key, value) in values {
                        let value = match value {
                            serde_json::Value::Null => continue,
                            serde_json::Value::String(value) => value.clone(),
                            _ if string_keys.contains(&key.as_str()) => return Err(invalid()),
                            value => value.to_string(),
                        };
                        let label = format!("{display} {}", field_label(key));
                        // Financial/identity/private-key data belongs behind the
                        // same explicit reveal boundary as hidden custom values.
                        let field = names.field(&label, value, true);
                        typed_targets.insert(key.clone(), field.name.clone());
                        custom_fields.push(field);
                    }
                }
                Some(_) => return Err(invalid()),
            }
        }

        if !aliases.is_empty() {
            use super::{LinkedField, LinkedFieldSet, LinkedFieldTarget, FIELD_LINKED_FIELDS};
            let mut links = Vec::new();
            for (name, id) in aliases {
                let (section, key) = bitwarden_links::target(kind, id).map_err(|_| invalid())?;
                let target = if section == "login" {
                    LinkedFieldTarget::Field {
                        name: if key == "username" {
                            "UserName"
                        } else {
                            "Password"
                        }
                        .into(),
                    }
                } else {
                    let keys = if key == "fullName" {
                        vec!["title", "firstName", "middleName", "lastName"]
                    } else {
                        vec![key]
                    };
                    let display = typed_section(kind).ok_or_else(invalid)?.1;
                    let mut targets = Vec::new();
                    for key in keys {
                        let field_name = match typed_targets.get(key) {
                            Some(name) => name.clone(),
                            None => {
                                // Keep an editable target even when its source attribute is absent/null.
                                let field = names.field(
                                    &format!("{display} {}", field_label(key)),
                                    String::new(),
                                    true,
                                );
                                typed_targets.insert(key.to_owned(), field.name.clone());
                                let name = field.name.clone();
                                custom_fields.push(field);
                                name
                            }
                        };
                        targets.push(field_name);
                    }
                    if key == "fullName" {
                        LinkedFieldTarget::BitwardenFullName {
                            fields: targets.try_into().map_err(|_| invalid())?,
                        }
                    } else {
                        LinkedFieldTarget::Field {
                            name: targets.remove(0),
                        }
                    }
                };
                links.push(LinkedField { name, target });
            }
            let mut raw = LinkedFieldSet { version: 1, links }.as_json()?;
            retained_link_bytes = retained_link_bytes
                .checked_add(raw.len())
                .filter(|n| *n <= 32 * 1024 * 1024)
                .ok_or_else(|| "Bitwarden 链接字段超过导入资源上限；未导入任何内容".to_owned())?;
            custom_fields.push(ImportCustomField {
                name: FIELD_LINKED_FIELDS.into(),
                value: std::mem::take(&mut *raw),
                protected: true,
            });
        }

        rows.push(ImportRow {
            group: std::mem::take(&mut *group),
            title: std::mem::take(&mut *title),
            username: std::mem::take(&mut *username),
            password: std::mem::take(&mut *password),
            url: std::mem::take(&mut *url),
            notes: std::mem::take(&mut *notes),
            totp: if totp.is_empty() {
                None
            } else {
                Some(std::mem::take(&mut *totp))
            },
            custom_fields,
            quality_check: Some(kind == 1),
            favorite,
        });
    }
    Ok(rows)
}

/// Missing/null optional values remain empty; malformed values are never
/// stringified or silently discarded at the structured-import boundary.
fn optional_string(value: Option<&serde_json::Value>) -> Result<&str, ()> {
    match value {
        None | Some(serde_json::Value::Null) => Ok(""),
        Some(serde_json::Value::String(value)) => Ok(value),
        Some(_) => Err(()),
    }
}

fn optional_array(value: Option<&serde_json::Value>) -> Result<&[serde_json::Value], ()> {
    match value {
        None | Some(serde_json::Value::Null) => Ok(&[]),
        Some(serde_json::Value::Array(value)) => Ok(value),
        Some(_) => Err(()),
    }
}

/// Native entry-wide matching cannot represent mixed Bitwarden URI strategies.
/// Reject unsupported documents instead of dropping URLs or weakening a rule.
fn default_login_uri(login: &serde_json::Value, index: usize) -> Result<String, String> {
    let invalid = || format!("第 {} 条 Bitwarden 记录的网址格式无效", index + 1);
    let unsupported = || {
        format!(
            "第 {} 条 Bitwarden 记录包含多个网址或显式网址匹配规则，当前不支持；整份文件未导入",
            index + 1
        )
    };
    let uris = match login.get("uris") {
        None | Some(serde_json::Value::Null) => return Ok(String::new()),
        Some(serde_json::Value::Array(uris)) => uris,
        Some(_) => return Err(invalid()),
    };
    let mut url = None;
    for uri in uris {
        if !uri.is_object() {
            return Err(invalid());
        }
        match uri.get("match") {
            None | Some(serde_json::Value::Null) => {}
            Some(value) if value.as_u64().is_some_and(|mode| mode <= 5) => {
                return Err(unsupported());
            }
            Some(_) => return Err(invalid()),
        }
        let value = match uri.get("uri") {
            None | Some(serde_json::Value::Null) => continue,
            Some(serde_json::Value::String(value)) => value.trim(),
            Some(_) => return Err(invalid()),
        };
        if value.is_empty() {
            continue;
        }
        // The native URL field is whitespace-separated; one malformed source
        // URI must not accidentally turn into multiple matching destinations.
        if value.chars().any(char::is_whitespace) {
            return Err(invalid());
        }
        if url.replace(value).is_some() {
            return Err(unsupported());
        }
    }
    Ok(url.unwrap_or_default().to_owned())
}

/// Keys follow Bitwarden's public Export models. Unknown extensions remain
/// protected data; they must not be guessed into native KeePass controls.
fn typed_section(kind: i64) -> Option<(&'static str, &'static str, &'static [&'static str])> {
    match kind {
        3 => Some((
            "card",
            "Card",
            &[
                "cardholderName",
                "brand",
                "number",
                "expMonth",
                "expYear",
                "code",
            ],
        )),
        4 => Some((
            "identity",
            "Identity",
            &[
                "title",
                "firstName",
                "middleName",
                "lastName",
                "address1",
                "address2",
                "address3",
                "city",
                "state",
                "postalCode",
                "country",
                "company",
                "email",
                "phone",
                "ssn",
                "username",
                "passportNumber",
                "licenseNumber",
            ],
        )),
        5 => Some((
            "sshKey",
            "SSH",
            &["privateKey", "publicKey", "keyFingerprint"],
        )),
        6 => Some((
            "bankAccount",
            "Bank Account",
            &[
                "bankName",
                "nameOnAccount",
                "accountType",
                "accountNumber",
                "routingNumber",
                "branchNumber",
                "pin",
                "swiftCode",
                "iban",
                "bankContactPhone",
            ],
        )),
        7 => Some((
            "driversLicense",
            "Driver License",
            &[
                "firstName",
                "middleName",
                "lastName",
                "dateOfBirth",
                "licenseNumber",
                "issuingCountry",
                "issuingState",
                "issueDate",
                "expirationDate",
                "issuingAuthority",
                "licenseClass",
            ],
        )),
        8 => Some((
            "passport",
            "Passport",
            &[
                "surname",
                "givenName",
                "dateOfBirth",
                "sex",
                "birthPlace",
                "nationality",
                "issuingCountry",
                "passportNumber",
                "passportType",
                "nationalIdentificationNumber",
                "issuingAuthority",
                "issueDate",
                "expirationDate",
            ],
        )),
        _ => None,
    }
}

fn field_label(key: &str) -> String {
    match key {
        "ssn" => return "SSN".to_owned(),
        "pin" => return "PIN".to_owned(),
        "iban" => return "IBAN".to_owned(),
        _ => {}
    }
    let mut label = String::new();
    for (index, ch) in key.chars().enumerate() {
        if index == 0 {
            label.extend(ch.to_uppercase());
        } else {
            if ch.is_ascii_uppercase() {
                label.push(' ');
            }
            label.push(ch);
        }
    }
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitwarden_json_parses_logins_secure_notes_and_cards() {
        let text = r#"{
          "encrypted": false,
          "folders": [{ "id": "f1", "name": "Work" }],
          "items": [
            {
              "type": 1,
              "name": "GitHub",
              "notes": "note",
              "folderId": "f1",
              "login": {
                "username": "octocat",
                "password": "s3cret",
                "totp": "otpauth://totp/GitHub:octocat?secret=JBSWY3DPEHPK3PXP&issuer=GitHub",
                "uris": [{ "uri": "https://github.com" }]
              },
              "fields": [{ "name": "PIN", "value": "1234", "type": 0 },
                         { "name": "Secret PIN", "value": "5678", "type": 1 }]
            },
            { "type": 2, "name": "Wifi", "notes": "psk: hunter2", "folderId": null },
            { "type": 3, "name": "Card", "card": { "number": "4111" } }
          ]
        }"#;
        let rows = parse_bitwarden_json(text).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].title, "GitHub");
        assert_eq!(rows[0].group, "Work");
        assert_eq!(rows[0].username, "octocat");
        assert_eq!(rows[0].password, "s3cret");
        assert_eq!(rows[0].url, "https://github.com");
        assert!(rows[0].totp.as_deref().unwrap().starts_with("otpauth://"));
        assert_eq!(rows[0].custom_fields.len(), 2);
        assert_eq!(rows[0].custom_fields[0].name, "Bitwarden PIN");
        assert!(!rows[0].custom_fields[0].protected);
        assert!(rows[0].custom_fields[1].protected);
        assert_eq!(rows[1].title, "Wifi");
        assert!(rows[1].username.is_empty());
        assert_eq!(rows[2].title, "Card");
        assert!(rows[2]
            .custom_fields
            .iter()
            .any(|field| field.value == "4111" && field.protected));
    }

    #[test]
    fn bitwarden_json_rejects_malformed_and_missing_items() {
        assert!(parse_bitwarden_json("not json").is_err());
        assert!(parse_bitwarden_json(r#"{ "folders": [] }"#).is_err());
        assert!(parse_bitwarden_json(r#"{ "items": [] }"#)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn bitwarden_json_rejects_encrypted_exports_before_mapping_items() {
        for flags in [
            serde_json::json!({"encrypted": true}),
            serde_json::json!({"encrypted": true, "passwordProtected": true}),
            serde_json::json!({"encrypted": false, "passwordProtected": true}),
        ] {
            let mut export = flags;
            export["items"] = serde_json::json!([{
                "type": 1, "name": "synthetic-ciphertext-title",
                "login": {"password": "synthetic-ciphertext-password"}
            }]);
            let result = parse_bitwarden_json(&export.to_string());
            assert!(
                result.is_err(),
                "encrypted export was accepted as plaintext"
            );
            let error = result.err().unwrap();
            assert!(error.contains("加密"));
            assert!(!error.contains("synthetic-ciphertext"));
        }
    }

    #[test]
    fn bitwarden_json_validates_encryption_markers_and_accepts_legacy_plaintext() {
        for flag in [
            serde_json::json!("true"),
            serde_json::json!(1),
            serde_json::Value::Null,
        ] {
            for name in ["encrypted", "passwordProtected"] {
                let export = serde_json::json!({name: flag, "items": []});
                assert!(parse_bitwarden_json(&export.to_string()).is_err());
            }
        }
        for export in [
            r#"{"items": []}"#,
            r#"{"encrypted":false,"items": []}"#,
            r#"{"encrypted":false,"passwordProtected":false,"items": []}"#,
        ] {
            assert!(parse_bitwarden_json(export).unwrap().is_empty());
        }
    }
}
