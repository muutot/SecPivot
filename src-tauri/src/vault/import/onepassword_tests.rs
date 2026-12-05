//! Synthetic fixtures follow the standard/Windows schemas in Bitwarden's
//! 1PIF importer at 1a8bdbfe625bff90a9c0cabef2002e37f6038fa1.
//! No real credentials, native export or licensed fixture text is copied.

use super::parse_1pif;
use crate::vault::{CustomField, EntryInput, VaultSession, ROOT_GROUP_UUID};

const STANDARD: &str = r#"{"typeName":"webforms.WebForm","title":"测试 Login","location":"https://one.example","secureContents":{"fields":[{"name":"email","designation":"username","value":" demo "},{"name":"password","designation":"password","type":"P","value":" synthetic "}],"URLs":[{"url":"https://two.example"},{"url":"https://one.example"}],"notesPlain":"first\r\nsecond","sections":[{"title":"Admin","fields":[{"n":"secret","t":"PIN","k":"concealed","v":"1234"},{"n":"public","t":"PIN","k":"string","v":"5678"},{"n":"TOTP_seed","t":"OTP","k":"concealed","v":"JBSWY3DPEHPK3PXP"},{"n":"reserved","t":"Password","k":"concealed","v":"extra"},{"n":"empty","t":"","k":"string","v":""}]}],"passwordHistory":[{"value":"prior-synthetic","time":1700000000}]}}"#;
const WINDOWS: &str = r#"{"hmac":"synthetic","category":"001","overview":{"title":"Windows Login","URLs":[{"u":"https://win.example"}],"url":"https://win.example"},"details":{"fields":[{"designation":"username","name":"user","type":"T","value":"win-user"},{"designation":"password","name":"pass","type":"P","value":"win-synthetic"}],"sections":[{"title":"Extra","fields":[{"n":"code","t":"Code","k":"concealed","v":"hidden"}]}],"notesPlain":"Windows note"}}"#;

#[test]
fn onepassword_standard_windows_and_secure_notes_parse_real_json_line_schema() {
    let text = format!("\u{feff}***aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee***\r\n{STANDARD}\r\n{WINDOWS}\n{{\"typeName\":\"securenotes.SecureNote\",\"title\":\"Note\",\"secureContents\":{{\"notesPlain\":\"note\"}}}}\n{{\"trashed\":true}}\n");
    let rows = parse_1pif(&text).unwrap();
    assert_eq!(rows.len(), 3);
    let row = &rows[0];
    assert_eq!(row.username, " demo ");
    assert_eq!(row.password, " synthetic ");
    assert_eq!(row.notes, "first\nsecond");
    assert_eq!(row.url, "https://one.example");
    assert_eq!(row.totp.as_deref(), Some("JBSWY3DPEHPK3PXP"));
    let pin = &row.custom_fields[0];
    assert_eq!(pin.name, "1Password Admin: PIN");
    assert!(pin.protected);
    assert_eq!(pin.value, "1234");
    assert_eq!(row.custom_fields[1].name, "1Password Admin: PIN (2)");
    assert!(!row.custom_fields[1].protected);
    assert_eq!(row.custom_fields[2].value, "extra");
    let history = row
        .custom_fields
        .iter()
        .find(|f| f.name == "1Password Additional Data")
        .unwrap();
    assert!(history.protected && history.value.contains("prior-synthetic"));
    assert_eq!(rows[1].username, "win-user");
    assert_eq!(rows[1].password, "win-synthetic");
    assert_eq!(rows[1].url, "https://win.example");
    assert!(rows[1].custom_fields[0].protected);
    assert_eq!(rows[2].notes, "note");
}

