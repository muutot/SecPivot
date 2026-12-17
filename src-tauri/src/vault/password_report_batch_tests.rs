//! Complete native finders and shared passive compiler, with synthetic data only.
use super::autotype_matching_tests::fixture;
use super::password_find_values::{remove_comments, PasswordFindValues};
use super::password_quality::estimate_quality;
use super::quick_find::{Budget, Dereferencer, Row};
use super::*;
use keepass::db::{EntryId, GroupId, History};
use std::cell::Cell;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

fn budget(cancelled: &dyn Fn() -> bool) -> Budget<'_> {
    Budget {
        deadline: Instant::now() + Duration::from_secs(2),
        steps: 0,
        bytes: 0,
        cancelled,
    }
}
fn add(session: &mut VaultSession, group: GroupId, password: &str, title: &str) -> EntryId {
    let db = session.require_db_mut().unwrap();
    let id = db.group_mut(group).unwrap().add_entry().id();
    let mut e = db.entry_mut(id).unwrap();
    e.set_unprotected(FIELD_TITLE, title);
    e.set_protected(FIELD_PASSWORD, password);
    id
}
fn compile(
    session: &VaultSession,
    id: EntryId,
    text: &str,
    passive: bool,
    cancelled: &dyn Fn() -> bool,
) -> Result<Zeroizing<String>, String> {
    let db = session.require_db().unwrap();
    let mut rows = Vec::new();
    let mut pending = vec![db.root().id()];
    let bin = helpers::recycle_bin_id(db);
    while let Some(g) = pending.pop() {
        let group = db.group(g).unwrap();
        for id in group.entry_ids() {
            rows.push(Row {
                id,
                searchable: true,
                recycled: bin == Some(g),
                path: String::new(),
                group_name: String::new(),
                tags: vec![],
            });
        }
        pending.extend(group.group_ids().collect::<Vec<_>>().into_iter().rev());
    }
    let mut b = budget(cancelled);
    let mut resolver = Dereferencer {
        db,
        rows: &rows,
        budget: &mut b,
        stack: vec![],
        passive_values: passive.then(|| PasswordFindValues::new(r"C:\synthetic\Raw.Name.kdbx")),
    };
    resolver.compile_entry(&db.entry(id).unwrap(), text, 0)
}
fn duplicates(session: &VaultSession) -> Vec<Vec<String>> {
    session
        .find_duplicate_passwords(session.revision, &|| false)
        .unwrap()
        .groups
}
fn uuid(id: EntryId) -> String {
    id.uuid().to_string()
}

#[test]
fn duplicates_use_expanded_values_stable_size_order_and_preorder_without_quality_or_tan_exclusions()
{
    let (_dir, mut session, id) = fixture();
    let root = session.require_db().unwrap().root().id();
    let parent = session.require_db().unwrap().entry(id).unwrap().parent_id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "{USERNAME}");
    let first = add(&mut session, root, "synthetic-user", "root first");
    let tan = add(&mut session, parent, "synthetic-user", "<TAN>");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(tan)
        .unwrap()
        .quality_check = false;
    let b1 = add(&mut session, parent, "other-value", "b1");
    let b2 = add(&mut session, parent, "other-value", "b2");
    let c1 = add(&mut session, parent, "third-value", "c1");
    let c2 = add(&mut session, parent, "third-value", "c2");
    add(&mut session, root, "", "empty one");
    add(&mut session, root, "{S:missing}", "expanded empty");
    assert_eq!(
        duplicates(&session),
        vec![
            vec![uuid(first), uuid(id), uuid(tan)],
            vec![uuid(b1), uuid(b2)],
            vec![uuid(c1), uuid(c2)]
        ]
    );
}

