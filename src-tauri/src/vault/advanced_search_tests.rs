//! Real synthetic database/session tests; no user vault, provider or OS input.
use super::autotype_matching_tests::fixture;
use super::quick_find::Budget;
use super::*;
use crate::config::AdvancedSearchQuery;
use keepass::db::{EntryId, History, Times};
use serde_json::{json, Value};
use std::cell::Cell;
use std::time::{Duration, Instant};

#[test]
fn exact_tag_conditions_use_only_literal_current_own_tags_independent_of_keywords() {
    let (_dir, mut session, id) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        let mut old = (*entry.as_ref()).clone();
        old.tags = vec!["historical".into()];
        old.history = None;
        entry.history = Some(History::from_entries(vec![old]));
        entry.tags = vec![
            "two words".into(),
            "a,b".into(),
            "Case".into(),
            "-tag".into(),
            "back\\slash".into(),
            "a\u{00a0}b".into(),
        ];
    }
    let before = session.require_db().unwrap().clone();
    let state = (session.revision, session.dirty);
    for mode in [
        json!({}),
        json!({"caseSensitive":true}),
        json!({"regex":true}),
        json!({"matchAllTerms":true}),
    ] {
        let mut q = mode;
        q["tags"] = json!("\"two words\" \"a,b\" Case -tag back\\slash \"a\u{00a0}b\"");
        assert!(matches(&session, id, q));
        for missing in [
            "two",
            "words",
            "case",
            "RootTag",
            "InheritedTag",
            "historical",
        ] {
            assert!(
                !matches(
                    &session,
                    id,
                    json!({"tags":missing,"exclude":true,"searchInHistory":true})
                ),
                "{missing}"
            );
        }
    }
    assert!(matches(
        &session,
        id,
        json!({"tags":"Case Case","text":"missing","exclude":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"tags":"Case missing","exclude":true})
    ));
    assert!(session.require_db().unwrap() == &before);
    assert_eq!((session.revision, session.dirty), state);
}

#[test]
fn exact_tag_admission_covers_quotes_all_delimiters_and_utf16_condition_limits_without_database() {
    let valid = [
        "",
        " \t\r\n,;，",
        "\"two words\" a,b;c，d",
        "ab\" c\"d \"open end",
        "\"a,b;c\t，d\" -tag back\\slash",
        "\"\" \"\" alpha alpha",
        "a\u{00a0}b a\u{0085}b",
    ];
    for tags in valid {
        assert!(validate_native_advanced_search(&query(json!({"tags":tags}))).is_ok());
    }
    for tags in [
        "a".repeat(4096),
        "😀".repeat(2048),
        vec!["a"; 128].join(" "),
    ] {
        assert!(validate_native_advanced_search(&query(json!({"tags":tags,"regex":true}))).is_ok());
    }
    for (tags, expected) in [
        ("a".repeat(4097), "ADVANCED_SEARCH_INVALID_QUERY"),
        ("😀".repeat(2048) + "a", "ADVANCED_SEARCH_INVALID_QUERY"),
        ("a\0b".into(), "ADVANCED_SEARCH_INVALID_QUERY"),
        (vec!["a"; 129].join(" "), "ADVANCED_SEARCH_LIMIT"),
    ] {
        for exclude in [false, true] {
            assert_eq!(
                validate_native_advanced_search(&query(
                    json!({"tags":tags,"exclude":exclude,"regex":true})
                ))
                .unwrap_err(),
                expected
            );
        }
    }
}

#[test]
fn exact_tag_member_and_value_bounds_refuse_readonly_without_partial_ids() {
    for tags in [
        vec!["Case".to_owned(); 4097],
        vec!["x".repeat(64 * 1024 + 1), "Case".to_owned()],
    ] {
        let (_dir, mut session, id) = fixture();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .tags = tags;
        let before = session.require_db().unwrap().clone();
        let state = (session.revision, session.dirty);
        assert_eq!(
            error(&session, json!({"tags":"Case","exclude":true})),
            "ADVANCED_SEARCH_LIMIT"
        );
        assert!(session.require_db().unwrap() == &before);
        assert_eq!((session.revision, session.dirty), state);
    }
}