#[test]
fn onepassword_invalid_mixed_records_fail_without_data_or_partial_results() {
    for bad in [
        "not-json secret-sentinel",
        "***Type:webforms.WebForm",
        "{}",
        "[]",
        r#"{"typeName":"webforms.WebForm","title":"secret-sentinel","secureContents":{"fields":{}}}"#,
        r#"{"typeName":"webforms.WebForm","title":"secret-sentinel","secureContents":{"fields":[{"name":"PIN","value":"secret-sentinel","k":true}]}}"#,
        r#"{"typeName":"webforms.WebForm","title":"secret-sentinel","secureContents":{"password":42}}"#,
        r#"{"typeName":"system.folder","title":"secret-sentinel"}"#,
        r#"{"typeName":"webforms.WebForm","title":"secret-sentinel","folderUuid":"f","secureContents":{}}"#,
        r#"{"typeName":"webforms.WebForm","title":"secret-sentinel","secureContents":{"attachments":[{"name":"secret-sentinel"}]}}"#,
    ] {
        let error = parse_1pif(&format!("{STANDARD}\n{bad}")).err().unwrap();
        assert!(error.contains("第 2 行"));
        assert!(!error.contains("secret-sentinel"));
    }
    assert!(parse_1pif("").is_err());
    assert!(parse_1pif("***aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee***").is_err());
    assert!(parse_1pif(&" ".repeat(8 * 1024 * 1024 + 1)).is_err());
}

#[test]
fn onepassword_complex_identity_data_and_guarded_values_are_preserved() {
    let text = r#"{"typeName":"identities.Identity","title":"Identity","secureContents":{"firstname":"Demo","sections":[{"fields":[{"n":"address","t":"Address","v":{"city":"测试"},"a":{"guarded":"yes"}},{"n":"date","t":"Date","k":"date","v":1700000000}]}]}}"#;
    let rows = parse_1pif(text).unwrap();
    assert!(rows[0].custom_fields[0].protected);
    assert_eq!(rows[0].custom_fields[0].value, r#"{"city":"测试"}"#);
    assert_eq!(rows[0].custom_fields[1].value, "1700000000");
    assert!(rows[0].custom_fields[2].protected);
    assert!(rows[0].custom_fields[2].value.contains("Demo"));
}

#[test]
fn onepassword_concealed_username_stays_hidden_and_duplicate_labels_stay_unique() {
    let fields = vec![
        serde_json::json!({"n":"username", "t":"Login", "v":"hidden-name", "k":"concealed"}),
        serde_json::json!({"n":"x", "t":"PIN", "v":"a"}),
        serde_json::json!({"n":"x", "t":"PIN (2)", "v":"b"}),
        serde_json::json!({"n":"x", "t":"PIN", "v":"c"}),
    ];
    let text = serde_json::json!({"typeName":"webforms.WebForm", "title":"Test", "secureContents":{"sections":[{"fields":fields}]}}).to_string();
    let rows = parse_1pif(&text).unwrap();
    assert!(rows[0].username.is_empty());
    assert!(rows[0].custom_fields[0].protected);
    assert_eq!(rows[0].custom_fields[0].value, "hidden-name");
    let names: std::collections::HashSet<_> =
        rows[0].custom_fields.iter().map(|f| &f.name).collect();
    assert_eq!(names.len(), 5);
}

#[test]
fn onepassword_rows_cross_serde_entry_input_and_kdbx_reopen_without_exposing_secrets() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("onepassword.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "master-synthetic", "Aes", "Aes256", "None", None)
        .unwrap();
    let rows = parse_1pif(&format!("{STANDARD}\n{WINDOWS}")).unwrap();
    let inputs: Vec<EntryInput> = rows
        .iter()
        .map(|row| {
            // Exercise camelCase protection through the IPC DTO contract, not a
            // manually copied flag alone. Frontend mapping is covered separately.
            let mut json = serde_json::to_value(row).unwrap();
            json.as_object_mut()
                .unwrap()
                .insert("groupUuid".into(), ROOT_GROUP_UUID.into());
            serde_json::from_value(json).unwrap()
        })
        .collect();
    let state = session.add_entries(&inputs).unwrap();
    assert_eq!(state.root.entries.len(), 2);
    let uuid = state.root.entries[0].uuid.clone();
    for field in &state.root.entries[0].custom_fields {
        if field.protected {
            assert!(field.value.is_empty());
        }
    }
    assert_eq!(session.get_entry_password(&uuid).unwrap(), " synthetic ");
    session.save().unwrap();
    session.close();
    session.open(&path, "master-synthetic", None).unwrap();
    let state = session.snapshot().unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    let pin = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "1Password Admin: PIN")
        .unwrap();
    assert!(pin.protected && pin.value.is_empty());
    assert_eq!(
        session
            .get_custom_field_value(&uuid, &pin.name)
            .unwrap()
            .as_deref(),
        Some("1234")
    );
    assert_eq!(
        session.get_entry_totp(&uuid).unwrap().as_deref(),
        Some("JBSWY3DPEHPK3PXP")
    );
    assert_eq!(entry.url, "https://one.example");
    // The type is the same DTO used by normal imported writes.
    let _: &CustomField = pin;
}