#[test]
fn searching_inheritance_reenabled_descendants_and_searching_enabled_bin_are_shared_by_both_finders(
) {
    let (_dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    let parent = db.entry(id).unwrap().parent_id();
    let root = db.root().id();
    db.group_mut(parent).unwrap().enable_searching = Some(false);
    let child = db.group_mut(parent).unwrap().add_group().id();
    db.group_mut(child).unwrap().enable_searching = Some(true);
    let bin = db.root_mut().add_group().id();
    db.meta.recyclebin_uuid = Some(bin.uuid());
    let first = add(&mut session, root, "synthetic-secret", "root");
    let enabled = add(&mut session, child, "synthetic-secret", "enabled");
    let recycled = add(&mut session, bin, "synthetic-secret", "bin");
    assert_eq!(
        duplicates(&session),
        vec![vec![uuid(first), uuid(enabled), uuid(recycled)]]
    );
    let rows = session
        .find_password_quality(session.revision, &|| false)
        .unwrap()
        .rows;
    assert_eq!(
        rows.iter().map(|r| r.entry_id.clone()).collect::<Vec<_>>(),
        vec![uuid(first), uuid(enabled), uuid(recycled)]
    );
    assert!(rows.windows(2).all(|p| p[0].quality == p[1].quality));
    session
        .require_db_mut()
        .unwrap()
        .group_mut(bin)
        .unwrap()
        .enable_searching = Some(false);
    assert_eq!(duplicates(&session), vec![vec![uuid(first), uuid(enabled)]]);
}

#[test]
fn quality_uses_independent_model_sorted_scores_preorder_ties_and_exact_current_membership() {
    let (_dir, mut session, id) = fixture();
    let root = session.require_db().unwrap().root().id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "password");
    let tie = add(&mut session, root, "password", "root tie");
    let stronger = add(&mut session, root, "J9!kQ2&rV7+m", "stronger");
    let tan = add(&mut session, root, "same", "<TAN>");
    let lowercase = add(&mut session, root, "password", "<tan>");
    let disabled = add(&mut session, root, "password", "disabled");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(disabled)
        .unwrap()
        .quality_check = false;
    add(&mut session, root, "", "empty");
    let result = session
        .find_password_quality(session.revision, &|| false)
        .unwrap();
    assert_eq!(result.model, "secpivot-pattern-v1");
    assert_eq!(result.revision, session.revision);
    assert_eq!(
        result
            .rows
            .iter()
            .map(|r| r.entry_id.clone())
            .collect::<Vec<_>>(),
        vec![uuid(tie), uuid(lowercase), uuid(id), uuid(stronger)]
    );
    assert!(result.rows.windows(2).all(|p| p[0].quality <= p[1].quality));
    assert!(!result
        .rows
        .iter()
        .any(|r| r.entry_id == uuid(tan) || r.entry_id == uuid(disabled)));
    assert_eq!(result.rows[0].quality, 3);
    assert!(result.rows.last().unwrap().quality > 3);
    let json = serde_json::to_value(result).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 3);
    assert!(json["rows"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r.as_object().unwrap().len() == 2));
}

#[test]
fn both_reports_preserve_full_database_history_revision_dirty_and_disposable_file_bytes() {
    let (dir, mut session, id) = fixture();
    let root = session.require_db().unwrap().root().id();
    add(&mut session, root, "synthetic-secret", "duplicate");
    {
        let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut historical = (*e.as_ref()).clone();
        historical.history = None;
        historical.set_protected(FIELD_PASSWORD, "historical-only");
        e.history = Some(History::from_entries(vec![historical]));
    }
    session.save().unwrap();
    session.save_failures = 3;
    let db = session.require_db().unwrap().clone();
    let state = (session.revision, session.dirty, session.save_failures);
    let file = dir.path().join("synthetic-match.kdbx");
    let bytes = std::fs::read(&file).unwrap();
    assert!(!duplicates(&session).is_empty());
    assert!(!session
        .find_password_quality(session.revision, &|| false)
        .unwrap()
        .rows
        .is_empty());
    assert!(session
        .find_duplicate_passwords(session.revision + 1, &|| false)
        .is_err());
    assert!(session
        .find_password_quality(session.revision + 1, &|| false)
        .is_err());
    assert_eq!(*session.require_db().unwrap(), db);
    assert_eq!(
        (session.revision, session.dirty, session.save_failures),
        state
    );
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
}

