use super::*;
use crate::config::AutoTypeMatchingSettings;
use crate::platform::autotype::{parse_sequence, AutotypeContext, AutotypeToken, SpecialKey};
use keepass::db::{AutoType, AutoTypeAssociation, EntryId, Times};

fn assert_default_output(sequence: &str, context: &AutotypeContext) {
    let fields = AutotypeContext {
        username: "synthetic-user".into(),
        password: "synthetic-secret".into(),
        title: String::new(),
        url: String::new(),
        notes: String::new(),
        password_reference_used: false,
    };
    let expected = vec![
        AutotypeToken::Text("synthetic-user".into()),
        AutotypeToken::Key(SpecialKey::Tab),
        AutotypeToken::Text("synthetic-secret".into()),
        AutotypeToken::Key(SpecialKey::Enter),
    ];
    assert_eq!(
        parse_sequence(autotype_matching::DEFAULT_SEQUENCE, &fields).unwrap(),
        expected
    );
    assert_eq!(parse_sequence(sequence, context).unwrap(), expected);
    assert!(context.username.is_empty() && context.password.is_empty());
}

pub(super) fn fixture() -> (tempfile::TempDir, VaultSession, EntryId) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = VaultSession::default();
    session
        .create(
            &dir.path().join("synthetic-match.kdbx"),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    let db = session.require_db_mut().unwrap();
    db.root_mut().tags = vec!["RootTag".into()];
    let parent = db.root_mut().add_group().id();
    db.group_mut(parent).unwrap().tags = vec!["InheritedTag".into()];
    let id = db.group_mut(parent).unwrap().add_entry().id();
    let mut entry = db.entry_mut(id).unwrap();
    entry.set_unprotected(FIELD_TITLE, "Synthetic-login");
    entry.set_unprotected(FIELD_USERNAME, "synthetic-user");
    entry.set_protected(FIELD_PASSWORD, "synthetic-secret");
    entry.set_unprotected(FIELD_URL, "https://www.login.example/path");
    entry.tags = vec!["OwnTag".into()];
    session.mark_dirty();
    (dir, session, id)
}

fn ids(session: &VaultSession, window: &str, options: &AutoTypeMatchingSettings) -> Vec<String> {
    session
        .autotype_match_candidates_with_options(window, options)
        .unwrap_or_else(|error| {
            assert_eq!(error, "没有找到匹配的条目");
            Vec::new()
        })
        .into_iter()
        .map(|candidate| candidate.uuid)
        .collect()
}

fn pick(
    session: &mut VaultSession,
    uuid: &str,
    options: &AutoTypeMatchingSettings,
) -> Result<(String, crate::platform::autotype::AutotypeContext), String> {
    let request_id = session
        .pending_autotype
        .as_ref()
        .map(|pending| pending.id.clone())
        .unwrap_or_default();
    session.prepare_autotype_pick(uuid, options, &request_id)
}

#[test]
fn autotype_matching_official_source_and_library_oracle_covers_window_filters_and_hosts() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/autotype-matching-oracle.json"
    ))
    .unwrap();
    for case in oracle["windows"].as_array().unwrap() {
        let pattern = case["pattern"].as_str().unwrap();
        let window = case["window"].as_str().unwrap();
        let dashes = case["normalizeDashes"].as_bool().unwrap();
        // The source oracle executes Windows/.NET ordinal comparison. Other
        // OS Unicode folding is a separately unverified runtime boundary.
        if !cfg!(windows) && (!pattern.is_ascii() || !window.is_ascii()) {
            continue;
        }
        assert_eq!(
            autotype_matching::window_matches(pattern, window, dashes),
            case["expected"].as_bool().unwrap(),
            "pattern={pattern},window={window},dashes={dashes}"
        );
    }
    for case in oracle["hosts"].as_array().unwrap() {
        assert_eq!(
            autotype_matching::host_text(case["url"].as_str().unwrap()),
            case["expected"].as_str().unwrap()
        );
    }
    assert!(
        !autotype_matching::window_matches("//(a)\\1//", "aa", true),
        "unsupported .NET-only regex must fail closed"
    );
    assert!(!autotype_matching::window_matches(
        &"x".repeat(4097),
        "x",
        true
    ));
    assert!(!autotype_matching::window_matches(
        "*",
        &"x".repeat(4097),
        true
    ));
}

