use super::*;
use crate::platform::autotype::{parse_sequence, AutotypeToken};

#[test]
fn entry_case_and_decoder_compilation_preserves_custom_standard_and_password_ref_metadata() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(target)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "e0VOVEVSfQ==");
    let reference = format!("{{REF:P@I:{}}}", target.uuid().simple());
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected(FIELD_PASSWORD, reference.clone());
        entry.set_unprotected(FIELD_USERNAME, "aß中");
        entry.set_protected("Mixed Hex", "e4B8ad");
    }
    let before = session.require_db().unwrap().clone();
    for (sequence, expected, flag) in [
        ("{T-CONV:|{USERNAME}|upper|}".to_owned(), "ASS中", false),
        ("{T-CONV:|{S:Mixed Hex}|hex-dec|}".to_owned(), "中", false),
        (
            "{T-CONV:|{PASSWORD}|base64-dec|}".to_owned(),
            "{ENTER}",
            true,
        ),
        (
            format!("{{T-CONV:|{reference}|base64-dec|}}"),
            "{ENTER}",
            true,
        ),
    ] {
        let prepared = session
            .compile_entry_autotype(&id.to_string(), &sequence)
            .unwrap();
        assert_eq!(prepared.1.password_reference_used, flag);
        assert_eq!(
            parse_sequence(&prepared.0, &prepared.1).unwrap(),
            vec![AutotypeToken::Text(expected.into())]
        );
        assert!(session.require_db().unwrap() == &before);
    }
}

#[test]
fn invalid_case_decoder_and_deferred_hotp_parameters_never_advance_native_counter() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("HmacOtp-Secret", "12345678901234567890");
        entry.set_unprotected("HmacOtp-Counter", "5");
    }
    let before = session.require_db().unwrap().clone();
    for sequence in [
        "{T-CONV:|{HMACOTP}|u|}",
        "{T-CONV:|{HMACOTP}|base64-dec|}",
        "{T-CONV:|{HMACOTP}|hex-dec|}",
        "{HMACOTP}{T-CONV:|Zh==|base64-dec|}",
        "{HMACOTP}{T-CONV:|FF|hex-dec|}",
    ] {
        assert!(session
            .compile_entry_autotype(&id.to_string(), sequence)
            .is_err());
        assert!(session.require_db().unwrap() == &before);
        assert!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .get("HmacOtp-Counter")
                == Some("5")
        );
    }
}

#[test]
fn decoded_hotp_command_text_stays_literal_through_actual_manual_preparation() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("HmacOtp-Secret", "12345678901234567890");
        entry.set_unprotected("HmacOtp-Counter", "5");
    }
    let before = session.require_db().unwrap().clone();
    let prepared = session
        .prepare_manual_autotype(
            &id.to_string(),
            Some("{T-CONV:|7B484D41434F54507D|hex-dec|}"),
        )
        .unwrap();
    assert_eq!(
        parse_sequence(&prepared.0, &prepared.1).unwrap(),
        vec![AutotypeToken::Text("{HMACOTP}".into())]
    );
    assert!(!prepared.1.password_reference_used);
    assert!(session.require_db().unwrap() == &before);
    assert!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .get("HmacOtp-Counter")
            == Some("5")
    );
}

#[test]
fn entry_compile_converts_protected_values_as_terminal_text_without_mutating_kdbx() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "{ENTER}|中");
    let before = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .get(FIELD_PASSWORD)
        .unwrap()
        .to_owned();
    let (sequence, context) = session
        .compile_entry_autotype(&id.to_string(), "{T-CONV:|{PASSWORD}|hex|}")
        .unwrap();
    assert_eq!(
        parse_sequence(&sequence, &context).unwrap(),
        vec![AutotypeToken::Text("7B454E5445527D7CE4B8AD".into())]
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .get(FIELD_PASSWORD)
            .unwrap(),
        before
    );
}

#[test]
fn invalid_conversion_and_deferred_hotp_parameters_do_not_advance_native_counter() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("HmacOtp-Secret", "12345678901234567890");
        entry.set_unprotected("HmacOtp-Counter", "5");
    }
    for sequence in [
        "{T-CONV:|{HMACOTP}|hex|}",
        "{T-CONV:|%GG|uri-dec|}",
        "{T-CONV:|{PASSWORD}|raw|}",
    ] {
        assert!(session
            .compile_entry_autotype(&id.to_string(), sequence)
            .is_err());
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .get("HmacOtp-Counter")
                .unwrap(),
            "5"
        );
    }
}

#[test]
fn entry_regex_replacement_compiles_native_password_refs_custom_values_and_terminal_commands() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(target)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "ab");
    let reference = format!("{{REF:P@I:{}}}", target.uuid().simple());
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected(FIELD_PASSWORD, reference.clone());
        entry.set_unprotected(FIELD_USERNAME, "ab");
        entry.set_protected("Pattern", "(a)(b)");
        entry.set_protected("Replacement", "$2{ENTER}$1|{HMACOTP}");
        entry.set_protected("HmacOtp-Secret", "12345678901234567890");
        entry.set_unprotected("HmacOtp-Counter", "5");
    }
    let before = session.require_db().unwrap().clone();
    for (sequence, flag) in [
        (
            "{T-REPLACE-RX:|{USERNAME}|{S:Pattern}|{S:Replacement}|}".to_owned(),
            false,
        ),
        (
            "{T-REPLACE-RX:|{PASSWORD}|{S:Pattern}|{S:Replacement}|}".to_owned(),
            true,
        ),
        (
            format!("{{T-REPLACE-RX:|{reference}|{{S:Pattern}}|{{S:Replacement}}|}}"),
            true,
        ),
    ] {
        let prepared = session
            .compile_entry_autotype(&id.to_string(), &sequence)
            .unwrap();
        assert_eq!(prepared.1.password_reference_used, flag);
        assert_eq!(
            parse_sequence(&prepared.0, &prepared.1).unwrap(),
            vec![AutotypeToken::Text("b{ENTER}a|{HMACOTP}".into())]
        );
        assert!(session.require_db().unwrap() == &before);
    }
    let prepared = session
        .prepare_manual_autotype(
            &id.to_string(),
            Some("{T-REPLACE-RX:|{USERNAME}|a|{{HMACOTP}}|}"),
        )
        .unwrap();
    assert_eq!(
        parse_sequence(&prepared.0, &prepared.1).unwrap(),
        vec![AutotypeToken::Text("{HMACOTP}b".into())]
    );
    assert!(session.require_db().unwrap() == &before);
}

#[test]
fn entry_regex_replacement_refusals_do_not_consume_deferred_hotp_or_mutate_native_data() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("HmacOtp-Secret", "12345678901234567890");
        entry.set_unprotected("HmacOtp-Counter", "5");
    }
    let before = session.require_db().unwrap().clone();
    for sequence in [
        "{T-REPLACE-RX:|{HMACOTP}|x|X|}",
        "{T-REPLACE-RX:|x|{HMACOTP}|X|}",
        "{T-REPLACE-RX:|x|x|{HMACOTP}|}",
        "{HMACOTP}{T-REPLACE-RX:|x|[|X|}",
        "{HMACOTP}{T-REPLACE-RX:|x|(?=x)|X|}",
        "{HMACOTP}{T-REPLACE-RX:|{S:Missing}|x|X|}",
    ] {
        assert!(session
            .prepare_manual_autotype(&id.to_string(), Some(sequence))
            .is_err());
        assert!(session.require_db().unwrap() == &before);
    }
}
