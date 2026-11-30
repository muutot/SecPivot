use super::*;
use crate::platform::autotype::{parse_sequence, AutotypeToken};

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
