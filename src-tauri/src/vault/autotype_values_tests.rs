//! Synthetic entries and disposable KDBX only; no native replay or clipboard.
use super::autotype_matching_tests::fixture;
use super::*;
use crate::config::AutoTypeMatchingSettings;
use crate::platform::autotype::{
    parse_sequence, picking, AutotypeContext, AutotypeError, AutotypeToken,
};
use keepass::db::{AutoType, AutoTypeAssociation, EntryId};

fn password_reference_target(session: &mut VaultSession) -> EntryId {
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    let mut entry = session.require_db_mut().unwrap().entry_mut(target).unwrap();
    entry.set_unprotected(FIELD_TITLE, "Synthetic reference target");
    entry.set_unprotected(FIELD_USERNAME, "synthetic-reference-user");
    entry.set_protected(FIELD_PASSWORD, "synthetic-reference-password");
    target
}

#[test]
fn password_reference_flag_records_only_successful_direct_password_resolver_use() {
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    let uuid = id.to_string();
    let password = format!("{{REF:P@I:{}}}", target.uuid().simple());
    let username = format!("{{REF:U@I:{}}}", target.uuid().simple());
    for sequence in [
        &password,
        &password.to_ascii_lowercase(),
        &format!("{password}|{password}"),
    ] {
        let prepared = session.compile_entry_autotype(&uuid, sequence).unwrap();
        assert!(prepared.1.password_reference_used);
        assert!(text(&prepared).contains("synthetic-reference-password"));
    }
    for sequence in [
        &username,
        "{PASSWORD}",
        "{USERNAME}",
        "{TITLE}",
        "{URL}",
        "{NOTES}",
    ] {
        assert!(
            !session
                .compile_entry_autotype(&uuid, sequence)
                .unwrap()
                .1
                .password_reference_used
        );
    }
    for sequence in [
        "{REF:P@I:ffffffffffffffffffffffffffffffff}",
        "{REF:P@I:invalid}",
    ] {
        assert!(session.compile_entry_autotype(&uuid, sequence).is_err());
    }
}

#[test]
fn clearfield_native_entry_custom_reference_transform_and_comment_values_remain_terminal() {
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(target)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "{CLEARFIELD}^+%~(){}");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected("PIN", "{CLEARFIELD}^+%~(){}");
    let reference = format!("{{REF:P@I:{}}}", target.uuid().simple());
    for source in [
        "{S:PIN}".to_owned(),
        reference,
        "{T-CONV:/%7BCLEARFIELD%7D/uri-dec/}".to_owned(),
    ] {
        let prepared = session
            .compile_entry_autotype(&id.to_string(), &source)
            .unwrap();
        let expected = if source.starts_with("{T-CONV") {
            "{CLEARFIELD}"
        } else {
            "{CLEARFIELD}^+%~(){}"
        };
        assert_eq!(
            parse_sequence(&prepared.0, &prepared.1).unwrap(),
            vec![AutotypeToken::Text(expected.into())]
        );
    }
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{C:{CLEARFIELD}}literal")
        .unwrap();
    assert_eq!(
        parse_sequence(&prepared.0, &prepared.1).unwrap(),
        vec![AutotypeToken::Text("literal".into())]
    );
    session.close();
}

#[test]
fn clearfield_hotp_rejects_whole_plan_before_consumption_and_finalizes_valid_canonical_plan_once() {
    use crate::platform::autotype::{modifiers::ModifierState, SpecialKey};
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save().unwrap();
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    for source in [
        "{HMACOTP}{CLEARFIELD 1}".to_owned(),
        "{HMACOTP}".to_owned() + &"{CLEARFIELD}".repeat(257),
        "{HMACOTP}".to_owned() + &"(".repeat(64) + "{CLEARFIELD}" + &")".repeat(64),
    ] {
        assert!(session
            .compile_entry_autotype(&id.to_string(), &source)
            .and_then(|prepared| session.finalize_autotype_sequence(&id.to_string(), prepared))
            .is_err());
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.revision, revision);
        assert_eq!(session.require_db().unwrap(), &before);
    }
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{CLEARFIELD}{HMACOTP}")
        .unwrap();
    assert_eq!(counter(&session, id), "0");
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert_eq!(counter(&session, id), "1");
    assert_eq!(state.unwrap().revision, revision + 1);
    assert_eq!(
        parse_sequence(&finalized.0, &finalized.1).unwrap(),
        vec![
            AutotypeToken::Key(SpecialKey::Home),
            AutotypeToken::Modifiers(ModifierState::SHIFT),
            AutotypeToken::Key(SpecialKey::End),
            AutotypeToken::Modifiers(ModifierState::NONE),
            AutotypeToken::Key(SpecialKey::Backspace),
            AutotypeToken::Delay(50),
            AutotypeToken::Text("755224".into()),
        ]
    );
    session.close();
}

#[test]
fn password_reference_flag_excludes_comments_escaped_braces_and_terminal_values() {
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    let reference = format!("{{REF:P@I:{}}}", target.uuid().simple());
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected("Literal Reference", reference.clone());
        entry.set_unprotected(FIELD_TITLE, reference.clone());
    }
    for sequence in [
        format!("{{C:{reference}}}ordinary"),
        format!("{{{reference}}}"),
        "{S:Literal Reference}".into(),
        "{TITLE}".into(),
    ] {
        let prepared = session
            .compile_entry_autotype(&id.to_string(), &sequence)
            .unwrap();
        assert!(!prepared.1.password_reference_used);
    }
    let expected = session.require_db().unwrap().clone();
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{S:Literal Reference}")
        .unwrap();
    assert!(text(&prepared) == reference);
    drop(prepared);
    assert!(session.require_db().unwrap() == &expected);
}

#[test]
fn password_reference_chains_and_standard_fast_paths_keep_the_actual_password_flag() {
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    let reference = format!("{{REF:P@I:{}}}", target.uuid().simple());
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected(FIELD_PASSWORD, reference.clone());
        entry.set_unprotected(FIELD_USERNAME, reference);
    }
    for sequence in [
        "{PASSWORD}",
        "{PASSWORD}{ENTER}",
        "{USERNAME}",
        "{USERNAME}{ENTER}",
        "{USERNAME}{TAB}{PASSWORD}{ENTER}",
    ] {
        let prepared = session
            .prepare_manual_autotype(&id.to_string(), Some(sequence))
            .unwrap();
        assert!(prepared.1.password_reference_used);
    }
    assert!(session.get_entry_password(&id.to_string()).unwrap() == "synthetic-reference-password");
    assert!(session.get_entry_username(&id.to_string()).unwrap() == "synthetic-reference-password");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(target)
        .unwrap()
        .set_protected(
            FIELD_PASSWORD,
            format!("{{REF:P@I:{}}}", id.uuid().simple()),
        );
    assert!(session.prepare_password_autotype(&id.to_string()).is_err());
}

#[test]
fn password_reference_transform_and_character_picker_sources_use_the_same_resolver() {
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    let reference = format!("{{REF:P@I:{}}}", target.uuid().simple());
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, reference.clone());
    for sequence in [
        format!("{{T-CONV:/{reference}/base64/}}"),
        "{PICKCHARS:Password:count=2}".into(),
    ] {
        let prepared = session
            .compile_entry_autotype(&id.to_string(), &sequence)
            .unwrap();
        assert!(prepared.1.password_reference_used);
    }
}