fn query(overrides: Value) -> AdvancedSearchQuery {
    let mut raw = json!({"text":"", "field":"title", "regex":false, "exclude":false});
    raw.as_object_mut()
        .unwrap()
        .extend(overrides.as_object().unwrap().clone());
    serde_json::from_value(raw).unwrap()
}
fn ids(session: &VaultSession, query: &AdvancedSearchQuery) -> Vec<String> {
    session
        .native_advanced_search(query, session.revision, &|| false)
        .unwrap()
        .entry_ids
}
fn matches(session: &VaultSession, id: EntryId, overrides: Value) -> bool {
    ids(session, &query(overrides)).contains(&id.to_string())
}
fn error(session: &VaultSession, overrides: Value) -> String {
    session
        .native_advanced_search(&query(overrides), session.revision, &|| false)
        .err()
        .unwrap()
}

#[test]
fn protected_current_values_stay_native_and_matching_is_read_only() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected(FIELD_PASSWORD, "synthetic-private-password");
        entry.set_protected("Private custom", "synthetic-private-custom");
    }
    let before = session.export_xml_content().unwrap();
    let state = (session.revision, session.dirty);
    assert!(matches(
        &session,
        id,
        json!({"field":"password","text":"private-password"})
    ));
    assert!(matches(
        &session,
        id,
        json!({"field":"custom","text":"private-custom"})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"field":"all","text":"private-password","derefData":true})
    ));
    let wire = serde_json::to_string(
        &session
            .native_advanced_search(
                &query(json!({"field":"password","text":"private-password"})),
                session.revision,
                &|| false,
            )
            .unwrap(),
    )
    .unwrap();
    let object: Value = serde_json::from_str(&wire).unwrap();
    assert_eq!(object.as_object().unwrap().len(), 2);
    assert!(object.get("revision").is_some() && object.get("entryIds").is_some());
    assert!(!wire.contains("private-password") && !wire.contains("private-custom"));
    let snapshot = serde_json::to_string(&session.snapshot().unwrap()).unwrap();
    assert!(!snapshot.contains("private-password") && !snapshot.contains("private-custom"));
    assert_eq!((session.revision, session.dirty), state);
    assert_eq!(session.export_xml_content().unwrap(), before);
}

#[test]
fn terms_span_current_and_history_and_negatives_cover_every_version_before_one_inversion() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut old = (*entry).clone();
        old.history = None;
        old.set_protected(FIELD_PASSWORD, "synthetic-old-beta");
        old.set_unprotected(FIELD_TITLE, "historical-gamma");
        entry.history = Some(History::from_entries(vec![old]));
        entry.set_unprotected(FIELD_TITLE, "current-alpha");
        entry.set_protected(FIELD_PASSWORD, "synthetic-current-secret");
    }
    let base = json!({"fields":["title","password"],"matchAllTerms":true,"searchInHistory":true});
    for (text, invert, expected) in [
        ("alpha beta", false, true),
        ("alpha beta", true, false),
        ("alpha -beta", false, false),
        ("alpha -beta", true, true),
        ("alpha -absent", false, true),
        ("gamma beta", false, true),
    ] {
        let mut q = base.clone();
        q["text"] = text.into();
        q["exclude"] = invert.into();
        assert_eq!(matches(&session, id, q), expected);
    }
    assert!(!matches(
        &session,
        id,
        json!({"fields":["title","password"],"text":"alpha beta","matchAllTerms":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"fields":["title","password"],"text":"alpha beta","searchInHistory":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"fields":["title","password"],"text":"alpha beta","searchInHistory":true,"regex":true})
    ));
}

#[test]
fn historical_self_expands_historical_body_but_ref_reads_current_database_even_same_uuid() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut old = (*entry).clone();
        old.history = None;
        old.set_unprotected(FIELD_USERNAME, "historical-self");
        old.set_unprotected(
            FIELD_TITLE,
            format!("{{USERNAME}}|{{REF:U@I:{}}}", id.uuid().simple()),
        );
        entry.history = Some(History::from_entries(vec![old]));
        entry.set_unprotected(FIELD_USERNAME, "current-target");
        entry.set_unprotected(FIELD_TITLE, "current-title");
    }
    assert!(matches(
        &session,
        id,
        json!({"text":"^historical-self\\|current-target$","regex":true,"searchInHistory":true,"derefData":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"text":"^historical-self\\|historical-self$","regex":true,"searchInHistory":true,"derefData":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"text":"historical-self|current-target","searchInHistory":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"text":"historical-self|current-target","derefData":true})
    ));
}