fn website_field<'a>(
    row: &'a super::ImportRow,
    ordinal: usize,
    suffix: &str,
) -> &'a super::ImportCustomField {
    let name = format!("1Password Website {ordinal} {suffix}");
    row.custom_fields
        .iter()
        .find(|field| field.name == name)
        .unwrap()
}

#[test]
fn onepassword_windows_websites_keep_source_order_labels_metadata_and_primary() {
    use serde_json::json;
    let websites = json!([
        {"u":"https://synthetic-duplicate.example", "label":"duplicate", "futureMode":{"scope":"unknown"}},
        {"u":"https://synthetic-duplicate.example", "label":"duplicate"},
        {"u":"", "label":null},
        {"u":" raw synthetic URL \t", "label":" raw label \t", "l":"unknown legacy label"}
    ]);
    let source = json!({
        "overview":{"title":"Synthetic Windows", "url":"https://synthetic-primary.example", "URLs":websites},
        "details":{"URLs":[{"url":"https://synthetic-details.example", "label":"details", "id":"source-identity"}]},
        "URLs":[{"url":"https://synthetic-top.example", "label":"top"}]
    });
    let rows = parse_1pif(&source.to_string()).unwrap();
    let row = &rows[0];
    assert_eq!(row.url, "https://synthetic-primary.example");
    assert_eq!(row.custom_fields.len(), 7 * 4 + 1);
    for (index, website) in source["overview"]["URLs"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let ordinal = index + 1;
        assert_eq!(
            website_field(row, ordinal, "URL").value,
            website["u"].as_str().unwrap()
        );
        assert_eq!(
            website_field(row, ordinal, "Label").value,
            website["label"].as_str().unwrap_or("")
        );
        assert_eq!(
            website_field(row, ordinal, "Source").value,
            format!("overview.URLs[{index}]")
        );
        let metadata: serde_json::Value =
            serde_json::from_str(&website_field(row, ordinal, "Metadata").value).unwrap();
        assert_eq!(&metadata, website);
    }
    assert_eq!(website_field(row, 5, "Source").value, "overview.url");
    assert_eq!(website_field(row, 6, "Source").value, "details.URLs[0]");
    assert_eq!(website_field(row, 7, "Source").value, "URLs[0]");
    assert!(row.custom_fields.iter().all(|field| field.protected));
}

