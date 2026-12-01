use super::autotype_matching::{
    AutoTypeRequestKind, PendingAutoTypeRequest, DEFAULT_SEQUENCE, MANUAL_DEFAULT_SEQUENCE,
    PASSWORD_SEQUENCE,
};
use super::autotype_matching_tests::fixture;
use super::*;
use crate::config::AutoTypeMatchingSettings;
use crate::platform::autotype::{parse_sequence, AutotypeContext, AutotypeToken, SpecialKey};
use keepass::db::{AutoType, AutoTypeAssociation, Times};

fn literal_context() -> AutotypeContext {
    AutotypeContext {
        username: "synthetic-user".into(),
        password: "synthetic-secret".into(),
        title: "Synthetic-login".into(),
        url: "https://www.login.example/path".into(),
        notes: String::new(),
        password_reference_used: false,
    }
}

fn assert_prepared_output(
    prepared: (String, AutotypeContext),
    raw: &str,
    fields: &AutotypeContext,
    expected: Vec<AutotypeToken>,
) {
    // An empty raw field produces no terminal text after native compilation.
    let raw_output: Vec<_> = parse_sequence(raw, fields)
        .unwrap()
        .into_iter()
        .filter(|token| !matches!(token, AutotypeToken::Text(text) if text.is_empty()))
        .collect();
    assert_eq!(raw_output, expected);
    assert_eq!(parse_sequence(&prepared.0, &prepared.1).unwrap(), expected);
}

fn forced() -> AutoTypeMatchingSettings {
    AutoTypeMatchingSettings {
        always_show_selection: true,
        ..Default::default()
    }
}

fn request(session: &mut VaultSession, window: &str, mode: AutoTypeMode) -> String {
    match session
        .prepare_global_autotype_with_mode(window, &forced(), "synthetic-owner", mode)
        .unwrap()
    {
        AutoTypeAction::Pick(request) => {
            let wire = serde_json::to_value(&request).unwrap();
            assert_eq!(wire["sessionId"], "synthetic-owner");
            assert_eq!(wire["requestId"], request.request_id);
            assert_eq!(
                uuid::Uuid::parse_str(&request.request_id)
                    .unwrap()
                    .get_version_num(),
                4
            );
            request.request_id
        }
        _ => panic!("forced dispatch must produce a request"),
    }
}

#[test]
fn autotype_dispatch_password_only_resolves_no_other_fields_and_never_reparses_terminal_text() {
    let (_dir, mut session, id) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        entry.set_unprotected(FIELD_USERNAME, "{REF:U@I:invalid}");
        entry.set_protected(FIELD_PASSWORD, "synthetic{ENTER}{REF:P@I:invalid}");
    }
    for via_picker in [false, true] {
        let (sequence, context) = if via_picker {
            let token = request(&mut session, "Synthetic-login", AutoTypeMode::Password);
            session
                .prepare_autotype_pick(&id.to_string(), &forced(), &token)
                .unwrap()
        } else {
            match session
                .prepare_global_autotype_with_mode(
                    "Synthetic-login",
                    &Default::default(),
                    "synthetic-owner",
                    AutoTypeMode::Password,
                )
                .unwrap()
            {
                AutoTypeAction::Run(sequence, context) => (sequence, context),
                _ => panic!("one unforced candidate must run"),
            }
        };
        assert_eq!(sequence, PASSWORD_SEQUENCE);
        assert!(
            context.username.is_empty()
                && context.title.is_empty()
                && context.url.is_empty()
                && context.notes.is_empty()
        );
        assert_eq!(
            parse_sequence(&sequence, &context).unwrap(),
            vec![AutotypeToken::Text(
                "synthetic{ENTER}{REF:P@I:invalid}".into()
            )]
        );
    }
    assert!(session
        .prepare_manual_autotype(&id.to_string(), None)
        .is_err());
    assert!(session
        .prepare_manual_autotype(&id.to_string(), Some(PASSWORD_SEQUENCE))
        .is_ok());
}