#[cfg(desktop)]
#[test]
fn password_reference_hotp_finalization_keeps_flag_and_consumes_once_before_later_drop() {
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    seeds(&mut session, id);
    let sequence = format!(
        "{{REF:P@I:{}}}{{HMACOTP}}{{HMACOTP}}",
        target.uuid().simple()
    );
    let prepared = session
        .compile_entry_autotype(&id.to_string(), &sequence)
        .unwrap();
    assert!(prepared.1.password_reference_used);
    assert!(counter(&session, id) == "0");
    let (prepared, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(prepared.1.password_reference_used && state.is_some());
    assert!(counter(&session, id) == "1");
    drop(prepared);
    assert!(counter(&session, id) == "1");
}

#[test]
#[ignore = "requires a new synthetic password-reference oracle directory"]
fn password_reference_emit_official_comparison_artifacts() {
    let root = std::path::PathBuf::from(
        std::env::var("SECPIVOT_PASSWORD_REFERENCE_EVIDENCE_DIR").unwrap(),
    );
    std::fs::create_dir(&root).unwrap();
    let (_dir, mut session, id) = fixture();
    let target = password_reference_target(&mut session);
    let source = zeroize::Zeroizing::new(session.export_xml_content().unwrap());
    std::fs::write(root.join("source.xml"), source.as_bytes()).unwrap();
    let mut cases = Vec::new();
    for field in ["P", "U", "T", "I"] {
        let sequence = format!("{{REF:{field}@I:{}}}", target.uuid().simple());
        let prepared = session
            .compile_entry_autotype(&id.to_string(), &sequence)
            .unwrap();
        cases.push(serde_json::json!({"name":field,"sequence":sequence,"nativeValid":true,"passwordReferenceUsed":prepared.1.password_reference_used,"nativeText":text(&prepared)}));
    }
    let sequence = "{REF:P@I:ffffffffffffffffffffffffffffffff}";
    assert!(session
        .compile_entry_autotype(&id.to_string(), sequence)
        .is_err());
    cases.push(serde_json::json!({"name":"missing","sequence":sequence,"nativeValid":false,"passwordReferenceUsed":false,"nativeText":""}));
    std::fs::write(
        root.join("cases.json"),
        serde_json::to_vec_pretty(&cases).unwrap(),
    )
    .unwrap();
}

fn text(prepared: &(String, AutotypeContext)) -> String {
    let tokens = parse_sequence(&prepared.0, &prepared.1).unwrap();
    tokens
        .iter()
        .map(|token| match token {
            AutotypeToken::Text(value) => value.as_str(),
            _ => panic!("literal projection expected"),
        })
        .collect()
}

fn seeds(session: &mut VaultSession, id: EntryId) {
    let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
    entry.set_unprotected("HmacOtp-Secret", "12345678901234567890");
    entry.set_protected("HmacOtp-Counter", "0");
    entry.set_protected("TimeOtp-Secret", "12345678901234567890");
    entry.set_unprotected("TimeOtp-Length", "8");
    entry.history = Some(keepass::db::History::from_entries(vec![(*entry).clone()]));
    session.mark_dirty();
}

#[test]
fn entry_repetition_validation_refuses_before_deferred_hotp_counter_mutation() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    for sequence in [
        "{HMACOTP}{TAB 4097}".to_owned(),
        "{HMACOTP}{TAB -1}".to_owned(),
        "{HMACOTP}".to_owned() + &"{TAB 4096}".repeat(4) + "{ENTER}",
    ] {
        assert!(session
            .compile_entry_autotype(&id.to_string(), &sequence)
            .is_err());
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.revision, revision);
        assert_eq!(session.require_db().unwrap(), &before);
    }
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{HMACOTP}{TAB 2}")
        .unwrap();
    assert_eq!(counter(&session, id), "0");
    let (prepared, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(state.is_some());
    let tokens = parse_sequence(&prepared.0, &prepared.1).unwrap();
    assert_eq!(
        tokens
            .iter()
            .filter(|t| matches!(t, AutotypeToken::Key(_)))
            .count(),
        2
    );
    assert_eq!(counter(&session, id), "1");
}

fn counter(session: &VaultSession, id: EntryId) -> String {
    session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .get("HmacOtp-Counter")
        .unwrap()
        .into()
}

#[test]
fn entry_values_official_fields_uuid_and_all_group_paths_are_native_literal_projections() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/autotype-values-official.json"
    ))
    .unwrap();
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected(FIELD_TITLE, "Synthetic title");
        entry.set_unprotected(FIELD_USERNAME, "synthetic-user");
        entry.set_protected(FIELD_PASSWORD, "synthetic-pass");
        entry.set_unprotected(FIELD_URL, "");
        entry.set_unprotected(FIELD_NOTES, "");
        entry.set_protected("Custom Field", "synthetic-custom");
    }
    for (name, expected) in oracle["fields"].as_object().unwrap() {
        if name == "S:missing" {
            assert!(session
                .compile_entry_autotype(&id.to_string(), "{S:missing}")
                .is_err());
            assert_eq!(expected, "{S:missing}"); // deliberate strict difference
            continue;
        }
        assert_eq!(
            text(
                &session
                    .compile_entry_autotype(&id.to_string(), &format!("{{{name}}}"))
                    .unwrap()
            ),
            expected.as_str().unwrap()
        );
    }
    let expected = id.uuid().simple().to_string().to_uppercase();
    assert_eq!(
        text(
            &session
                .compile_entry_autotype(&id.to_string(), "{UUID}")
                .unwrap()
        ),
        expected
    );
    assert_eq!(
        uuid::Uuid::from_bytes(core::array::from_fn(|i| i as u8))
            .simple()
            .to_string()
            .to_uppercase(),
        oracle["uuid"]
    );
    let root = session.require_db().unwrap().root().id();
    session.require_db_mut().unwrap().root_mut().name = "Root".into();
    session.require_db_mut().unwrap().root_mut().notes = Some("root note".into());
    let first = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(first)
        .unwrap()
        .name = "First".into();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(first)
        .unwrap()
        .notes = Some("first note".into());
    let second = session
        .require_db_mut()
        .unwrap()
        .group_mut(first)
        .unwrap()
        .add_group()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(second)
        .unwrap()
        .name = "Second.with.dot".into();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(second)
        .unwrap()
        .notes = Some("second note".into());
    for row in oracle["groups"].as_array().unwrap() {
        let parent = [root, first, second][row["depth"].as_u64().unwrap() as usize];
        let entry = session
            .require_db_mut()
            .unwrap()
            .group_mut(parent)
            .unwrap()
            .add_entry()
            .id();
        for (name, expected) in row["values"].as_object().unwrap() {
            assert_eq!(
                text(
                    &session
                        .compile_entry_autotype(&entry.to_string(), &format!("{{{name}}}"))
                        .unwrap()
                ),
                expected.as_str().unwrap()
            );
        }
    }
    session.close();
}

