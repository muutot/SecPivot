//! Disposable native databases; no replay, provider or shared clipboard access.
use super::autotype_matching_tests::fixture;
use super::*;
use crate::config::AutoTypeMatchingSettings;
use crate::crypto::otp::OtpKind;
use keepass::db::{AutoType, EntryId};

fn add_seeds(session: &mut VaultSession, id: EntryId) {
    let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
    entry.set_unprotected("HmacOtp-Secret", "12345678901234567890");
    entry.set_protected("HmacOtp-Counter", "0");
    entry.set_protected("TimeOtp-Secret", "12345678901234567890");
    entry.set_unprotected("TimeOtp-Secret-label", "ordinary label");
    entry.history = Some(keepass::db::History::from_entries(vec![(*entry).clone()]));
    session.mark_dirty();
}

#[test]
fn otp_native_hotp_reads_publish_masked_state_counter_and_preserve_history_after_reopen() {
    let (dir, mut session, id) = fixture();
    add_seeds(&mut session, id);
    session.save().unwrap();
    let history = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .clone();
    let revision = session.revision;
    for (counter, expected) in ["755224", "287082"].into_iter().enumerate() {
        let result = session.totp_code_with_state(&id.to_string()).unwrap();
        assert_eq!(result.code.code, expected);
        assert_eq!(result.code.counter, Some(counter as u64));
        let state = result.state.unwrap();
        assert!(state.dirty);
        assert_eq!(state.revision, revision + counter as u64 + 1);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(
            entry.get("HmacOtp-Counter"),
            Some((counter + 1).to_string().as_str())
        );
        assert!(entry.fields["HmacOtp-Counter"].is_protected());
        assert_eq!(entry.history, history);
        let wire = serde_json::to_string(&state).unwrap();
        assert!(!wire.contains("12345678901234567890"));
        assert!(wire.contains("ordinary label"));
    }
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-match.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .get("HmacOtp-Counter"),
        Some("2")
    );
    assert_eq!(
        session.require_db().unwrap().entry(id).unwrap().history,
        history
    );
    session.close();
}

#[test]
fn otp_native_explicit_kinds_consume_hotp_once_and_totp_preserves_session() {
    let (_dir, mut session, id) = fixture();
    add_seeds(&mut session, id);
    session.save().unwrap();
    let before = session.require_db().unwrap().clone();
    let meta = (session.dirty, session.revision, session.modified_at.clone());
    let (context, state) = session
        .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Totp)
        .unwrap();
    assert!(state.is_none());
    assert_eq!(context.password.len(), 6);
    assert!(
        context.username.is_empty()
            && context.title.is_empty()
            && context.url.is_empty()
            && context.notes.is_empty()
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        meta
    );
    let (context, state) = session
        .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Hotp)
        .unwrap();
    assert_eq!(context.password, "755224");
    assert!(state.unwrap().dirty);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .get("HmacOtp-Counter"),
        Some("1")
    );
    let spec = helpers::parse_entry_otp_spec_for_kind(
        &session.require_db().unwrap().entry(id).unwrap(),
        OtpKind::Totp,
    )
    .unwrap();
    assert_eq!(spec.kind, OtpKind::Totp);
    session.close();
}

#[test]
fn otp_native_snapshot_refusal_restores_database_cache_metadata_and_retries_same_code() {
    for advanced in [false, true] {
        let (_dir, mut session, id) = fixture();
        add_seeds(&mut session, id);
        session.save().unwrap();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let meta = (session.dirty, session.revision, session.modified_at.clone());
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let path = session.path.take();
        if advanced {
            assert!(session
                .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Hotp)
                .is_err());
        } else {
            assert!(session.totp_code_with_state(&id.to_string()).is_err());
        }
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            meta
        );
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
        session.path = path;
        assert_eq!(
            session
                .totp_code_with_state(&id.to_string())
                .unwrap()
                .code
                .code,
            "755224"
        );
        session.close();
    }
}