#[test]
fn autotype_matching_all_options_control_title_url_host_tags_and_dashes_without_mutation() {
    let (_dir, session, id) = fixture();
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    for mask in 0..128 {
        let options = AutoTypeMatchingSettings {
            match_title: mask & 1 != 0,
            match_url: mask & 2 != 0,
            match_host: mask & 4 != 0,
            match_tags: mask & 8 != 0,
            normalize_dashes: mask & 16 != 0,
            allow_expired: mask & 32 != 0,
            always_show_selection: mask & 64 != 0,
        };
        for (window, expected) in [
            ("Synthetic-login - browser", options.match_title),
            (
                "browser HTTPS://WWW.LOGIN.EXAMPLE/PATH",
                options.match_url || options.match_host,
            ),
            ("browser login.example", options.match_host),
            ("OwnTag - browser", options.match_tags),
            ("InheritedTag - browser", options.match_tags),
            ("RootTag - browser", options.match_tags),
            (
                "Synthetic—login - browser",
                options.match_title && options.normalize_dashes,
            ),
            ("unrelated window", false),
        ] {
            assert_eq!(
                ids(&session, window, &options).contains(&id.to_string()),
                expected,
                "mask={mask},window={window}"
            );
        }
    }
    assert!(session.require_db().unwrap() == &before);
    assert_eq!(session.revision, revision);
}

#[test]
fn autotype_matching_associations_are_independent_exact_and_use_the_matching_dash_policy() {
    let (_dir, mut session, id) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .autotype = Some(AutoType {
        enabled: true,
        default_sequence: None,
        data_transfer_obfuscation: keepass::db::DataTransferObfuscation::None,
        associations: vec![
            AutoTypeAssociation {
                window: " Different-window ".into(),
                sequence: "{PASSWORD}".into(),
            },
            AutoTypeAssociation {
                window: "//^Synthetic [0-9]+$//".into(),
                sequence: "{USERNAME}".into(),
            },
        ],
    });
    let options = AutoTypeMatchingSettings {
        match_title: false,
        ..AutoTypeMatchingSettings::default()
    };
    assert_eq!(
        ids(&session, "Different—window", &options),
        vec![id.to_string()]
    );
    assert!(ids(&session, "Other Different-window title", &options).is_empty());
    assert_eq!(
        session
            .resolve_autotype_sequence_for_window_with_options(
                &id.to_string(),
                "Different—window",
                &options
            )
            .unwrap()
            .as_deref(),
        Some("{PASSWORD}")
    );
    let strict = AutoTypeMatchingSettings {
        normalize_dashes: false,
        ..options.clone()
    };
    assert!(ids(&session, "Different—window", &strict).is_empty());
    assert_eq!(ids(&session, "SYNTHETIC 42", &strict), vec![id.to_string()]);
    assert_eq!(
        session
            .resolve_autotype_sequence_for_window_with_options(
                &id.to_string(),
                "SYNTHETIC 42",
                &strict
            )
            .unwrap()
            .as_deref(),
        Some("{USERNAME}")
    );
}

#[test]
fn autotype_matching_expiry_boundary_and_existing_group_bin_and_website_vetoes_are_preserved() {
    let (_dir, mut session, id) = fixture();
    let now = Times::now();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        entry.times.expires = Some(true);
        entry.times.expiry = Some(now);
    }
    let mut scored = Vec::new();
    autotype_matching::walk(
        session.require_db().unwrap().root(),
        None,
        "Synthetic-login",
        &AutoTypeMatchingSettings::default(),
        now,
        &mut scored,
        true,
    );
    assert!(scored.is_empty());
    let allow = AutoTypeMatchingSettings {
        allow_expired: true,
        ..AutoTypeMatchingSettings::default()
    };
    assert_eq!(
        ids(&session, "Synthetic-login", &allow),
        vec![id.to_string()]
    );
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
        .group_mut(parent)
        .unwrap()
        .enable_autotype = Some(false);
    assert!(ids(&session, "Synthetic-login", &allow).is_empty());
    session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .enable_autotype = Some(true);
    session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .enable_searching = Some(false);
    assert!(ids(&session, "Synthetic-login", &allow).is_empty());
    session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .enable_searching = Some(true);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_WEBSITE_RULES, "synthetic-unparsed-policy");
    assert!(ids(&session, "Synthetic-login", &allow).is_empty());
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .fields
        .remove(FIELD_WEBSITE_RULES);
    session.delete_entry(&id.to_string()).unwrap();
    assert!(ids(&session, "Synthetic-login", &allow).is_empty());
}