#[test]
fn entry_values_requested_fields_comments_refs_and_linked_values_never_reexecute_macros() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected(FIELD_USERNAME, "{REF:U@I:invalid}");
        entry.set_protected(FIELD_PASSWORD, "{ENTER}{HMACOTP}{S:missing}");
        entry.set_protected("Literal", "{TIMEOTP}{REF:P@I:invalid}");
    }
    let prepared = session
        .compile_entry_autotype(
            &id.to_string(),
            "{PASSWORD}|{s:literal}|{C:{S:missing}}{C:!{HMACOTP}}|{{HMACOTP}}",
        )
        .unwrap();
    assert_eq!(
        text(&prepared),
        "{ENTER}{HMACOTP}{S:missing}|{TIMEOTP}{REF:P@I:invalid}||{HMACOTP}"
    );
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(state.is_none());
    assert_eq!(
        text(&finalized),
        "{ENTER}{HMACOTP}{S:missing}|{TIMEOTP}{REF:P@I:invalid}||{HMACOTP}"
    );
    let reference = format!("{{REF:P@I:{}}}", id.uuid().simple());
    assert_eq!(
        text(
            &session
                .compile_entry_autotype(&id.to_string(), &reference)
                .unwrap()
        ),
        "{ENTER}{HMACOTP}{S:missing}"
    );
    assert!(session
        .compile_entry_autotype(&id.to_string(), "{USERNAME}")
        .is_err());
    for invalid in [
        "{S:missing}",
        "{REF:P@I:invalid}",
        "{UNKNOWN}",
        "{S:Literal",
        "{C:unclosed",
    ] {
        assert!(session
            .compile_entry_autotype(&id.to_string(), invalid)
            .is_err());
    }
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected("literal", "ambiguous");
    assert!(session
        .compile_entry_autotype(&id.to_string(), "{S:Literal}")
        .is_err());
    session.close();
}

#[test]
fn entry_values_timeotp_is_explicit_reused_and_readonly_without_consuming_or_snapshot_mutation() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save().unwrap();
    session.save_failures = 3;
    let before = session.require_db().unwrap().clone();
    let metadata = (session.dirty, session.revision, session.modified_at.clone());
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{TIMEOTP}|{timeotp}")
        .unwrap();
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    let actual = text(&finalized);
    let parts: Vec<_> = actual.split('|').collect();
    assert_eq!(parts[0], parts[1]);
    assert_eq!(parts[0].len(), 8); // HOTP coexists with 6 digits; selected TOTP is 8
    assert!(parts[0].bytes().all(|b| b.is_ascii_digit()));
    assert!(state.is_none());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        metadata
    );
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected("TimeOtp-Secret-Hex", "broken");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .fields
        .remove("TimeOtp-Secret");
    assert!(session
        .compile_entry_autotype(&id.to_string(), "{TIMEOTP}")
        .is_err());
    assert_eq!(counter(&session, id), "0");
    session.close();
}

#[test]
fn entry_values_linked_custom_reads_live_native_target_and_keeps_the_result_terminal() {
    let (_dir, mut session, id) = fixture();
    let bindings = LinkedFieldSet {
        version: 1,
        links: vec![LinkedField {
            name: "Alias".into(),
            target: LinkedFieldTarget::Field {
                name: FIELD_PASSWORD.into(),
            },
        }],
    };
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("Alias", "stale stored alias");
        entry.set_protected(FIELD_LINKED_FIELDS, bindings.as_json().unwrap().as_str());
        entry.set_protected(FIELD_PASSWORD, "live{ENTER}{HMACOTP}");
    }
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{s:alias}")
        .unwrap();
    let (prepared, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert_eq!(text(&prepared), "live{ENTER}{HMACOTP}");
    assert!(state.is_none());
    session.close();
}

#[test]
fn entry_values_native_input_and_terminal_output_bounds_accept_exact_limit_and_refuse_overflow() {
    let (_dir, mut session, id) = fixture();
    let max = 256 * 1024;
    assert!(session
        .compile_entry_autotype(&id.to_string(), &"x".repeat(65536))
        .is_ok());
    assert!(session
        .compile_entry_autotype(&id.to_string(), &"x".repeat(65537))
        .is_err());
    for symbol in ["{", "}", "^", "+", "%", "~", "(", ")"] {
        let literal = symbol.repeat(max / 3) + "x";
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected("Large", &literal);
        let prepared = session
            .compile_entry_autotype(&id.to_string(), "{S:Large}")
            .unwrap();
        assert_eq!(prepared.0.len(), max);
        assert_eq!(text(&prepared), literal);
        for overflow in [literal + "x", symbol.repeat(max / 3 + 1)] {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .set_protected("Large", overflow);
            assert!(session
                .compile_entry_autotype(&id.to_string(), "{S:Large}")
                .is_err());
        }
    }
    let unicode = "{".repeat(max / 3 - 1) + "😀";
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected("Large", &unicode);
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{S:Large}")
        .unwrap();
    assert_eq!(prepared.0.len(), max);
    assert_eq!(text(&prepared), unicode);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected("Large", unicode + "x");
    assert!(session
        .compile_entry_autotype(&id.to_string(), "{S:Large}")
        .is_err());
    assert!(session
        .compile_entry_autotype(&id.to_string(), &"{TAB}".repeat(1024))
        .is_ok());
    assert!(session
        .compile_entry_autotype(&id.to_string(), &"{TAB}".repeat(1025))
        .is_err());
    // Each ^a+b contributes four events. A release plus three Enter keys
    // reaches exactly 65536 events with source length 65535, below input max.
    let event_source = "^a+b".repeat(16_383) + "~~~";
    assert_eq!(event_source.len(), 65_535);
    let prepared = session
        .compile_entry_autotype(&id.to_string(), &event_source)
        .unwrap();
    assert_eq!(
        parse_sequence(&prepared.0, &prepared.1).unwrap().len(),
        65_536
    );
    assert!(session
        .compile_entry_autotype(&id.to_string(), &(event_source + "~"))
        .is_err());
    // The interactive planner alone has alternating Pick/Tokens steps. The
    // read-only validation plan does not obtain selections or open dialogs.
    let step_source = "{PICKCHARS}x".repeat(1024);
    let prepared = session
        .compile_entry_autotype(&id.to_string(), &step_source)
        .unwrap();
    assert_eq!(picking::plan(&prepared.0, &prepared.1).unwrap().len(), 2048);
    let prepared = session
        .compile_entry_autotype(&id.to_string(), &("x".to_owned() + &step_source))
        .unwrap();
    assert!(matches!(
        picking::plan(&prepared.0, &prepared.1),
        Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_SEQUENCE_LIMIT"
    ));
    session.close();
}