#[test]
fn cancelled_nil_and_oversized_values_refuse_entire_reports_without_partial_output() {
    let (_dir, mut session, id) = fixture();
    assert!(session
        .find_duplicate_passwords(session.revision, &|| true)
        .is_err());
    assert!(session
        .find_password_quality(session.revision, &|| true)
        .is_err());
    let count = Cell::new(0usize);
    let cancel = || {
        count.set(count.get() + 1);
        count.get() > 3
    };
    assert!(session
        .find_duplicate_passwords(session.revision, &cancel)
        .is_err());
    assert!(count.get() > 3);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "x".repeat(64 * 1024 + 1));
    assert!(session
        .find_duplicate_passwords(session.revision, &|| false)
        .is_err());
    assert!(session
        .find_password_quality(session.revision, &|| false)
        .is_err());
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "short");
    let nil = EntryId::from(uuid::Uuid::nil());
    session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry_with_id(nil)
        .unwrap();
    assert!(session
        .find_duplicate_passwords(session.revision, &|| false)
        .is_err());
    assert!(session
        .find_password_quality(session.revision, &|| false)
        .is_err());
}

#[test]
fn estimator_covers_literals_words_case_leet_runs_numbers_keyboard_and_repetition() {
    let score = |text: &str| estimate_quality(text, &mut budget(&|| false)).unwrap();
    for (text, want) in [
        ("", 0),
        ("a", 5),
        ("A", 5),
        ("0", 4),
        ("!", 6),
        ("password", 3),
        ("Password", 4),
        ("PASSWORD", 4),
    ] {
        assert_eq!(score(text), want);
    }
    assert!(score("p@ssw0rd") <= score("p@ssw0rx"));
    assert!(score("abcdefgh") < score("amzivqkt"));
    assert!(score("qwertyuiop") < score("mqezirupot"));
    assert!(score("poiuytrewq") < 40);
    assert!(score("000000123") < 30);
    assert!(score("abcabcabcabc") < score("azmivqktnbxh"));
    for text in ["🔥", "éΩ中", "J9!kQ2&rV7+m"] {
        let result = score(text);
        assert!((1..=4096).contains(&result));
        assert!(result <= text.encode_utf16().count() as u32 * 16);
    }
}

#[test]
fn estimator_utf16_limit_and_shared_cancel_step_text_deadline_limits_are_enforced() {
    assert!(estimate_quality(&"x".repeat(257), &mut budget(&|| false)).is_err());
    assert!(estimate_quality(&"🔥".repeat(129), &mut budget(&|| false)).is_err());
    assert!(estimate_quality("password", &mut budget(&|| true)).is_err());
    let mut b = budget(&|| false);
    b.steps = 2_000_000;
    assert!(estimate_quality("a", &mut b).is_err());
    let mut b = budget(&|| false);
    b.bytes = 64 * 1024 * 1024;
    assert!(estimate_quality("a", &mut b).is_err());
    let mut b = budget(&|| false);
    b.deadline = Instant::now() - Duration::from_millis(1);
    assert!(estimate_quality("a", &mut b).is_err());
    let (_dir, mut session, id) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "x".repeat(257));
    assert!(session
        .find_password_quality(session.revision, &|| false)
        .is_err());
}