#[test]
fn autotype_dispatch_password_mode_survives_many_and_zero_candidate_selection() {
    let (_dir, mut session, id) = fixture();
    let second = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(second)
        .unwrap()
        .set_unprotected(FIELD_TITLE, "Synthetic-login");
    let token = match session
        .prepare_global_autotype_with_mode(
            "Synthetic-login",
            &Default::default(),
            "owner",
            AutoTypeMode::Password,
        )
        .unwrap()
    {
        AutoTypeAction::Pick(request) => {
            assert_eq!(request.candidates.len(), 2);
            request.request_id
        }
        _ => panic!("multiple matches require selection"),
    };
    assert_eq!(
        session
            .prepare_autotype_pick(&id.to_string(), &Default::default(), &token)
            .unwrap()
            .0,
        PASSWORD_SEQUENCE
    );
    let empty = request(&mut session, "no match", AutoTypeMode::Password);
    assert_eq!(
        session
            .prepare_autotype_pick(&id.to_string(), &forced(), &empty)
            .unwrap_err(),
        "条目不再匹配自动填充目标"
    );
    assert!(session.pending_autotype.is_none());
}

#[test]
fn autotype_dispatch_stale_and_wrong_kind_requests_cannot_consume_new_request() {
    let (_dir, mut session, id) = fixture();
    let old = request(&mut session, "Synthetic-login", AutoTypeMode::Default);
    let new = request(&mut session, "Synthetic-login", AutoTypeMode::Password);
    assert_ne!(old, new);
    assert!(session
        .prepare_autotype_pick(&id.to_string(), &forced(), &old)
        .unwrap_err()
        .contains("已替换"));
    assert!(session
        .prepare_selected_autotype(&id.to_string(), &new, &forced())
        .unwrap_err()
        .contains("已替换"));
    assert_eq!(session.pending_autotype.as_ref().unwrap().id, new);
    assert_eq!(
        session
            .prepare_autotype_pick(&id.to_string(), &forced(), &new)
            .unwrap()
            .0,
        PASSWORD_SEQUENCE
    );
    assert!(session
        .prepare_autotype_pick(&id.to_string(), &forced(), &new)
        .unwrap_err()
        .contains("没有待处理"));
    let selected = session
        .prepare_selected_autotype_request("external", "owner")
        .unwrap();
    assert!(session
        .prepare_autotype_pick(&id.to_string(), &forced(), &selected.request_id)
        .unwrap_err()
        .contains("已替换"));
    assert!(session
        .prepare_selected_autotype(&id.to_string(), &selected.request_id, &forced())
        .is_ok());
}

#[test]
fn autotype_dispatch_expiry_close_and_manual_dispatch_invalidate_pending_requests() {
    let (_dir, mut session, id) = fixture();
    for kind in [AutoTypeRequestKind::Match, AutoTypeRequestKind::Selected] {
        let pending = PendingAutoTypeRequest::new("Synthetic-login", AutoTypeMode::Default, kind);
        let lifetime = pending
            .expires
            .duration_since(std::time::Instant::now())
            .as_secs();
        assert!((if kind == AutoTypeRequestKind::Match {
            118..=120
        } else {
            8..=10
        })
        .contains(&lifetime));
        let token = pending.id.clone();
        session.pending_autotype = Some(pending);
        session.pending_autotype.as_mut().unwrap().expires = std::time::Instant::now();
        let result = if kind == AutoTypeRequestKind::Match {
            session.prepare_autotype_pick(&id.to_string(), &forced(), &token)
        } else {
            session.prepare_selected_autotype(&id.to_string(), &token, &forced())
        };
        assert!(result.unwrap_err().contains("已过期"));
        assert!(session.pending_autotype.is_none());
    }
    request(&mut session, "Synthetic-login", AutoTypeMode::Password);
    session
        .prepare_manual_autotype(&id.to_string(), None)
        .unwrap();
    assert!(session.pending_autotype.is_none());
    request(&mut session, "Synthetic-login", AutoTypeMode::Password);
    session.close();
    assert!(session.pending_autotype.is_none());
    assert!(session
        .prepare_manual_autotype(&id.to_string(), Some(PASSWORD_SEQUENCE))
        .is_err());
    assert!(session
        .prepare_selected_autotype_request("external", "owner")
        .is_err());
}