#[test]
fn entry_values_hmacotp_is_deferred_consumed_once_and_saved_with_history_and_protection() {
    let (dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save().unwrap();
    let history = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .clone();
    let revision = session.revision;
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{HMACOTP}|{hmacotp}|{{HMACOTP}}")
        .unwrap();
    assert!(prepared.0.contains("{HMACOTP}"));
    assert_eq!(counter(&session, id), "0");
    assert_eq!(session.revision, revision);
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert_eq!(text(&finalized), "755224|755224|{HMACOTP}");
    let state = state.unwrap();
    assert_eq!(state.revision, revision + 1);
    assert!(state.dirty);
    assert!(!serde_json::to_string(&state)
        .unwrap()
        .contains("12345678901234567890"));
    assert_eq!(counter(&session, id), "1");
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert!(entry.fields["HmacOtp-Counter"].is_protected());
    assert_eq!(entry.history, history);
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-match.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_eq!(counter(&session, id), "1");
    assert_eq!(
        session.require_db().unwrap().entry(id).unwrap().history,
        history
    );
    session.close();
}

#[test]
fn entry_values_hmacotp_validates_complete_tokens_and_bounds_before_any_consumption() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save().unwrap();
    let before = session.require_db().unwrap().clone();
    for invalid in [
        "{HMACOTP}{UNKNOWN}".into(),
        "{HMACOTP}{DELAY invalid}".into(),
        "{HMACOTP}{".into(),
        format!("{{HMACOTP}}{}", "x".repeat(256 * 1024)),
    ] {
        assert!(session
            .finalize_autotype_sequence(&id.to_string(), (invalid, AutotypeContext::default()))
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
    assert!(session
        .compile_entry_autotype(&id.to_string(), &"x".repeat(65537))
        .is_err());
    assert!(session
        .compile_entry_autotype(&id.to_string(), &"{TAB}".repeat(1025))
        .is_err());
    assert_eq!(counter(&session, id), "0");
    session.close();
}

#[test]
fn entry_values_hmacotp_refusal_rolls_back_database_cache_metadata_and_external_reload_offer() {
    use super::file_reload::{check_file, reload_file};
    let (dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save().unwrap();
    let path = dir.path().join("synthetic-match.kdbx");
    let mut external = VaultSession::default();
    external.open(&path, "synthetic-master", None).unwrap();
    external.require_db_mut().unwrap().root_mut().name = "Synthetic external".into();
    external.mark_dirty();
    external.save().unwrap();
    external.close();
    let ticket = session.prepare_file_check().unwrap();
    let changed = check_file(&ticket).unwrap().unwrap();
    let job = session.prepare_file_reload(&ticket, changed).unwrap();
    let result = reload_file(job).unwrap();
    let token = session
        .stage_file_reload(ticket, result)
        .unwrap()
        .token
        .unwrap();
    let before = session.require_db().unwrap().clone();
    let meta = (session.dirty, session.revision, session.modified_at.clone());
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{HMACOTP}")
        .unwrap();
    let saved_path = session.path.take();
    assert!(session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        meta
    );
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    assert!(session.pending_file_reload.is_some());
    session.path = saved_path;
    session.apply_file_reload(&token).unwrap();
    assert_eq!(
        session.require_db().unwrap().root().name,
        "Synthetic external"
    );
    let prepared = session
        .compile_entry_autotype(&id.to_string(), "{HMACOTP}")
        .unwrap();
    assert_eq!(
        text(
            &session
                .finalize_autotype_sequence(&id.to_string(), prepared)
                .unwrap()
                .0
        ),
        "755224"
    );
    session.close();
}

#[test]
fn entry_values_hmacotp_readonly_overflow_invalid_seed_and_disabled_refuse_without_consumption() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save().unwrap();
    for mode in ["readonly", "overflow", "invalid", "disabled"] {
        session.save_failures = if mode == "readonly" { 3 } else { 0 };
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            entry.set_protected(
                "HmacOtp-Counter",
                if mode == "overflow" {
                    u64::MAX.to_string()
                } else {
                    "0".into()
                },
            );
            entry.set_unprotected(
                "HmacOtp-Secret",
                if mode == "invalid" {
                    ""
                } else {
                    "12345678901234567890"
                },
            );
            entry.autotype = Some(AutoType {
                enabled: mode != "disabled",
                ..Default::default()
            });
        }
        let before = session.require_db().unwrap().clone();
        let result = session
            .compile_entry_autotype(&id.to_string(), "{HMACOTP}")
            .and_then(|prepared| session.finalize_autotype_sequence(&id.to_string(), prepared));
        assert!(result.is_err(), "{mode}");
        assert_eq!(session.require_db().unwrap(), &before);
    }
    session.close();
}

#[test]
fn entry_values_manual_selected_picker_and_global_compile_saved_values_and_consume_at_finalization()
{
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .autotype = Some(AutoType {
        enabled: true,
        default_sequence: Some("{HMACOTP}|{TITLE}".into()),
        associations: vec![AutoTypeAssociation {
            window: "Synthetic*".into(),
            sequence: "{HMACOTP}|{URL:HOST}".into(),
        }],
        ..Default::default()
    });
    let manual = session
        .prepare_manual_autotype(&id.to_string(), None)
        .unwrap();
    assert_eq!(counter(&session, id), "0");
    assert_eq!(
        text(
            &session
                .finalize_autotype_sequence(&id.to_string(), manual)
                .unwrap()
                .0
        ),
        "755224|Synthetic-login"
    );
    let request = session
        .prepare_selected_autotype_request("Synthetic-login", "owner")
        .unwrap();
    let selected = session
        .prepare_selected_autotype(&id.to_string(), &request.request_id, &Default::default())
        .unwrap();
    assert_eq!(counter(&session, id), "1");
    assert_eq!(
        text(
            &session
                .finalize_autotype_sequence(&id.to_string(), selected)
                .unwrap()
                .0
        ),
        "287082|www.login.example"
    );
    let forced = AutoTypeMatchingSettings {
        always_show_selection: true,
        ..Default::default()
    };
    let AutoTypeAction::Pick(request) = session
        .prepare_global_autotype_with_columns(
            "Synthetic-login",
            &forced,
            "owner",
            AutoTypeMode::Default,
            43,
        )
        .unwrap()
    else {
        panic!("picker")
    };
    assert_eq!(counter(&session, id), "2");
    let picked = session
        .prepare_autotype_pick(&id.to_string(), &forced, &request.request_id)
        .unwrap();
    assert_eq!(counter(&session, id), "2");
    assert_eq!(
        text(
            &session
                .finalize_autotype_sequence(&id.to_string(), picked)
                .unwrap()
                .0
        ),
        "359152|www.login.example"
    );
    let AutoTypeAction::RunOtp(sequence, context, state) = session
        .prepare_global_autotype_with_columns(
            "Synthetic-login",
            &Default::default(),
            "owner",
            AutoTypeMode::Default,
            43,
        )
        .unwrap()
    else {
        panic!("global consumed result")
    };
    assert_eq!(text(&(sequence, context)), "969429|www.login.example");
    assert_eq!(counter(&session, id), "4");
    assert_eq!(state.revision, session.revision);
    session.close();
}

#[test]
fn entry_values_date_and_url_components_are_terminal_and_share_a_capture() {
    let (_dir, mut session, id) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected(FIELD_URL, "https://example.com/a?q=%7BENTER%7D");
    let prepared = session.compile_entry_autotype(&id.to_string(), "{DT_SIMPLE}|{DT_YEAR}{DT_MONTH}{DT_DAY}{DT_HOUR}{DT_MINUTE}{DT_SECOND}|{DT_UTC_SIMPLE}|{DT_UTC_YEAR}{DT_UTC_MONTH}{DT_UTC_DAY}{DT_UTC_HOUR}{DT_UTC_MINUTE}{DT_UTC_SECOND}|{URL:QUERY}").unwrap();
    let actual = text(&prepared);
    let parts: Vec<_> = actual.split('|').collect();
    assert_eq!(parts[0], parts[1]);
    assert_eq!(parts[2], parts[3]);
    assert_eq!(parts[0].len(), 14);
    assert_eq!(parts[4], "?q=%7BENTER%7D");
    for invalid in [
        "https:///a",
        "gopher://synthetic.example/path",
        "https://example.com/a b",
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_URL, invalid);
        assert!(session
            .compile_entry_autotype(&id.to_string(), "{URL:HOST}")
            .is_err());
        assert_eq!(
            text(
                &session
                    .compile_entry_autotype(&id.to_string(), "{URL}")
                    .unwrap()
            ),
            invalid
        );
    }
    session.close();
}