#[test]
fn postfilters_use_current_entry_and_are_never_inverted_or_taken_from_history() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut old = (*entry).clone();
        old.history = None;
        old.set_unprotected(FIELD_TITLE, "history-only");
        old.set_unprotected(FIELD_FAVORITE, FIELD_FAVORITE_TRUE);
        old.quality_check = true;
        old.tags = vec!["historical-tag".into()];
        old.times.expires = Some(true);
        old.times.expiry = Some(Times::epoch());
        entry.history = Some(History::from_entries(vec![old]));
        entry.fields.remove(FIELD_FAVORITE);
        entry.quality_check = false;
        entry.tags = vec!["current-tag".into()];
        entry.times.expires = Some(false);
        entry.times.expiry = Some(Times::epoch());
    }
    for extra in [
        json!({"onlyFavorites":true}),
        json!({"onlyExpired":true}),
        json!({"requireQualityCheck":true}),
        json!({"tags":"historical-tag"}),
    ] {
        for exclude in [false, true] {
            let mut q = json!({"text":"history-only","searchInHistory":true,"exclude":exclude});
            q.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            assert!(!matches(&session, id, q));
        }
    }
    assert!(matches(
        &session,
        id,
        json!({"text":"history-only","searchInHistory":true,"tags":"current-tag","excludeExpired":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"text":"","exclude":true,"searchInHistory":true,"tags":"current-tag"})
    ));
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .expires = Some(true);
    assert!(!matches(
        &session,
        id,
        json!({"text":"","exclude":true,"excludeExpired":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"text":"","onlyExpired":true,"excludeExpired":true})
    ));
}

#[test]
fn missing_empty_and_explicit_empty_scopes_retain_independent_candidate_semantics() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.fields.clear();
        entry.set_protected("Empty private", "");
    }
    assert!(!matches(
        &session,
        id,
        json!({"field":"password","text":"^$","regex":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"field":"custom","text":"^$","regex":true})
    ));
    assert!(!matches(
        &session,
        id,
        json!({"fields":[],"text":"^$","regex":true,"searchInHistory":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"fields":[],"text":"absent","exclude":true,"searchInHistory":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"fields":[],"text":"","exclude":true,"searchInHistory":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"field":"fieldNames","text":"^Empty private$","regex":true})
    ));
}

#[test]
fn root_inclusive_empty_paths_and_whole_tree_group_searching_inheritance_are_retained() {
    let (_dir, mut session, id) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        db.root_mut().name = "".into();
        let parent = db.entry(id).unwrap().parent().id();
        db.group_mut(parent).unwrap().name = "Child".into();
        db.group_mut(parent).unwrap().enable_searching = Some(false);
    }
    assert!(!matches(
        &session,
        id,
        json!({"field":"groupPath","text":"^\\nChild$","regex":true,"derefData":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"field":"groupPath","text":"^\\nChild$","regex":true,"derefData":true,"ignoreGroupSearching":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"field":"tags","text":"InheritedTag","searchInHistory":true,"ignoreGroupSearching":true})
    ));
}