#[test]
fn passive_uuid_raw_group_paths_and_notes_recurse_in_current_and_reference_target_context() {
    let (_dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    let parent = db.entry(id).unwrap().parent_id();
    db.root_mut().name = "Raw.Root".into();
    db.group_mut(parent).unwrap().name = "A.B".into();
    db.group_mut(parent).unwrap().notes = Some("note:{USERNAME}".into());
    let child = db.group_mut(parent).unwrap().add_group().id();
    db.group_mut(child).unwrap().name = String::new();
    let second = add(&mut session, child, "{GROUP_PATH}", "target");
    let expected = id.uuid().simple().to_string().to_ascii_uppercase();
    assert_eq!(
        compile(
            &session,
            id,
            "{UUID}|{GROUP}|{GROUP_PATH}|{GROUPPATH}|{GROUP_NOTES}",
            true,
            &|| false
        )
        .unwrap()
        .as_str(),
        format!("{expected}|A.B|A.B|A.B|note:synthetic-user")
    );
    assert_eq!(
        compile(&session, second, "{GROUP_PATH}", true, &|| false)
            .unwrap()
            .as_str(),
        "A.B."
    );
    assert_eq!(
        compile(&session, id, "{REF:P@T:target}", true, &|| false)
            .unwrap()
            .as_str(),
        "A.B."
    );
    let root = session.require_db().unwrap().root().id();
    let root_entry = add(&mut session, root, "{GROUP_PATH}", "root");
    assert_eq!(
        compile(&session, root_entry, "{GROUP_PATH}", true, &|| false)
            .unwrap()
            .as_str(),
        "Raw.Root"
    );
    session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .name = "{GROUP}".into();
    assert_eq!(
        compile(&session, id, "{GROUP}", true, &|| false)
            .unwrap()
            .as_str(),
        "{GROUP}"
    );
}

#[test]
fn passive_lexical_database_components_and_one_captured_local_utc_clock_are_consistent() {
    let (_dir, session, id) = fixture();
    let db = session.require_db().unwrap();
    let entry = db.entry(id).unwrap();
    let mut b = budget(&|| false);
    let mut values = PasswordFindValues::new("/synthetic/Raw.Name.kdbx");
    for (token, want) in [
        ("DB_PATH", "/synthetic/Raw.Name.kdbx"),
        ("DB_DIR", "/synthetic"),
        ("DOCDIR", "/synthetic"),
        ("DB_NAME", "Raw.Name.kdbx"),
        ("DB_BASENAME", "Raw.Name"),
        ("DB_EXT", "kdbx"),
    ] {
        assert_eq!(
            values
                .resolve(db, &entry, token, &mut b)
                .unwrap()
                .unwrap()
                .as_str(),
            want
        );
    }
    for prefix in ["DT_", "DT_UTC_"] {
        let simple = values
            .resolve(db, &entry, &format!("{prefix}SIMPLE"), &mut b)
            .unwrap()
            .unwrap();
        assert_eq!(simple.len(), 14);
        assert!(simple.bytes().all(|c| c.is_ascii_digit()));
        let components = ["YEAR", "MONTH", "DAY", "HOUR", "MINUTE", "SECOND"]
            .iter()
            .map(|name| {
                values
                    .resolve(db, &entry, &format!("{prefix}{name}"), &mut b)
                    .unwrap()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            components.iter().map(|s| s.as_str()).collect::<String>(),
            simple.as_str()
        );
        assert_eq!(
            values
                .resolve(db, &entry, &format!("{prefix}SIMPLE"), &mut b)
                .unwrap()
                .unwrap()
                .as_str(),
            simple.as_str()
        );
    }
    let mut empty = PasswordFindValues::new("");
    for token in ["DB_PATH", "DB_DIR", "DB_NAME", "DB_BASENAME", "DB_EXT"] {
        assert!(empty
            .resolve(db, &entry, token, &mut b)
            .unwrap()
            .unwrap()
            .is_empty());
    }
    assert_eq!(
        compile(&session, id, "{ENV_DIRSEP}", true, &|| false)
            .unwrap()
            .as_str(),
        std::path::MAIN_SEPARATOR.to_string()
    );
}

struct EnvironmentGuard(Vec<String>);
impl EnvironmentGuard {
    fn key(&mut self, value: &str) -> String {
        let name = format!("SECPIVOT_REPORT_FIXTURE_{}", uuid::Uuid::new_v4().simple());
        std::env::set_var(&name, value);
        self.0.push(name.clone());
        name
    }
}
impl Drop for EnvironmentGuard {
    fn drop(&mut self) {
        for key in &self.0 {
            std::env::remove_var(key);
        }
    }
}

#[test]
fn synthetic_requested_environment_values_overlap_empty_recursive_cycles_and_cached_capture() {
    let (_dir, session, id) = fixture();
    let mut env = EnvironmentGuard(vec![]);
    let present = env.key("{USERNAME}");
    let empty = env.key("");
    let cycle = env.key("placeholder");
    std::env::set_var(&cycle, format!("%{cycle}%"));
    let missing = format!("SECPIVOT_REPORT_MISSING_{}", uuid::Uuid::new_v4().simple());
    assert_eq!(
        compile(
            &session,
            id,
            &format!("%{present}%|%{empty}%"),
            true,
            &|| false
        )
        .unwrap()
        .as_str(),
        "synthetic-user|"
    );
    assert_eq!(
        compile(
            &session,
            id,
            &format!("%{missing}%{present}%"),
            true,
            &|| false
        )
        .unwrap()
        .as_str(),
        format!("%{missing}synthetic-user")
    );
    assert_eq!(
        compile(&session, id, &format!("%{cycle}%"), true, &|| false)
            .unwrap()
            .as_str(),
        format!("%{cycle}%")
    );
    let mut values = PasswordFindValues::new("");
    let mut b = budget(&|| false);
    assert_eq!(
        values
            .environment(&present, &mut b)
            .unwrap()
            .unwrap()
            .as_str(),
        "{USERNAME}"
    );
    std::env::set_var(&present, "later");
    assert_eq!(
        values
            .environment(&present, &mut b)
            .unwrap()
            .unwrap()
            .as_str(),
        "{USERNAME}"
    );
    for invalid in ["", "bad=name", "bad\0name"] {
        assert!(values.environment(invalid, &mut b).unwrap().is_none());
    }
    assert!(values
        .environment(&"x".repeat(64 * 1024 + 1), &mut b)
        .is_err());
}

#[test]
fn environment_key_count_large_value_and_cancel_refuse_without_enumerating_unrelated_environment() {
    let mut values = PasswordFindValues::new("");
    let mut b = budget(&|| false);
    let prefix = uuid::Uuid::new_v4().simple().to_string();
    for i in 0..128 {
        assert!(values
            .environment(&format!("SECPIVOT_REPORT_MISSING_{prefix}_{i}"), &mut b)
            .unwrap()
            .is_none());
    }
    assert!(values
        .environment(&format!("SECPIVOT_REPORT_MISSING_{prefix}_128"), &mut b)
        .is_err());
    let mut env = EnvironmentGuard(vec![]);
    let key = env.key(&"中".repeat(22_000));
    assert!(PasswordFindValues::new("")
        .environment(&key, &mut budget(&|| false))
        .is_err());
    assert!(PasswordFindValues::new("")
        .environment(&key, &mut budget(&|| true))
        .is_err());
}

#[test]
fn comments_nested_unicode_adjacent_unclosed_and_comment_body_values_are_never_resolved() {
    let (_dir, session, id) = fixture();
    for (text, want) in [
        ("α{C:{PASSWORD}{C:nested}}β", "αβ"),
        ("{c:}{C:x}ok", "ok"),
        ("before{C:unclosed", "before{C:unclosed"),
        ("{C:{T-CONV:|bad|hex-dec|}}{USERNAME}", "synthetic-user"),
    ] {
        assert_eq!(
            compile(&session, id, text, true, &|| false)
                .unwrap()
                .as_str(),
            want
        );
    }
    assert!(remove_comments(&"x".repeat(64 * 1024 + 1), &mut budget(&|| false)).is_err());
    assert!(remove_comments("{C:nested}", &mut budget(&|| true)).is_err());
}

#[test]
fn conversions_compile_original_parameters_without_delimiter_injection_and_share_pure_converter() {
    let (_dir, mut session, id) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "a|lower|b");
    for (text, want) in [
        ("{T-CONV:|{PASSWORD}|u|}", "A|LOWER|B"),
        ("{T-CONV:|{USERNAME}|raw|}", "synthetic-user"),
        ("{T-CONV:|text|unknown|}", "text"),
        ("{T-CONV:|abc|base64|}", "YWJj"),
        ("{T-CONV:|YWJj|base64-dec|}", "abc"),
        ("{T-CONV:|é|hex|}", "C3A9"),
        ("{T-CONV:|C3A9|hex-dec|}", "é"),
        ("{T-CONV:|a b|uri|}", "a%20b"),
        ("{T-CONV:|a%20b|uri-dec|}", "a b"),
        ("{T-CONV:§abc§u§}", "ABC"),
        ("{T-CONV:|{T-CONV:;ABC;l;}|u|}", "ABC"),
        ("{T-CONV:|one|}", ""),
    ] {
        assert_eq!(
            compile(&session, id, text, true, &|| false)
                .unwrap()
                .as_str(),
            want
        );
    }
    for invalid in [
        "{T-CONV:",
        "{T-CONV:|a|u}",
        "{T-CONV:|FF|hex-dec|}",
        "{T-CONV:|x|u|{T-CONV:;FF;hex-dec;}|}",
    ] {
        assert!(compile(&session, id, invalid, true, &|| false).is_err());
    }
    assert!(compile(&session, id, "{T-CONV:|abc|u|}", true, &|| true).is_err());
}

#[test]
fn replacements_number_named_groups_missing_parameter_nested_source_and_unsupported_regex_refusal()
{
    let (_dir, session, id) = fixture();
    for (text, want) in [
        ("{T-REPLACE-RX:|ab|(?<named>a)(b)|$1-${named}-$2|}", "b-a-a"),
        ("{T-REPLACE-RX:|abab|a|X|}", "XbXb"),
        ("{T-REPLACE-RX:|abab|a|}", "bb"),
        ("{T-REPLACE-RX:|{T-CONV:;abc;u;}|B|x|}", "AxC"),
        ("{T-REPLACE-RX:|one|}", ""),
    ] {
        assert_eq!(
            compile(&session, id, text, true, &|| false)
                .unwrap()
                .as_str(),
            want
        );
    }
    for text in [
        "{T-REPLACE-RX:|aa|(a)\\1|b|}",
        "{T-REPLACE-RX:|aa|(?=a)|b|}",
        "{T-REPLACE-RX:|aa|[|b|}",
        "{T-REPLACE-RX:|a|a|b}",
    ] {
        assert!(compile(&session, id, text, true, &|| false).is_err());
    }
}

#[test]
fn shared_replacement_match_work_and_recursive_aggregate_limits_refuse_whole_reports() {
    let (_dir, mut session, id) = fixture();
    let one = "{T-REPLACE-RX:|a|a|b|}";
    let exact = format!("{{T-REPLACE-RX:|{}|a|b|}}", "a".repeat(1024));
    assert_eq!(
        compile(&session, id, &exact, true, &|| false)
            .unwrap()
            .len(),
        1024
    );
    assert!(compile(
        &session,
        id,
        &format!("{{T-REPLACE-RX:|{}|a|b|}}", "a".repeat(1025)),
        true,
        &|| false
    )
    .is_err());
    let root = session.require_db().unwrap().root().id();
    let repeated = format!("{{T-REPLACE-RX:|{}|a|b|}}", "a".repeat(600));
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, &repeated);
    add(&mut session, root, &repeated, "aggregate");
    assert!(session
        .find_duplicate_passwords(session.revision, &|| false)
        .is_err());
    let mut replacement_budget =
        crate::platform::autotype::values::TextReplacementBudget::default();
    assert!(crate::platform::autotype::values::replace_text(
        &"x".repeat(65536),
        &"x".repeat(256),
        "y",
        &mut replacement_budget,
        &mut || Ok(())
    )
    .is_err());
    assert!(compile(&session, id, one, true, &|| true).is_err());
}