#[test]
fn entry_paths_real_official_windows_lexical_components_and_unix_separator_boundary() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/autotype-paths-official.json"
    ))
    .unwrap();
    for row in oracle["windows"].as_array().unwrap() {
        for (name, value) in row["values"].as_object().unwrap() {
            assert_eq!(
                crate::platform::autotype::paths::database_path_value(
                    row["path"].as_str().unwrap(),
                    name,
                    true
                )
                .unwrap()
                .as_deref(),
                value.as_str(),
                "{name}"
            );
        }
    }
    assert_eq!(
        crate::platform::autotype::paths::database_path_value(
            r"C:\folder\vault.kdbx",
            "DB_NAME",
            false
        )
        .unwrap()
        .as_deref(),
        Some(r"C:\folder\vault.kdbx")
    );
    assert_eq!(
        crate::platform::autotype::paths::database_path_value(
            "/tmp/folder.name/vault.kdbx",
            "DB_EXT",
            false
        )
        .unwrap()
        .as_deref(),
        Some("kdbx")
    );
}
#[test]
fn entry_paths_exact_native_bounds_control_rejection_and_unknown_nonresolution() {
    use crate::platform::autotype::paths::database_path_value;
    let exact = "a".repeat(64 * 1024);
    assert_eq!(
        database_path_value(&exact, "DB_PATH", true)
            .unwrap()
            .unwrap()
            .len(),
        64 * 1024
    );
    assert!(database_path_value(&(exact.clone() + "x"), "DB_PATH", true).is_err());
    for path in ["synthetic\npath", "synthetic\0path", "synthetic\u{7f}path"] {
        assert!(database_path_value(path, "DB_DIR", true).is_err());
    }
    assert!(database_path_value(&(exact + "x"), "TITLE", true)
        .unwrap()
        .is_none());
}
#[test]
fn entry_paths_native_compile_keeps_paths_terminal_and_readonly_without_consumption() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    let path = if cfg!(target_os = "windows") {
        r"C:\Synthetic\{PASSWORD}\名字.kdbx"
    } else {
        "/synthetic/{PASSWORD}/名字.kdbx"
    };
    session.path = Some(path.into());
    let revision = session.revision;
    let dirty = session.dirty;
    let names = [
        "DB_PATH",
        "DB_DIR",
        "DOCDIR",
        "DB_NAME",
        "DB_BASENAME",
        "DB_EXT",
    ];
    let sequence = names
        .iter()
        .map(|x| format!("{{{x}}}"))
        .collect::<Vec<_>>()
        .join("|");
    let expected = names
        .iter()
        .map(|x| {
            crate::platform::autotype::paths::database_path_value(
                path,
                x,
                cfg!(target_os = "windows"),
            )
            .unwrap()
            .unwrap()
        })
        .collect::<Vec<_>>()
        .join("|");
    assert_eq!(
        text(
            &session
                .compile_entry_autotype(&id.to_string(), &sequence)
                .unwrap()
        ),
        expected
    );
    assert_eq!(counter(&session, id), "0");
    assert_eq!(session.revision, revision);
    assert_eq!(session.dirty, dirty);
    assert!(session
        .compile_entry_autotype(
            &id.to_string(),
            "{C:{APPDIR}{ENV_PROGRAMFILES_X86}}{DB_PATH}{DB_UNKNOWN}"
        )
        .is_err());
    assert_eq!(counter(&session, id), "0");
    session.path = None;
    assert_eq!(
        text(
            &session
                .compile_entry_autotype(
                    &id.to_string(),
                    "{DB_PATH}{DB_DIR}{DOCDIR}{DB_NAME}{DB_BASENAME}{DB_EXT}"
                )
                .unwrap()
        ),
        ""
    );
    let app = std::env::current_exe().unwrap();
    let expected = crate::platform::autotype::paths::database_path_value(
        app.to_str().unwrap(),
        "DB_DIR",
        cfg!(target_os = "windows"),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        text(
            &session
                .compile_entry_autotype(&id.to_string(), "{APPDIR}|{APPDIR}")
                .unwrap()
        ),
        format!("{expected}|{expected}")
    );
}

#[test]
fn transformation_guide_all_eight_modes_resolve_standard_custom_names_once_as_terminal_values() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    let custom = "Name:/|:;!#@~§¦¬😀";
    let vectors = [
        ("u", "a{tab}", "A{TAB}"),
        ("l", "A{TAB}", "a{tab}"),
        ("base64", "foo", "Zm9v"),
        ("base64-dec", "e1RBQn0=", "{TAB}"),
        ("hex", "foo", "666F6F"),
        ("hex-dec", "7B5441427D", "{TAB}"),
        ("uri", "{TAB}", "%7BTAB%7D"),
        ("uri-dec", "%7BTAB%7D", "{TAB}"),
    ];
    for field in [
        FIELD_TITLE,
        FIELD_USERNAME,
        FIELD_PASSWORD,
        FIELD_URL,
        FIELD_NOTES,
        custom,
    ] {
        for (mode, value, expected) in vectors {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .set_protected(field, value);
            let source = if field == custom {
                format!("{{S:{custom}}}")
            } else {
                format!("{{{}}}", field.to_ascii_uppercase())
            };
            let separator = if field == custom { '¡' } else { '/' };
            let sequence = format!("{{T-CONV:{separator}{source}{separator}{mode}{separator}}}");
            let before = session.require_db().unwrap().clone();
            let revision = session.revision;
            let dirty = session.dirty;
            let prepared = session
                .compile_entry_autotype(&id.to_string(), &sequence)
                .unwrap();
            assert_eq!(text(&prepared), expected);
            assert!(!prepared.1.password_reference_used);
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.revision, revision);
            assert_eq!(session.dirty, dirty);
            assert_eq!(*session.require_db().unwrap(), before);
        }
    }
    session.save_failures = 3;
    assert!(session.is_read_only());
    assert!(session
        .compile_entry_autotype(&id.to_string(), "{T-CONV:/{USERNAME}/u/}")
        .is_ok());
    assert_eq!(counter(&session, id), "0");
}

#[test]
fn entry_values_lexical_cmd_url_parts_are_terminal_without_hotp_or_source_mutation() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    let value = r#"CMD://"C:\Synthetic Path\tool.exe" {PASSWORD} {HMACOTP} {ENTER} {REF:P@I:invalid} ^%+(x)~"#;
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected(FIELD_URL, value);
    let before = session.require_db().unwrap().clone();
    let metadata = (session.dirty, session.revision, session.modified_at.clone());
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let expected = format!("CMD|{}|CMD", &value[6..]);
    let prepared = session
        .compile_entry_autotype(
            &id.to_string(),
            "{url:scm}|{URL:RMVSCM}|{C:{URL:HOST}{HMACOTP}}{URL:SCM}",
        )
        .unwrap();
    assert!(!prepared.1.password_reference_used);
    assert_eq!(text(&prepared), expected);
    let tokens = parse_sequence(&prepared.0, &prepared.1).unwrap();
    assert!(tokens
        .iter()
        .all(|token| matches!(token, AutotypeToken::Text(_))));
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(state.is_none());
    assert_eq!(text(&finalized), expected);
    assert_eq!(counter(&session, id), "0");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        metadata
    );
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    session.close();
}

#[test]
fn entry_values_lexical_url_refusal_keeps_hotp_and_parsed_url_policy_unchanged() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    for invalid in ["cmd://synthetic\n".to_owned(), "界".repeat(21846)] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_URL, &invalid);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        for sequence in [
            "{HMACOTP}{URL:SCM}",
            "{URL:RMVSCM}{HMACOTP}",
            "{URL:UNKNOWN}",
        ] {
            assert!(session
                .compile_entry_autotype(&id.to_string(), sequence)
                .is_err());
        }
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
    }
    for value in [
        "cmd://synthetic tool",
        r"C:Synthetic Path\file.txt",
        "relative/file.txt",
        "",
        "gopher://synthetic.example/path",
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_URL, value);
        assert!(session
            .compile_entry_autotype(&id.to_string(), "{URL:HOST}")
            .is_err());
        assert!(session
            .compile_entry_autotype(&id.to_string(), "{URL:SCM}|{URL:RMVSCM}")
            .is_ok());
    }
    assert_eq!(counter(&session, id), "0");
    session.close();
}