#[test]
fn onepassword_standard_website_occurrences_preserve_empty_and_raw_values() {
    use serde_json::json;
    for primary in [None, Some(""), Some("https://synthetic-explicit.example")] {
        let mut source = json!({
            "typeName":"webforms.WebForm", "title":"Synthetic Standard",
            "secureContents":{"URLs":[
                {"url":"", "label":"empty"},
                {"url":"https://synthetic-fallback.example", "label":"same"},
                {"url":"https://synthetic-fallback.example", "label":"same"},
                {"url":" raw URL \t", "label":" raw label \t"}
            ]}
        });
        if let Some(primary) = primary {
            source["location"] = json!(primary);
        }
        let rows = parse_1pif(&source.to_string()).unwrap();
        let row = &rows[0];
        assert_eq!(
            row.url,
            primary
                .filter(|value| !value.is_empty())
                .unwrap_or("https://synthetic-fallback.example")
        );
        let offset = usize::from(primary.is_some());
        assert_eq!(row.custom_fields.len(), (4 + offset) * 4 + 1);
        for (index, website) in source["secureContents"]["URLs"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            assert_eq!(
                website_field(row, index + offset + 1, "URL").value,
                website["url"].as_str().unwrap()
            );
            assert_eq!(
                website_field(row, index + offset + 1, "Source").value,
                format!("secureContents.URLs[{index}]")
            );
        }
    }
    let rows = parse_1pif(r#"{"overview":{"title":"Empty Windows"},"details":{"URLs":[{"url":"https://synthetic-details.example"}]}}"#).unwrap();
    assert_eq!(rows[0].url, "https://synthetic-details.example");
    assert_eq!(
        website_field(&rows[0], 1, "Source").value,
        "details.URLs[0]"
    );
}

#[test]
fn onepassword_source_labels_and_collisions_never_become_managed_rules() {
    let source = serde_json::json!({
        "typeName":"webforms.WebForm", "title":"Collision",
        "secureContents":{
            "URLs":[{"url":"literal {PASSWORD}", "label":"SecPivot.WebsiteRules", "scope":"never"}],
            "sections":[{"fields":[{"n":"source", "t":"Website 1 URL", "v":"synthetic-existing", "k":"concealed"}]}]
        }
    });
    let rows = parse_1pif(&source.to_string()).unwrap();
    let row = &rows[0];
    assert_eq!(website_field(row, 1, "URL").value, "synthetic-existing");
    assert_eq!(
        row.custom_fields
            .iter()
            .find(|field| field.name == "1Password Website 1 URL (2)")
            .unwrap()
            .value,
        "literal {PASSWORD}"
    );
    assert_eq!(
        website_field(row, 1, "Label").value,
        "SecPivot.WebsiteRules"
    );
    assert!(row
        .custom_fields
        .iter()
        .all(|field| field.name != "SecPivot.WebsiteRules"));
    let names: std::collections::HashSet<_> =
        row.custom_fields.iter().map(|field| &field.name).collect();
    assert_eq!(names.len(), row.custom_fields.len());
    assert!(row.custom_fields.iter().all(|field| field.protected));
}

#[test]
fn onepassword_malformed_duplicate_key_and_website_limits_refuse_whole_input() {
    use serde_json::json;
    for descriptor in [
        json!(null),
        json!("synthetic-secret-sentinel"),
        json!({"url":false}),
        json!({"url":"synthetic-secret-sentinel", "label":7}),
    ] {
        let bad = json!({"typeName":"webforms.WebForm", "title":"synthetic-secret-sentinel", "secureContents":{"URLs":[descriptor]}});
        let error = parse_1pif(&format!("{STANDARD}\n{bad}")).err().unwrap();
        assert!(error.contains("第 2 行"));
        assert!(!error.contains("synthetic-secret-sentinel"));
    }
    for bad in [
        r#"{"typeName":"webforms.WebForm","title":"synthetic-secret-sentinel","secureContents":{"URLs":[{"url":"a","url":"b"}]}}"#,
        r#"{"typeName":"webforms.WebForm","title":"synthetic-secret-sentinel","secureContents":{},"secureContents":{}}"#,
        r#"{"overview":{"title":"synthetic-secret-sentinel","URLs":[{"u":false}]},"details":{}}"#,
        r#"{"overview":{"title":"synthetic-secret-sentinel","URLs":[{"u":"x","label":[]}]},"details":{}}"#,
    ] {
        let error = parse_1pif(&format!("{STANDARD}\n{bad}")).err().unwrap();
        assert!(error.contains("第 2 行"));
        assert!(!error.contains("synthetic-secret-sentinel"));
    }
    for count in [128, 129] {
        let websites: Vec<_> = (0..count)
            .map(|_| json!({"url":"https://synthetic-limit.example", "label":"same"}))
            .collect();
        let source = json!({"typeName":"webforms.WebForm", "title":"Limit", "secureContents":{"URLs":websites}});
        let result = parse_1pif(&source.to_string());
        if count == 128 {
            assert_eq!(result.unwrap()[0].custom_fields.len(), 128 * 4 + 1);
        } else {
            assert!(result.is_err());
        }
    }
}

#[test]
fn onepassword_website_identity_survives_masked_snapshot_and_encrypted_reopen() {
    let source = serde_json::json!({
        "typeName":"webforms.WebForm", "title":"Synthetic Websites", "location":"https://synthetic-primary.example",
        "secureContents":{"URLs":[
            {"url":"https://synthetic-hidden.example", "label":"synthetic-hidden-label", "id":"synthetic-source-id", "futureMode":"unknown"},
            {"url":"https://synthetic-hidden.example", "label":"synthetic-hidden-label"}
        ], "passwordHistory":[{"value":"synthetic-old-only-password", "time":1700000000}]}
    });
    let rows = parse_1pif(&source.to_string()).unwrap();
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("synthetic-websites.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let mut value = serde_json::to_value(&rows[0]).unwrap();
    value
        .as_object_mut()
        .unwrap()
        .insert("groupUuid".into(), ROOT_GROUP_UUID.into());
    let input: EntryInput = serde_json::from_value(value).unwrap();
    let state = session.add_entries(&[input]).unwrap();
    let id = state.root.entries[0].uuid.clone();
    let wire = serde_json::to_string(&state).unwrap();
    for hidden in [
        "synthetic-hidden.example",
        "synthetic-hidden-label",
        "synthetic-source-id",
        "synthetic-old-only-password",
    ] {
        assert!(!wire.contains(hidden));
    }
    assert!(state.root.entries[0]
        .custom_fields
        .iter()
        .all(|field| field.protected && field.value.is_empty()));
    assert!(session.get_entry_website_rules(&id).unwrap().is_none());
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    for (index, website) in source["secureContents"]["URLs"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let ordinal = index + 2;
        assert_eq!(
            session
                .get_custom_field_value(&id, &format!("1Password Website {ordinal} URL"))
                .unwrap()
                .as_deref(),
            website["url"].as_str()
        );
        let metadata = session
            .get_custom_field_value(&id, &format!("1Password Website {ordinal} Metadata"))
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&metadata).unwrap(),
            *website
        );
    }
    assert_eq!(
        session.snapshot().unwrap().root.entries[0].url,
        "https://synthetic-primary.example"
    );
    assert!(session.get_entry_website_rules(&id).unwrap().is_none());
}