#[test]
fn autotype_matching_global_run_default_sequence_and_forced_one_zero_many_selection_share_real_preparation(
) {
    let (_dir, mut session, id) = fixture();
    let options = AutoTypeMatchingSettings::default();
    let revision = session.revision;
    match session
        .prepare_global_autotype("Synthetic-login", &options, "synthetic-owner")
        .unwrap()
    {
        AutoTypeAction::Run(sequence, context) => {
            assert_default_output(&sequence, &context);
        }
        _ => panic!("single unforced match should run"),
    }
    let force = AutoTypeMatchingSettings {
        always_show_selection: true,
        ..options.clone()
    };
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(
            FIELD_PASSWORD,
            format!("{{REF:P@I:{}}}", id.uuid().simple()),
        );
    for (window, count) in [("Synthetic-login", 1), ("no match", 0)] {
        match session
            .prepare_global_autotype(window, &force, "synthetic-owner")
            .unwrap()
        {
            AutoTypeAction::Pick(request) => {
                assert_eq!(request.session_id, "synthetic-owner");
                assert_eq!(request.candidates.len(), count);
                assert!(request
                    .candidates
                    .iter()
                    .all(|candidate| candidate.session_id == "synthetic-owner"));
            }
            _ => panic!("forced matching must not read credentials or run"),
        }
    }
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
    match session
        .prepare_global_autotype("Synthetic-login", &options, "synthetic-owner")
        .unwrap()
    {
        AutoTypeAction::Pick(request) => assert_eq!(request.candidates.len(), 2),
        _ => panic!("many matches require selection"),
    }
    assert_eq!(session.revision, revision);
}

#[test]
fn autotype_matching_picker_rechecks_current_policy_before_credentials_and_consumes_request_once() {
    let (_dir, mut session, id) = fixture();
    let force = AutoTypeMatchingSettings {
        always_show_selection: true,
        ..AutoTypeMatchingSettings::default()
    };
    session
        .prepare_global_autotype("Synthetic-login", &force, "synthetic-owner")
        .unwrap();
    let (sequence, context) = pick(&mut session, &id.to_string(), &force).unwrap();
    assert_default_output(&sequence, &context);
    assert!(pick(&mut session, &id.to_string(), &force)
        .unwrap_err()
        .contains("没有待处理"));
    session
        .prepare_global_autotype("Synthetic-login", &force, "synthetic-owner")
        .unwrap();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(
            FIELD_PASSWORD,
            format!("{{REF:P@I:{}}}", id.uuid().simple()),
        );
    let disabled = AutoTypeMatchingSettings {
        match_title: false,
        ..force.clone()
    };
    assert_eq!(
        pick(&mut session, &id.to_string(), &disabled).unwrap_err(),
        "条目不再匹配自动填充目标"
    );
    session
        .prepare_global_autotype("Synthetic-login", &force, "synthetic-owner")
        .unwrap();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        entry.times.expires = Some(true);
        entry.times.expiry = Some(Times::epoch());
    }
    assert_eq!(
        pick(&mut session, &id.to_string(), &force).unwrap_err(),
        "条目不再匹配自动填充目标"
    );
}

#[test]
fn autotype_matching_native_groups_tags_and_associations_survive_kdbx_reopen() {
    let (dir, mut session, id) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .autotype = Some(AutoType {
        enabled: true,
        default_sequence: Some("{USERNAME}".into()),
        data_transfer_obfuscation: keepass::db::DataTransferObfuscation::None,
        associations: vec![AutoTypeAssociation {
            window: "Special*".into(),
            sequence: "{PASSWORD}".into(),
        }],
    });
    let options = AutoTypeMatchingSettings {
        match_tags: true,
        ..AutoTypeMatchingSettings::default()
    };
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
        ids(&session, "Special browser", &options),
        vec![id.to_string()]
    );
    assert_eq!(
        ids(&session, "InheritedTag", &options),
        vec![id.to_string()]
    );
    assert_eq!(
        session
            .resolve_autotype_sequence_for_window_with_options(
                &id.to_string(),
                "Special browser",
                &options
            )
            .unwrap()
            .as_deref(),
        Some("{PASSWORD}")
    );
}