#[test]
fn entry_values_ftp_parts_compile_read_only_and_keep_default_port_and_credentials_native() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    for (value, expected) in [
        (
            "ftp://example.com/a",
            "ftp|example.com/a|example.com|21|/a||||",
        ),
        (
            "FTP://synthetic-user:synthetic-pass@example.com:2121/a?q=1",
            "FTP|synthetic-user:synthetic-pass@example.com:2121/a?q=1|example.com|2121|/a%3Fq=1||synthetic-user:synthetic-pass|synthetic-user|synthetic-pass",
        ),
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_URL, value);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let prepared = session
            .compile_entry_autotype(
                &id.to_string(),
                "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
            )
            .unwrap();
        assert!(!prepared.1.password_reference_used);
        assert_eq!(text(&prepared), expected);
        let (finalized, state) = session
            .finalize_autotype_sequence(&id.to_string(), prepared)
            .unwrap();
        assert!(state.is_none());
        assert_eq!(text(&finalized), expected);
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
    }
    session.close();
}

#[test]
fn entry_values_file_url_parts_remain_terminal_native_and_preserve_hotp_and_full_source() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    let value = "file:///C:/Synthetic/{PASSWORD}{HMACOTP}{ENTER}.txt";
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected(FIELD_URL, value);
    let before = session.require_db().unwrap().clone();
    let metadata = (session.dirty, session.revision, session.modified_at.clone());
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let prepared = session
        .compile_entry_autotype(
            &id.to_string(),
            "{url:scm}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}",
        )
        .unwrap();
    let expected = "file|/C:/Synthetic/{PASSWORD}{HMACOTP}{ENTER}.txt||-1|C:/Synthetic/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D.txt";
    assert!(!prepared.1.password_reference_used);
    assert_eq!(text(&prepared), expected);
    let tokens = parse_sequence(&prepared.0, &prepared.1).unwrap();
    assert!(tokens
        .iter()
        .all(|token| matches!(token, AutotypeToken::Text(_))));
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(state.is_none());
    assert_eq!(text(&finalized), expected);
    assert_eq!(counter(&session, id), "0");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        metadata
    );
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    session.close();
}

#[test]
fn entry_values_file_drive_bar_and_authority_drive_preserve_the_complete_native_session() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    for (value, expected) in [
        (
            "file:///C|/Synthetic/a.txt",
            "file|/C|/Synthetic/a.txt||-1|C:/Synthetic/a.txt||||",
        ),
        (
            "file://server/C:/Synthetic/a.txt",
            "file|server/C:/Synthetic/a.txt|server|-1|/C:/Synthetic/a.txt||||",
        ),
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_URL, value);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let prepared = session
            .compile_entry_autotype(
                &id.to_string(),
                "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
            )
            .unwrap();
        assert!(!prepared.1.password_reference_used);
        assert_eq!(text(&prepared), expected);
        let tokens = parse_sequence(&prepared.0, &prepared.1).unwrap();
        assert!(tokens
            .iter()
            .all(|token| matches!(token, AutotypeToken::Text(_))));
        let (finalized, state) = session
            .finalize_autotype_sequence(&id.to_string(), prepared)
            .unwrap();
        assert!(state.is_none());
        assert_eq!(text(&finalized), expected);
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
    }
    session.close();
}

#[test]
fn entry_values_implicit_file_components_remain_terminal_native_read_only_and_source_preserving() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    for (value, expected) in [
        (
            r"C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f",
            r"C|\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f||-1|C:/Synthetic%20Path/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D%2520.txt%3Fx=1%23f||||",
        ),
        (
            r"\\SERVER\share\{PASSWORD}{HMACOTP}{ENTER}.txt",
            r"|\\SERVER\share\{PASSWORD}{HMACOTP}{ENTER}.txt|server|-1|/share/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D.txt||||",
        ),
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected(FIELD_URL, value);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let prepared = session.compile_entry_autotype(
            &id.to_string(),
            "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
        ).unwrap();
        assert!(!prepared.1.password_reference_used);
        assert_eq!(text(&prepared), expected);
        let tokens = parse_sequence(&prepared.0, &prepared.1).unwrap();
        assert!(tokens
            .iter()
            .all(|token| matches!(token, AutotypeToken::Text(_))));
        let (finalized, state) = session
            .finalize_autotype_sequence(&id.to_string(), prepared)
            .unwrap();
        assert!(state.is_none());
        assert_eq!(text(&finalized), expected);
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
    }
    session.close();
}

#[test]
fn entry_values_implicit_file_refusals_keep_hotp_deferred_and_the_entire_session_unchanged() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    for value in [
        "C:relative/path".to_owned(),
        r"\\server".to_owned(),
        r"\\?\C:\Synthetic\a.txt".to_owned(),
        "C:/Synthetic/a\n.txt".to_owned(),
        "C:/Synthetic/a.txt ".to_owned(),
        "C:/".to_owned() + &"x".repeat(65534),
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected(FIELD_URL, &value);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        for sequence in ["{HMACOTP}{URL:PATH}", "{URL:HOST}{HMACOTP}"] {
            assert!(session
                .compile_entry_autotype(&id.to_string(), sequence)
                .is_err());
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
        }
    }
    session.close();
}

#[test]
fn entry_values_explicit_file_normalization_is_terminal_read_only_and_keeps_percent_query_source() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    for (value, expected) in [
        (
            r"file:///C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f",
            r"file|/C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f||-1|C:/Synthetic%20Path/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D%20.txt%3Fx=1||||",
        ),
        (
            r"FILE:\\SERVER\share\a b.txt",
            r"FILE|\\SERVER\share\a b.txt|server|-1|/share/a%20b.txt||||",
        ),
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected(FIELD_URL, value);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let prepared = session.compile_entry_autotype(
            &id.to_string(),
            "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
        ).unwrap();
        assert!(!prepared.1.password_reference_used);
        assert_eq!(text(&prepared), expected);
        assert!(parse_sequence(&prepared.0, &prepared.1)
            .unwrap()
            .iter()
            .all(|token| matches!(token, AutotypeToken::Text(_))));
        let (finalized, state) = session
            .finalize_autotype_sequence(&id.to_string(), prepared)
            .unwrap();
        assert!(state.is_none());
        assert_eq!(text(&finalized), expected);
        assert_eq!(counter(&session, id), "0");
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
    }
    session.close();
}