#[test]
fn onepassword_complete_source_records_retain_raw_json_and_unknown_attributes() {
    const RAW: &str = r#"{ "typeName" : "webforms.WebForm", "title":"Synthetic raw", "uuid":"synthetic-source-id", "createdAt":1.700e9, "future": { "secret":"synthetic-unknown-secret", "escape":"\u4e2d", "nullable":null }, "secureContents":{"password":" synthetic ","notesPlain":"first\r\nsecond","fields":[{"name":"extra","value":"synthetic-value","futureType":{"kind":7}}]} }"#;
    let text = format!("\u{feff}***aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee***\r\n  {RAW}\t\r\n\r\n{WINDOWS}\r\n{{\"trashed\":true,\"future\":\"synthetic-discarded\"}}\r\n");
    let rows = parse_1pif(&text).unwrap();
    assert_eq!(rows.len(), 2);
    let source = rows[0].custom_fields.last().unwrap();
    assert_eq!(source.name, "1Password Source Item");
    assert!(source.protected);
    assert_eq!(source.value, RAW);
    let parsed: serde_json::Value = serde_json::from_str(&source.value).unwrap();
    assert_eq!(parsed["future"]["secret"], "synthetic-unknown-secret");
    assert_eq!(parsed["future"]["escape"], "中");
    assert_eq!(
        parsed["secureContents"]["fields"][0]["futureType"]["kind"],
        7
    );
    assert_eq!(rows[0].password, " synthetic ");
    assert_eq!(rows[0].notes, "first\nsecond");
    let windows = rows[1].custom_fields.last().unwrap();
    assert_eq!(windows.name, "1Password Source Item");
    assert!(windows.protected);
    assert_eq!(windows.value, WINDOWS);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&windows.value).unwrap()["hmac"],
        "synthetic"
    );
    assert!(rows
        .iter()
        .flat_map(|row| &row.custom_fields)
        .all(|field| !field.value.contains("synthetic-discarded")));
}