#[test]
fn query_regex_terms_and_value_refusals_never_become_inverted_matches() {
    let (_dir, mut session, id) = fixture();
    for overrides in [
        json!({"text":"x".repeat(4097)}),
        json!({"tags":"x".repeat(4097)}),
        json!({"text":"\0"}),
        json!({"tags":"\0"}),
        json!({"field":"unknown"}),
        json!({"fields":["all"]}),
        json!({"fields":["unknown"]}),
    ] {
        let mut q = overrides;
        q["exclude"] = true.into();
        assert_eq!(error(&session, q), "ADVANCED_SEARCH_INVALID_QUERY");
    }
    for pattern in ["[broken", "(?=lookaround)", "(a)\\1"] {
        assert_eq!(
            error(
                &session,
                json!({"text":pattern,"regex":true,"exclude":true})
            ),
            "ADVANCED_SEARCH_REGEX_INVALID"
        );
    }
    assert_eq!(
        error(
            &session,
            json!({"text":vec!["x";129].join(" "),"matchAllTerms":true,"exclude":true})
        ),
        "ADVANCED_SEARCH_LIMIT"
    );
    assert!(session
        .native_advanced_search(
            &query(json!({"text":vec!["x";128].join(" "),"matchAllTerms":true})),
            session.revision,
            &|| false
        )
        .is_ok());
    assert!(session
        .native_advanced_search(
            &query(json!({"text":"😀".repeat(2048)})),
            session.revision,
            &|| false
        )
        .is_ok());
    assert_eq!(
        error(&session, json!({"text":"😀".repeat(2049),"exclude":true})),
        "ADVANCED_SEARCH_INVALID_QUERY"
    );
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "x".repeat(65537));
    assert_eq!(
        error(
            &session,
            json!({"field":"password","text":"absent","exclude":true})
        ),
        "ADVANCED_SEARCH_LIMIT"
    );
}

#[test]
fn cancellation_stale_and_budget_boundaries_refuse_before_id_publication() {
    let (_dir, session, _id) = fixture();
    let q = query(json!({"text":"Synthetic","exclude":true}));
    assert_eq!(
        session
            .native_advanced_search(&q, session.revision + 1, &|| false)
            .err()
            .as_deref(),
        Some("ADVANCED_SEARCH_STALE")
    );
    assert_eq!(
        session
            .native_advanced_search(&q, session.revision, &|| true)
            .err()
            .as_deref(),
        Some("QUICK_FIND_CANCELLED")
    );
    let calls = Cell::new(0usize);
    let cancel = || {
        calls.set(calls.get() + 1);
        calls.get() > 3
    };
    assert_eq!(
        session
            .native_advanced_search(&q, session.revision, &cancel)
            .err()
            .as_deref(),
        Some("QUICK_FIND_CANCELLED")
    );
    for (deadline, steps, bytes) in [
        (Instant::now() - Duration::from_secs(1), 0, 0),
        (Instant::now() + Duration::from_secs(10), 2_000_000, 0),
        (
            Instant::now() + Duration::from_secs(10),
            0,
            64 * 1024 * 1024,
        ),
    ] {
        let mut budget = Budget {
            deadline,
            steps,
            bytes,
            cancelled: &|| false,
        };
        assert_eq!(budget.step(1).err().as_deref(), Some("QUICK_FIND_LIMIT"));
    }
}

#[test]
fn history_factory_flattens_nested_snapshots_and_reference_expansion_depth_is_bounded() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut old = (*entry).clone();
        old.history = None;
        for _ in 0..66 {
            let mut parent = old.clone();
            parent.history = Some(History::from_entries(vec![old]));
            old = parent;
        }
        entry.history = Some(History::from_entries(vec![old]));
    }
    // The actual published factory deliberately discards nested histories.
    // It cannot construct the depth-65 tree assumed by the retained old oracle.
    assert!(session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .as_ref()
        .unwrap()
        .get_entries()[0]
        .history
        .is_none());
    let before = session.export_xml_content().unwrap();
    assert!(!matches(
        &session,
        id,
        json!({"text":"absent","searchInHistory":true})
    ));
    assert!(matches(
        &session,
        id,
        json!({"text":"absent","searchInHistory":true,"exclude":true})
    ));
    assert_eq!(session.export_xml_content().unwrap(), before);
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.history = None;
        entry.set_unprotected(FIELD_TITLE, "{S:K0}");
        for n in 0..33 {
            entry.set_unprotected(format!("K{n}"), format!("{{S:K{}}}", n + 1));
        }
        entry.set_unprotected("K33", "terminal");
    }
    assert_eq!(
        error(
            &session,
            json!({"text":"terminal","derefData":true,"exclude":true})
        ),
        "QUICK_FIND_LIMIT"
    );
}