#[test]
fn otp_native_readonly_overflow_and_disabled_actions_do_not_consume() {
    let (_dir, mut session, id) = fixture();
    add_seeds(&mut session, id);
    session.save().unwrap();
    session.save_failures = 3;
    let before = session.require_db().unwrap().clone();
    assert!(session.totp_code_with_state(&id.to_string()).is_err());
    assert!(session
        .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Hotp)
        .is_err());
    assert!(session
        .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Totp)
        .is_ok());
    assert_eq!(session.require_db().unwrap(), &before);
    session.save_failures = 0;
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected("HmacOtp-Counter", u64::MAX.to_string());
    let before = session.require_db().unwrap().clone();
    assert!(session.totp_code_with_state(&id.to_string()).is_err());
    assert!(session
        .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Hotp)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .autotype = Some(AutoType {
        enabled: false,
        ..Default::default()
    });
    assert!(session
        .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Totp)
        .is_err());
    assert!(session
        .prepare_otp_autotype("invalid", AutoTypeOtpKind::Totp)
        .is_err());
    session.close();
    assert!(session.totp_code_with_state(&id.to_string()).is_err());
}

#[test]
fn otp_native_picker_columns_project_raw_bounded_comments_and_do_not_read_password() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected(FIELD_PASSWORD, "must never appear");
        entry.set_unprotected(FIELD_NOTES, "line\nnext");
        entry.autotype = Some(AutoType {
            enabled: true,
            default_sequence: Some(
                "{USERNAME}{C:ordinary}{C:!use {REF:P@I:invalid}}{TAB}{PASSWORD}".into(),
            ),
            ..Default::default()
        });
    }
    for mask in 0..=127u32 {
        let action = session
            .prepare_global_autotype_with_columns(
                "Synthetic-login",
                &AutoTypeMatchingSettings {
                    always_show_selection: true,
                    ..Default::default()
                },
                "synthetic-owner",
                AutoTypeMode::Default,
                mask,
            )
            .unwrap();
        let AutoTypeAction::Pick(request) = action else {
            panic!("forced picker expected")
        };
        let candidate = &request.candidates[0];
        assert_eq!(candidate.username.is_empty(), mask & 2 == 0);
        assert_eq!(candidate.url.is_some(), mask & 8 != 0);
        assert_eq!(candidate.notes.is_some(), mask & 16 != 0);
        assert_eq!(candidate.sequence.is_some(), mask & 32 != 0);
        assert_eq!(candidate.comments.is_some(), mask & 64 != 0);
        if mask & 64 != 0 {
            assert_eq!(candidate.comments.as_deref(), Some("use {REF:P@I:invalid}"));
        }
        if mask & 32 != 0 {
            assert_eq!(
                candidate.sequence.as_ref().unwrap().contains("{C:"),
                mask & 64 == 0
            );
        }
        assert!(!serde_json::to_string(candidate)
            .unwrap()
            .contains("must never appear"));
    }
    session.close();
}

#[test]
fn otp_native_snapshot_refusal_preserves_the_external_reload_offer_and_token() {
    use super::file_reload::{check_file, reload_file};
    for advanced in [false, true] {
        let (dir, mut session, id) = fixture();
        add_seeds(&mut session, id);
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
        let path = session.path.take();
        if advanced {
            assert!(session
                .prepare_otp_autotype(&id.to_string(), AutoTypeOtpKind::Hotp)
                .is_err());
        } else {
            assert!(session.totp_code_with_state(&id.to_string()).is_err());
        }
        assert_eq!(session.require_db().unwrap(), &before);
        assert!(session.pending_file_reload.is_some());
        session.path = path;
        session.apply_file_reload(&token).unwrap();
        assert_eq!(
            session.require_db().unwrap().root().name,
            "Synthetic external"
        );
        assert_eq!(
            session
                .totp_code_with_state(&id.to_string())
                .unwrap()
                .code
                .code,
            "755224"
        );
        session.close();
    }
}