#[test]
fn entry_values_mailto_components_remain_terminal_read_only_and_keep_full_source_and_hotp() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    let value = "MAILTO:u%40name:p%3Ass@EXAMPLE.COM:80?body=%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D";
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_URL, value);
    let before = session.require_db().unwrap().clone();
    let metadata = (session.dirty, session.revision, session.modified_at.clone());
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let prepared = session.compile_entry_autotype(
        &id.to_string(),
        "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
    ).unwrap();
    let expected = "MAILTO|u%40name:p%3Ass@EXAMPLE.COM:80?body=%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D|example.com|80||?body=%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D|u%40name:p%3Ass|u%40name|p%3Ass";
    assert!(!prepared.1.password_reference_used);
    assert_eq!(text(&prepared), expected);
    assert!(parse_sequence(&prepared.0, &prepared.1)
        .unwrap()
        .iter()
        .all(|token| matches!(token, AutotypeToken::Text(_))));
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(state.is_none());
    assert_eq!(text(&finalized), expected);
    assert_eq!(counter(&session, id), "0");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        metadata
    );
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    session.save_failures = 0;
    for invalid in [
        "mailto:synthetic@example.com/path",
        "mailto:synthetic@@example.com",
        "mailto:synthetic@example.com:65536",
        "mailto:synthetic@example.com\n",
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected(FIELD_URL, invalid);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        for sequence in ["{HMACOTP}{URL:HOST}", "{URL:QUERY}{HMACOTP}"] {
            assert!(session
                .compile_entry_autotype(&id.to_string(), sequence)
                .is_err());
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
        }
    }
    session.close();
}

#[test]
fn entry_values_websocket_components_remain_terminal_read_only_and_keep_full_source_and_hotp() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    let value = "wss://u%40name:p%3Ass@EXAMPLE.COM:443/{PASSWORD}{HMACOTP}{ENTER}?body=%7BENTER%7D";
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_URL, value);
    let before = session.require_db().unwrap().clone();
    let metadata = (session.dirty, session.revision, session.modified_at.clone());
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let prepared = session.compile_entry_autotype(
        &id.to_string(),
        "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
    ).unwrap();
    let expected = "wss|u%40name:p%3Ass@EXAMPLE.COM:443/{PASSWORD}{HMACOTP}{ENTER}?body=%7BENTER%7D|example.com|443|/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D|?body=%7BENTER%7D|u%40name:p%3Ass|u%40name|p%3Ass";
    assert!(!prepared.1.password_reference_used);
    assert_eq!(text(&prepared), expected);
    assert!(parse_sequence(&prepared.0, &prepared.1)
        .unwrap()
        .iter()
        .all(|token| matches!(token, AutotypeToken::Text(_))));
    let (finalized, state) = session
        .finalize_autotype_sequence(&id.to_string(), prepared)
        .unwrap();
    assert!(state.is_none());
    assert_eq!(text(&finalized), expected);
    assert_eq!(counter(&session, id), "0");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        metadata
    );
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    session.save_failures = 0;
    for invalid in [
        "ws:///a",
        "wss://example.com:65536/a",
        "ws://example.com/a b",
        "wss://example.com/a\n",
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected(FIELD_URL, invalid);
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        for sequence in ["{HMACOTP}{URL:HOST}", "{URL:PATH}{HMACOTP}"] {
            assert!(session
                .compile_entry_autotype(&id.to_string(), sequence)
                .is_err());
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
        }
    }
    session.close();
}