#[test]
fn autotype_dispatch_manual_honors_saved_entry_and_ancestor_sequences_with_no_submit_fallback() {
    let (dir, mut session, id) = fixture();
    let fields = literal_context();
    let parent = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .parent()
        .id();
    assert_prepared_output(
        session
            .prepare_manual_autotype(&id.to_string(), None)
            .unwrap(),
        MANUAL_DEFAULT_SEQUENCE,
        &fields,
        vec![
            AutotypeToken::Text("synthetic-user".into()),
            AutotypeToken::Key(SpecialKey::Tab),
            AutotypeToken::Text("synthetic-secret".into()),
        ],
    );
    session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .default_autotype_sequence = Some("{TITLE}".into());
    assert_prepared_output(
        session
            .prepare_manual_autotype(&id.to_string(), None)
            .unwrap(),
        "{TITLE}",
        &fields,
        vec![AutotypeToken::Text("Synthetic-login".into())],
    );
    session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .default_autotype_sequence = Some("{URL}".into());
    assert_prepared_output(
        session
            .prepare_manual_autotype(&id.to_string(), None)
            .unwrap(),
        "{URL}",
        &fields,
        vec![AutotypeToken::Text("https://www.login.example/path".into())],
    );
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .autotype = Some(AutoType {
        enabled: true,
        default_sequence: Some("{USERNAME}{ENTER}".into()),
        ..Default::default()
    });
    assert_prepared_output(
        session
            .prepare_manual_autotype(&id.to_string(), None)
            .unwrap(),
        "{USERNAME}{ENTER}",
        &fields,
        vec![
            AutotypeToken::Text("synthetic-user".into()),
            AutotypeToken::Key(SpecialKey::Enter),
        ],
    );
    assert_prepared_output(
        session
            .prepare_manual_autotype(&id.to_string(), Some("{NOTES}"))
            .unwrap(),
        "{NOTES}",
        &fields,
        Vec::new(),
    );
    session.mark_dirty();
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-match.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_prepared_output(
        session
            .prepare_manual_autotype(&id.to_string(), None)
            .unwrap(),
        "{USERNAME}{ENTER}",
        &fields,
        vec![
            AutotypeToken::Text("synthetic-user".into()),
            AutotypeToken::Key(SpecialKey::Enter),
        ],
    );
}

#[test]
fn autotype_dispatch_selected_uses_captured_association_without_heuristic_or_expiry_filtering() {
    let (_dir, mut session, id) = fixture();
    let fields = literal_context();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        entry.times.expires = Some(true);
        entry.times.expiry = Some(Times::epoch());
        entry.autotype = Some(AutoType {
            enabled: true,
            default_sequence: Some("{TITLE}".into()),
            associations: vec![AutoTypeAssociation {
                window: "External*".into(),
                sequence: "{URL}".into(),
            }],
            ..Default::default()
        });
    }
    for (window, raw, text) in [
        (
            "External browser",
            "{URL}",
            "https://www.login.example/path",
        ),
        ("unrelated", "{TITLE}", "Synthetic-login"),
    ] {
        let request = session
            .prepare_selected_autotype_request(window, "owner")
            .unwrap();
        let wire = serde_json::to_value(&request).unwrap();
        assert_eq!(wire.as_object().unwrap().len(), 2);
        assert_prepared_output(
            session
                .prepare_selected_autotype(
                    &id.to_string(),
                    &request.request_id,
                    &Default::default(),
                )
                .unwrap(),
            raw,
            &fields,
            vec![AutotypeToken::Text(text.into())],
        );
    }
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .autotype = None;
    let request = session
        .prepare_selected_autotype_request("unrelated", "owner")
        .unwrap();
    assert_prepared_output(
        session
            .prepare_selected_autotype(&id.to_string(), &request.request_id, &Default::default())
            .unwrap(),
        DEFAULT_SEQUENCE,
        &fields,
        vec![
            AutotypeToken::Text("synthetic-user".into()),
            AutotypeToken::Key(SpecialKey::Tab),
            AutotypeToken::Text("synthetic-secret".into()),
            AutotypeToken::Key(SpecialKey::Enter),
        ],
    );
    for invalid in [" ".to_owned(), "x".repeat(4097)] {
        assert!(session
            .prepare_selected_autotype_request(&invalid, "owner")
            .is_err());
        assert!(session.pending_autotype.is_none());
    }
}