#[test]
fn onepassword_complete_source_archive_preserves_existing_field_name_ownership() {
    let source = serde_json::json!({
        "typeName":"webforms.WebForm", "title":"Synthetic source collision",
        "secureContents":{"fields":[
            {"name":"Source Item", "value":"synthetic-first"},
            {"name":"Source Item (2)", "value":"synthetic-second"}
        ], "URLs":[{"url":"literal {PASSWORD}", "label":"SecPivot.WebsiteRules"}]},
        "future":{"rule":"never", "history":[{"password":"synthetic-old-only"}]}
    });
    let raw = source.to_string();
    let rows = parse_1pif(&raw).unwrap();
    let row = &rows[0];
    assert_eq!(row.custom_fields[0].name, "1Password Source Item");
    assert_eq!(row.custom_fields[0].value, "synthetic-first");
    assert_eq!(row.custom_fields[1].name, "1Password Source Item (2)");
    assert_eq!(row.custom_fields[1].value, "synthetic-second");
    let archive = row.custom_fields.last().unwrap();
    assert_eq!(archive.name, "1Password Source Item (3)");
    assert!(archive.protected);
    assert_eq!(archive.value, raw);
    let unique: std::collections::HashSet<_> =
        row.custom_fields.iter().map(|field| &field.name).collect();
    assert_eq!(unique.len(), row.custom_fields.len());
    assert_eq!(website_field(row, 1, "URL").value, "literal {PASSWORD}");
    assert_eq!(row.url, "literal {PASSWORD}");
    assert!(row
        .custom_fields
        .iter()
        .all(|field| field.name != "SecPivot.WebsiteRules"));
}

#[test]
fn onepassword_complete_raw_archive_is_masked_and_survives_encrypted_reopen() {
    const RAW: &str = r#"{ "overview":{"title":"Synthetic complete archive"},"details":{},"unknown":{"secret":"synthetic-unmapped-secret","number":1.2300e2,"text":"\u4e2d"},"category":"future", "history":[{"password":"synthetic-old-only"}] }"#;
    let rows = parse_1pif(RAW).unwrap();
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("synthetic-source-archive.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let mut payload = serde_json::to_value(&rows[0]).unwrap();
    payload
        .as_object_mut()
        .unwrap()
        .insert("groupUuid".into(), ROOT_GROUP_UUID.into());
    let input: EntryInput = serde_json::from_value(payload).unwrap();
    let state = session.add_entries(&[input]).unwrap();
    let id = state.root.entries[0].uuid.clone();
    let archive = state.root.entries[0]
        .custom_fields
        .iter()
        .find(|field| field.name == "1Password Source Item")
        .unwrap();
    assert!(archive.protected && archive.value.is_empty());
    let wire = serde_json::to_string(&state).unwrap();
    for secret in ["synthetic-unmapped-secret", "synthetic-old-only", "unknown"] {
        assert!(!wire.contains(secret));
    }
    assert_eq!(
        session
            .get_custom_field_value(&id, "1Password Source Item")
            .unwrap()
            .as_deref(),
        Some(RAW)
    );
    assert!(session.get_entry_website_rules(&id).unwrap().is_none());
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    assert_eq!(
        session
            .get_custom_field_value(&id, "1Password Source Item")
            .unwrap()
            .as_deref(),
        Some(RAW)
    );
    let reopened = session.snapshot().unwrap();
    let entry = reopened
        .root
        .entries
        .iter()
        .find(|entry| entry.uuid == id)
        .unwrap();
    assert!(entry
        .custom_fields
        .iter()
        .all(|field| field.protected && field.value.is_empty()));
    assert!(session.get_entry_history(&id).unwrap().is_empty());
    assert!(session.get_entry_website_rules(&id).unwrap().is_none());
}

#[test]
fn onepassword_standard_numeric_favorite_preserves_zero_nonzero_and_source_identity() {
    for (index, expected) in [
        ("0", false),
        ("-0.0", false),
        ("1", true),
        ("-2", true),
        ("0.25", true),
        ("18446744073709551615", true),
    ] {
        let raw = format!(
            r#"{{"typeName":"webforms.WebForm","title":"Favorite","openContents":{{"faveIndex":{index},"sourceOnly":"synthetic-favorite-source"}},"secureContents":{{"password":"synthetic-favorite-password"}}}}"#
        );
        let rows = parse_1pif(&raw).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].favorite, Some(expected));
        assert_eq!(rows[0].password, "synthetic-favorite-password");
        let archive = rows[0]
            .custom_fields
            .iter()
            .find(|field| field.name == "1Password Source Item")
            .unwrap();
        assert!(archive.protected);
        assert_eq!(archive.value, raw);
        assert_eq!(rows[0].custom_fields.len(), 1);
    }
}