#[test]
fn ordinary_deref_keeps_report_only_metadata_environment_comment_and_transform_scope_absent() {
    let (_dir, session, id) = fixture();
    let text="{UUID}|{GROUP}|{DT_YEAR}|{DB_PATH}|%SECPIVOT_REPORT_UNRELATED%|{C:literal}|{T-CONV:|abc|u|}";
    assert_eq!(
        compile(&session, id, text, false, &|| false)
            .unwrap()
            .as_str(),
        text
    );
    assert_eq!(
        compile(&session, id, "{USERNAME}", false, &|| false)
            .unwrap()
            .as_str(),
        "synthetic-user"
    );
    assert_eq!(
        compile(&session, id, "{URL:HOST}", false, &|| false)
            .unwrap()
            .as_str(),
        "www.login.example"
    );
    assert_eq!(
        compile(&session, id, "{REF:U@T:Synthetic-login}", false, &|| false)
            .unwrap()
            .as_str(),
        "synthetic-user"
    );
}

#[test]
#[ignore = "Explicit synthetic metadata oracle output only"]
fn emit_password_quality_official_comparison() {
    let output = std::env::var("SECPIVOT_287_307_QUALITY_ORACLE_OUTPUT")
        .expect("Explicit synthetic output path");
    let target = std::path::PathBuf::from(output);
    let parent = target
        .parent()
        .expect("output parent")
        .canonicalize()
        .unwrap();
    // The evidence directory is a local, git-ignored artifact; when it has been
    // pruned, still confine the output to the repository instead of panicking.
    let evidence = std::path::Path::new(
        "B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-official-287-307-20261204-v1",
    );
    let containment = match evidence.canonicalize() {
        Ok(expected) => expected,
        Err(_) => std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join(".workbuddy")
            .canonicalize()
            .expect("workspace .workbuddy"),
    };
    assert!(
        parent.starts_with(&containment),
        "oracle output must stay inside {containment:?}, got {parent:?}"
    );
    assert_eq!(target.file_name().unwrap(), "native-quality.json");
    assert!(!target.exists());
    let values: Vec<&str> = vec![
        r###""###,
        r###"a"###,
        r###"aa"###,
        r###"abc"###,
        r###"abcabc"###,
        r###"123456"###,
        r###"1234567890"###,
        r###"password"###,
        r###"PASSWORD"###,
        r###"Password1"###,
        r###"p@ssw0rd"###,
        r###"qwerty"###,
        r###"qwerty123"###,
        r###"letmein"###,
        r###"aaaaaaa"###,
        r###"Aa9!xK2#"###,
        r###"z7Q!m4Y@2"###,
        r###"汉字测试"###,
        r###"😀😀"###,
        r###"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"###,
        r###"01234567890123456789"###,
        r###"abcdDCBA"###,
        r###"abcdefg"###,
        r###"zyxwvuts"###,
        r###"987654321"###,
        r###"11111111"###,
        r###"abababab"###,
        r###"admin2026"###,
        r###"correct horse battery staple"###,
        r###"N0tARealUserValue!"###,
    ];
    let rows: Vec<_> = values
        .iter()
        .enumerate()
        .map(
            |(index, value)| match estimate_quality(value, &mut budget(&|| false)) {
                Ok(bits) => serde_json::json!({"id": format!("v{index:02}"), "bits": bits}),
                Err(error) => {
                    assert!(
                        error == "QUICK_FIND_LIMIT",
                        "unexpected quality oracle refusal"
                    );
                    serde_json::json!({"id": format!("v{index:02}"), "refusal": "resource-limit"})
                }
            },
        )
        .collect();
    std::fs::write(
        target,
        serde_json::to_vec_pretty(&serde_json::json!({"model":"secpivot-pattern-v1", "rows":rows}))
            .unwrap(),
    )
    .unwrap();
}