#[test]
fn public_quick_find_dereferencing_keeps_live_self_and_password_policy_after_history_refactor() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut old = (*entry).clone();
        old.history = None;
        old.set_unprotected(FIELD_USERNAME, "historical-only");
        entry.history = Some(History::from_entries(vec![old]));
        entry.set_unprotected(FIELD_TITLE, "{USERNAME}");
        entry.set_unprotected(FIELD_USERNAME, "current-only");
        entry.set_protected(FIELD_PASSWORD, "synthetic-password-only");
    }
    let run = |text, passwords, deref| {
        session
            .quick_find(
                text,
                QuickFindOptions {
                    search_in_passwords: passwords,
                    deref_data: deref,
                    exclude_expired: false,
                },
                session.revision,
                &|| false,
            )
            .unwrap()
            .entry_ids
    };
    assert!(run("current-only", false, true).contains(&id.to_string()));
    assert!(run("historical-only", true, true).is_empty());
    assert!(run("synthetic-password-only", false, false).is_empty());
    assert!(run("synthetic-password-only", true, false).contains(&id.to_string()));
}

#[test]
fn native_validation_uses_exact_matcher_admission_without_session_or_database_scanning() {
    // This API has no session/database parameter; valid syntax remains valid
    // even when a real database would subsequently refuse a stale revision.
    let (_dir, session, _id) = fixture();
    for overrides in [
        json!({"text":"","regex":true,"field":"password","searchInHistory":true}),
        json!({"text":"a{2,3}","regex":true,"fields":["password","title"]}),
        json!({"text":"unclosed \"quoted","matchAllTerms":true}),
        json!({"text":"a ".repeat(128),"matchAllTerms":true}),
        json!({"text":"😀".repeat(2048),"tags":"😀".repeat(2048)}),
        json!({"text":"x","fields":[]}),
    ] {
        let q = query(overrides);
        assert!(validate_native_advanced_search(&q).is_ok());
        assert_eq!(
            session
                .native_advanced_search(&q, session.revision + 1, &|| false)
                .err()
                .as_deref(),
            Some("ADVANCED_SEARCH_STALE")
        );
    }
}

#[test]
fn native_validation_refusals_match_actual_search_engine_categories_and_leave_kdbx_unchanged() {
    let (_dir, session, _id) = fixture();
    let before = session.require_db().unwrap().clone();
    for (overrides, expected) in [
        (json!({"text":"x\0"}), "ADVANCED_SEARCH_INVALID_QUERY"),
        (json!({"tags":"x\0"}), "ADVANCED_SEARCH_INVALID_QUERY"),
        (
            json!({"text":"😀".repeat(2049)}),
            "ADVANCED_SEARCH_INVALID_QUERY",
        ),
        (
            json!({"tags":"x".repeat(4097)}),
            "ADVANCED_SEARCH_INVALID_QUERY",
        ),
        (
            json!({"field":"synthetic-unknown"}),
            "ADVANCED_SEARCH_INVALID_QUERY",
        ),
        (json!({"fields":["all"]}), "ADVANCED_SEARCH_INVALID_QUERY"),
        (
            json!({"fields":["synthetic-unknown"]}),
            "ADVANCED_SEARCH_INVALID_QUERY",
        ),
        (
            json!({"fields":vec!["title";12]}),
            "ADVANCED_SEARCH_INVALID_QUERY",
        ),
        (
            json!({"text":"a ".repeat(129),"matchAllTerms":true}),
            "ADVANCED_SEARCH_LIMIT",
        ),
        (
            json!({"text":"[","regex":true}),
            "ADVANCED_SEARCH_REGEX_INVALID",
        ),
        (
            json!({"text":"(?=x)","regex":true}),
            "ADVANCED_SEARCH_REGEX_INVALID",
        ),
        (
            json!({"text":"(x)\\1","regex":true}),
            "ADVANCED_SEARCH_REGEX_INVALID",
        ),
    ] {
        let q = query(overrides);
        assert_eq!(
            validate_native_advanced_search(&q).err().as_deref(),
            Some(expected)
        );
        assert_eq!(
            session
                .native_advanced_search(&q, session.revision, &|| false)
                .err()
                .as_deref(),
            Some(expected)
        );
        assert!(session.require_db().unwrap() == &before);
    }
}