#[test]
fn onepassword_optional_favorite_and_opvault_schema_do_not_infer_managed_flags() {
    for contents in [
        None,
        Some(serde_json::json!(null)),
        Some(serde_json::json!({})),
        Some(serde_json::json!({"faveIndex":null})),
    ] {
        let mut source: serde_json::Value = serde_json::from_str(STANDARD).unwrap();
        if let Some(contents) = contents {
            source["openContents"] = contents;
        }
        let raw = source.to_string();
        let rows = parse_1pif(&raw).unwrap();
        assert_eq!(rows[0].favorite, None);
        assert_eq!(rows[0].password, " synthetic ");
        assert_eq!(
            rows[0]
                .custom_fields
                .iter()
                .find(|field| field.name == "1Password Source Item")
                .unwrap()
                .value,
            raw
        );
    }
    for contents in [
        serde_json::json!({"faveIndex":4}),
        serde_json::json!("source-only-unknown-opvault-value"),
    ] {
        let mut source: serde_json::Value = serde_json::from_str(WINDOWS).unwrap();
        source["openContents"] = contents;
        let raw = source.to_string();
        let rows = parse_1pif(&raw).unwrap();
        assert_eq!(rows[0].favorite, None);
        assert_eq!(rows[0].password, "win-synthetic");
        assert_eq!(
            rows[0]
                .custom_fields
                .iter()
                .find(|field| field.name == "1Password Source Item")
                .unwrap()
                .value,
            raw
        );
    }
}

#[test]
fn onepassword_malformed_favorite_refuses_all_rows_without_leaking_source_values() {
    for contents in [
        serde_json::json!(false),
        serde_json::json!([]),
        serde_json::json!("synthetic-favorite-secret"),
        serde_json::json!({"faveIndex":true}),
        serde_json::json!({"faveIndex":"synthetic-favorite-secret"}),
        serde_json::json!({"faveIndex":[]}),
        serde_json::json!({"faveIndex":{}}),
    ] {
        let mut source: serde_json::Value = serde_json::from_str(STANDARD).unwrap();
        source["title"] = "synthetic-favorite-secret".into();
        source["openContents"] = contents;
        let error = parse_1pif(&format!("{STANDARD}\n{source}")).err().unwrap();
        assert!(error.contains("第 2 行"));
        assert!(!error.contains("synthetic-favorite-secret"));
        assert!(!error.contains("synthetic"));
    }
    let duplicate = r#"{"typeName":"webforms.WebForm","title":"synthetic-favorite-secret","openContents":{"faveIndex":0,"faveIndex":1},"secureContents":{}}"#;
    let error = parse_1pif(&format!("{STANDARD}\n{duplicate}"))
        .err()
        .unwrap();
    assert!(error.contains("第 2 行"));
    assert!(!error.contains("synthetic-favorite-secret"));
}