#[test]
fn autotype_dispatch_disabled_inheritance_blocks_every_mode_before_credential_resolution() {
    let (_dir, mut session, id) = fixture();
    let parent = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .parent()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "{REF:P@I:invalid}");
    for entry_disabled in [false, true] {
        session
            .require_db_mut()
            .unwrap()
            .group_mut(parent)
            .unwrap()
            .enable_autotype = Some(!entry_disabled);
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .autotype = Some(AutoType {
            enabled: entry_disabled,
            ..Default::default()
        });
        for sequence in [None, Some(PASSWORD_SEQUENCE), Some("{USERNAME}")] {
            assert_eq!(
                session
                    .prepare_manual_autotype(&id.to_string(), sequence)
                    .unwrap_err(),
                "条目自动填充已禁用"
            );
        }
        let request = session
            .prepare_selected_autotype_request("external", "owner")
            .unwrap();
        assert_eq!(
            session
                .prepare_selected_autotype(
                    &id.to_string(),
                    &request.request_id,
                    &Default::default()
                )
                .unwrap_err(),
            "条目自动填充已禁用"
        );
        assert!(session.pending_autotype.is_none());
    }
}

#[test]
fn autotype_dispatch_official_library_oracle_confirms_enabled_inheritance_and_saved_sequence_order()
{
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/autotype-dispatch-oracle.json"
    ))
    .unwrap();
    let (_dir, mut session, id) = fixture();
    let parent = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .parent()
        .id();
    assert_eq!(oracle["cases"].as_array().unwrap().len(), 180);
    for case in oracle["cases"].as_array().unwrap() {
        {
            let db = session.require_db_mut().unwrap();
            {
                let mut root = db.root_mut();
                root.enable_autotype = case["rootEnabled"].as_bool();
                root.default_autotype_sequence =
                    Some(case["rootSequence"].as_str().unwrap().into());
            }
            {
                let mut group = db.group_mut(parent).unwrap();
                group.enable_autotype = case["parentEnabled"].as_bool();
                group.default_autotype_sequence =
                    Some(case["parentSequence"].as_str().unwrap().into());
            }
            let mut entry = db.entry_mut(id).unwrap();
            entry.set_unprotected(FIELD_USERNAME, case["username"].as_str().unwrap());
            entry.autotype = Some(AutoType {
                enabled: case["entryEnabled"].as_bool().unwrap(),
                default_sequence: Some(case["entrySequence"].as_str().unwrap().into()),
                ..Default::default()
            });
        }
        let enabled = case["enabled"].as_bool().unwrap();
        let expected = case["sequence"].as_str().unwrap();
        assert_eq!(
            session
                .resolve_autotype_sequence_for_window(&id.to_string(), "external")
                .unwrap()
                .as_deref(),
            if enabled { Some(expected) } else { None }
        );
        let manual = session.prepare_manual_autotype(&id.to_string(), None);
        if enabled {
            let raw = if expected == DEFAULT_SEQUENCE {
                MANUAL_DEFAULT_SEQUENCE
            } else {
                expected
            };
            let mut fields = literal_context();
            fields.username = case["username"].as_str().unwrap().into();
            let output = match raw {
                MANUAL_DEFAULT_SEQUENCE => {
                    let mut output = Vec::new();
                    if !fields.username.is_empty() {
                        output.push(AutotypeToken::Text(fields.username.clone()));
                    }
                    output.push(AutotypeToken::Key(SpecialKey::Tab));
                    output.push(AutotypeToken::Text("synthetic-secret".into()));
                    output
                }
                "{TITLE}" => vec![AutotypeToken::Text("Synthetic-login".into())],
                "{URL}" => vec![AutotypeToken::Text("https://www.login.example/path".into())],
                "{PASSWORD}{ENTER}" => vec![
                    AutotypeToken::Text("synthetic-secret".into()),
                    AutotypeToken::Key(SpecialKey::Enter),
                ],
                "{USERNAME}" if fields.username.is_empty() => Vec::new(),
                "{USERNAME}" => vec![AutotypeToken::Text(fields.username.clone())],
                _ => panic!("unexpected official oracle sequence"),
            };
            assert_prepared_output(manual.unwrap(), raw, &fields, output);
        } else {
            assert_eq!(manual.unwrap_err(), "条目自动填充已禁用");
        }
    }
}