#[test]
fn otp_native_legacy_consumption_and_totp_reads_keep_the_original_contract() {
    let (_dir, mut session, id) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_HMAC_OTP, "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ::0");
    session.mark_dirty();
    session.save().unwrap();
    assert_eq!(
        session
            .totp_code_with_state(&id.to_string())
            .unwrap()
            .code
            .code,
        "755224"
    );
    assert!(session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .get(FIELD_HMAC_OTP)
        .unwrap()
        .ends_with("::1"));
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .fields
        .remove(FIELD_HMAC_OTP);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected("TimeOtp-Secret", "12345678901234567890");
    session.mark_dirty();
    session.save().unwrap();
    let before = session.require_db().unwrap().clone();
    let meta = (session.dirty, session.revision, session.modified_at.clone());
    let result = session.totp_code_with_state(&id.to_string()).unwrap();
    assert!(result.state.is_none());
    assert_eq!(result.code.kind, "totp");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        meta
    );
    session.close();
}

#[test]
fn otp_native_all_official_seed_fields_are_masked_in_current_and_history_snapshots() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        for prefix in ["HmacOtp-", "TimeOtp-"] {
            for suffix in ["Secret", "Secret-Hex", "Secret-Base32", "Secret-Base64"] {
                entry.set_unprotected(format!("{prefix}{suffix}"), "synthetic-hidden-seed");
            }
        }
        entry.set_unprotected("TimeOtp-Secret-label", "ordinary-label");
        entry.history = Some(keepass::db::History::from_entries(vec![(*entry).clone()]));
    }
    session.mark_dirty();
    let state = session.snapshot().unwrap();
    assert!(!serde_json::to_string(&state)
        .unwrap()
        .contains("synthetic-hidden-seed"));
    let wire = serde_json::to_string(&session.get_entry_history(&id.to_string()).unwrap()).unwrap();
    assert!(!wire.contains("synthetic-hidden-seed"));
    assert!(wire.contains("ordinary-label"));
    session.close();
}

#[test]
fn otp_native_all_eight_fixed_recipes_keep_terminal_credentials_literal() {
    use crate::platform::autotype::{parse_sequence, AutotypeToken, SpecialKey};
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected(FIELD_USERNAME, "synthetic{ENTER}");
        entry.set_protected(FIELD_PASSWORD, "synthetic{TAB}");
    }
    for (sequence, fields, tabs, enter) in [
        ("{USERNAME}", 0, 0, false),
        ("{USERNAME}{ENTER}", 0, 0, true),
        ("{PASSWORD}", 1, 0, false),
        ("{PASSWORD}{ENTER}", 1, 0, true),
        ("{USERNAME}{TAB}{PASSWORD}", 2, 1, false),
        ("{USERNAME}{TAB}{PASSWORD}{ENTER}", 2, 1, true),
        ("{USERNAME}{TAB}{TAB}{PASSWORD}", 2, 2, false),
        ("{USERNAME}{TAB}{TAB}{PASSWORD}{ENTER}", 2, 2, true),
    ] {
        let (expanded, context) = session
            .prepare_manual_autotype(&id.to_string(), Some(sequence))
            .unwrap();
        let mut expected = Vec::new();
        if fields != 1 {
            expected.push(AutotypeToken::Text("synthetic{ENTER}".into()));
        } else {
            assert!(context.username.is_empty());
        }
        for _ in 0..tabs {
            expected.push(AutotypeToken::Key(SpecialKey::Tab));
        }
        if fields != 0 {
            expected.push(AutotypeToken::Text("synthetic{TAB}".into()));
        } else {
            assert!(context.password.is_empty());
        }
        if enter {
            expected.push(AutotypeToken::Key(SpecialKey::Enter));
        }
        assert_eq!(parse_sequence(&expanded, &context).unwrap(), expected);
    }
    session.close();
}