#[test]
fn entry_values_file_query_paths_remain_terminal_read_only_and_source_preserving() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    for (value, expected) in [
        (
            "file:///C:/Synthetic/a%20b.txt?x=1#fragment",
            "file|/C:/Synthetic/a%20b.txt?x=1#fragment||-1|C:/Synthetic/a%20b.txt%3Fx=1||||",
        ),
        (
            "file:///C:/Synthetic/a%20b.txt?x=1#f",
            "file|/C:/Synthetic/a%20b.txt?x=1#f||-1|C:/Synthetic/a%20b.txt%3Fx=1||||",
        ),
        (
            r"file:///C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f",
            r"file|/C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f||-1|C:/Synthetic%20Path/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D%20.txt%3Fx=1||||",
        ),
        (
            "file://SERVER/share/a%20b.txt?next={PASSWORD}{HMACOTP}{ENTER}#fragment?ignored",
            "file|SERVER/share/a%20b.txt?next={PASSWORD}{HMACOTP}{ENTER}#fragment?ignored|server|-1|/share/a%20b.txt%3Fnext=%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D||||",
        ),
    ] {
        for protected in [false, true] {
            {
                let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
                if protected {
                    entry.set_protected(FIELD_URL, value);
                } else {
                    entry.set_unprotected(FIELD_URL, value);
                }
            }
            let before = session.require_db().unwrap().clone();
            let metadata = (session.dirty, session.revision, session.modified_at.clone());
            let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
            let prepared = session
                .compile_entry_autotype(
                    &id.to_string(),
                    "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
                )
                .unwrap();
            assert!(!prepared.1.password_reference_used);
            assert_eq!(text(&prepared), expected);
            assert!(parse_sequence(&prepared.0, &prepared.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            let (finalized, state) = session
                .finalize_autotype_sequence(&id.to_string(), prepared)
                .unwrap();
            assert!(state.is_none());
            assert!(!finalized.1.password_reference_used);
            assert_eq!(text(&finalized), expected);
            assert!(parse_sequence(&finalized.0, &finalized.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
            assert!(session.is_read_only());
        }
    }
    session.close();
}

#[test]
fn entry_values_file_path_escapes_keep_terminal_text_and_complete_read_only_state() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    for (value, expected) in [
        (
            "file:///C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored",
            "file|/C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored||-1|C:/Synthetic/a%3Fb/c%3Fx=/%3Fnext||||",
        ),
        (
            "file:///C:/Synthetic/a?x=%2F..%2Fb#f",
            "file|/C:/Synthetic/a?x=%2F..%2Fb#f||-1|C:/Synthetic/b||||",
        ),
        (
            "FILE://SERVER/share/a%2F..%2Fb",
            "FILE|SERVER/share/a%2F..%2Fb|server|-1|/share/b||||",
        ),
        (
            "file:///C:/Synthetic/%2F{PASSWORD}%5C{HMACOTP}%2f{ENTER}#ignored%2F..",
            "file|/C:/Synthetic/%2F{PASSWORD}%5C{HMACOTP}%2f{ENTER}#ignored%2F..||-1|C:/Synthetic//%7BPASSWORD%7D/%7BHMACOTP%7D/%7BENTER%7D||||",
        ),
        (
            "file:///C:/Synthetic/a%252Fb",
            "file|/C:/Synthetic/a%252Fb||-1|C:/Synthetic/a%252Fb||||",
        ),
    ] {
        for protected in [false, true] {
            {
                let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
                if protected {
                    entry.set_protected(FIELD_URL, value);
                } else {
                    entry.set_unprotected(FIELD_URL, value);
                }
            }
            let before = session.require_db().unwrap().clone();
            let metadata = (session.dirty, session.revision, session.modified_at.clone());
            let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
            let prepared = session
                .compile_entry_autotype(
                    &id.to_string(),
                    "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}",
                )
                .unwrap();
            assert!(!prepared.1.password_reference_used);
            assert_eq!(text(&prepared), expected);
            assert!(parse_sequence(&prepared.0, &prepared.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            let (finalized, state) = session
                .finalize_autotype_sequence(&id.to_string(), prepared)
                .unwrap();
            assert!(state.is_none());
            assert!(!finalized.1.password_reference_used);
            assert_eq!(text(&finalized), expected);
            assert!(parse_sequence(&finalized.0, &finalized.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
            assert!(session.is_read_only());
        }
    }
    session.close();
}

#[test]
fn picker_columns_compile_field_references_like_the_official_chooser_without_credentials() {
    let (_dir, mut session, id) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        let target = db.root_mut().add_entry().id();
        db.entry_mut(target)
            .unwrap()
            .set_unprotected(FIELD_TITLE, "Target title");
        db.entry_mut(target)
            .unwrap()
            .set_protected(FIELD_PASSWORD, "target-secret");
        target
    };
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        // Matching uses the raw title; display columns are compiled afterwards.
        entry.set_unprotected(FIELD_USERNAME, "{REF:T@T:Target title}");
        entry.set_unprotected(
            FIELD_NOTES,
            "line one\nline two {USERNAME} {PASSWORD} {REF:U@T:Target title}",
        );
        entry.set_unprotected(FIELD_URL, "{REF:A@T:Missing entry}");
    }
    session.mark_dirty();
    let forced = AutoTypeMatchingSettings {
        always_show_selection: true,
        ..Default::default()
    };
    let AutoTypeAction::Pick(request) = session
        .prepare_global_autotype_with_columns(
            "Synthetic-login",
            &forced,
            "owner",
            AutoTypeMode::Default,
            // Title | user name | URL | notes | sequence.
            0x3b,
        )
        .unwrap()
    else {
        panic!("picker")
    };
    let candidate = request
        .candidates
        .iter()
        .find(|candidate| candidate.uuid == id.uuid().to_string())
        .unwrap();
    assert_eq!(candidate.title, "Synthetic-login");
    assert_eq!(
        session.expand_autotype_sequence("{REF:T@T:Target title}"),
        Ok("Target title".to_owned()),
        "direct expansion diagnostic"
    );
    assert_eq!(candidate.username, "Target title");
    // Other placeholders stay literal and REF cannot address a password.
    assert_eq!(
        candidate.notes.as_deref(),
        Some("line one line two {USERNAME} {PASSWORD} ")
    );
    // A dangling reference keeps the raw text instead of failing the whole picker.
    assert_eq!(candidate.url.as_deref(), Some("{REF:A@T:Missing entry}"));
    let shown = format!("{candidate:?}");
    assert!(!shown.contains("target-secret"));
    assert!(!shown.contains("synthetic-secret"));
}

#[test]
fn entry_values_uri_escape_paths_and_malformed_file_roots_preserve_read_only_source_and_hotp() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    let sequence = "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}";
    for (value, expected) in [
        (
            "ws://example.com/a%2Fb%5Cc%2Ed",
            "ws|example.com/a%2Fb%5Cc%2Ed|example.com|80|/a/b/c.d||||",
        ),
        (
            "wss://example.com:8443/a%5C..%5Cb?q=%2F%5C#%2F",
            "wss|example.com:8443/a%5C..%5Cb?q=%2F%5C#%2F|example.com|8443|/b|?q=%2F%5C|||",
        ),
        (
            "file:///C:/Synthetic/a%2Fb",
            "file|/C:/Synthetic/a%2Fb||-1|C:/Synthetic/a/b||||",
        ),
        (
            "file://server/C:%2FSynthetic/a",
            "file|server/C:%2FSynthetic/a|server|-1|/C:/Synthetic/a||||",
        ),
    ] {
        for protected in [false, true] {
            {
                let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
                if protected {
                    entry.set_protected(FIELD_URL, value);
                } else {
                    entry.set_unprotected(FIELD_URL, value);
                }
            }
            let before = session.require_db().unwrap().clone();
            let metadata = (session.dirty, session.revision, session.modified_at.clone());
            let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
            let prepared = session
                .compile_entry_autotype(&id.to_string(), sequence)
                .unwrap();
            assert_eq!(text(&prepared), expected);
            assert!(parse_sequence(&prepared.0, &prepared.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            let (finalized, state) = session
                .finalize_autotype_sequence(&id.to_string(), prepared)
                .unwrap();
            assert!(state.is_none());
            assert_eq!(text(&finalized), expected);
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
            assert!(session.is_read_only());
        }
    }
    for invalid in [
        "file:///C:%2FSynthetic/a",
        "file:///C:%5CSynthetic/a",
        "file:///C|%2FSynthetic/a",
        "file:///C:foo",
        "file:///C:?x=1",
        "file:////C:%2FSynthetic/a",
    ] {
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            entry.set_protected(FIELD_URL, invalid);
        }
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        for sequence in ["{HMACOTP}{URL:PATH}", "{URL:HOST}{HMACOTP}"] {
            assert!(session
                .compile_entry_autotype(&id.to_string(), sequence)
                .is_err());
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
            assert!(session.is_read_only());
        }
    }
    session.close();
}

#[test]
fn entry_values_trailing_dot_paths_remain_terminal_read_only_and_keep_source_hotp_and_database() {
    let (_dir, mut session, id) = fixture();
    seeds(&mut session, id);
    session.save_failures = 3;
    assert!(session.is_read_only());
    let sequence = "{URL:SCM}|{URL:RMVSCM}|{URL:HOST}|{URL:PORT}|{URL:PATH}|{URL:QUERY}|{URL:USERINFO}|{URL:USERNAME}|{URL:PASSWORD}";
    for (value, expected) in [
        (
            "ws://example.com/a%2E/b",
            "ws|example.com/a%2E/b|example.com|80|/a/b||||",
        ),
        (
            "ws://example.com/a/.../../b",
            "ws|example.com/a/.../../b|example.com|80|/b||||",
        ),
        (
            "wss://example.com:8443/a%5Cb%2E/c?q=a%2E#f%2E",
            "wss|example.com:8443/a%5Cb%2E/c?q=a%2E#f%2E|example.com|8443|/a/b/c|?q=a%2E|||",
        ),
        (
            "file:///C:/Synthetic/a%2e%2E/b",
            "file|/C:/Synthetic/a%2e%2E/b||-1|C:/Synthetic/a/b||||",
        ),
        (
            "file:///C:/Synthetic/a/.../../b",
            "file|/C:/Synthetic/a/.../../b||-1|C:/Synthetic/b||||",
        ),
        (
            "http://example.com/a/.../../b",
            "http|example.com/a/.../../b|example.com|80|/b||||",
        ),
        (
            "ftp://example.com/a./b",
            "ftp|example.com/a./b|example.com|21|/a/b||||",
        ),
        (
            r"C:\Synthetic\a.\b",
            r"C|\Synthetic\a.\b||-1|C:/Synthetic/a/b||||",
        ),
        (
            r"\\server\share\a.\b",
            r"|\\server\share\a.\b|server|-1|/share/a/b||||",
        ),
    ] {
        for protected in [false, true] {
            {
                let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
                if protected {
                    entry.set_protected(FIELD_URL, value);
                } else {
                    entry.set_unprotected(FIELD_URL, value);
                }
            }
            let before = session.require_db().unwrap().clone();
            let metadata = (session.dirty, session.revision, session.modified_at.clone());
            let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
            let prepared = session
                .compile_entry_autotype(&id.to_string(), sequence)
                .unwrap();
            assert!(!prepared.1.password_reference_used);
            assert_eq!(text(&prepared), expected);
            assert!(parse_sequence(&prepared.0, &prepared.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            let (finalized, state) = session
                .finalize_autotype_sequence(&id.to_string(), prepared)
                .unwrap();
            assert!(state.is_none());
            assert!(!finalized.1.password_reference_used);
            assert_eq!(text(&finalized), expected);
            assert!(parse_sequence(&finalized.0, &finalized.1)
                .unwrap()
                .iter()
                .all(|token| matches!(token, AutotypeToken::Text(_))));
            assert_eq!(counter(&session, id), "0");
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (session.dirty, session.revision, session.modified_at.clone()),
                metadata
            );
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                cache
            );
            assert!(session.is_read_only());
        }
    }
    session.close();
}
