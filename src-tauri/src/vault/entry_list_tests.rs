//! Disposable synthetic KDBX only. List reads must preserve public masking.
use super::autotype_matching_tests::fixture;
use super::*;
use keepass::db::EntryId;

fn options(and_refs: bool) -> EntryListDerefOptions {
    EntryListDerefOptions {
        enabled: true,
        asynchronous: true,
        and_refs,
    }
}
fn read(session: &VaultSession, id: EntryId, column: &str, and_refs: bool) -> String {
    let result = session
        .entry_list_values(
            &[id.to_string()],
            &[column.into()],
            options(and_refs),
            session.revision,
            &|| false,
        )
        .unwrap();
    assert_eq!(result.cells.len(), 1);
    result.cells[0].value.clone()
}

#[test]
fn public_fields_expand_and_optional_original_reference_is_retained_without_mutation() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected(FIELD_TITLE, "Synthetic target");
        entry.set_unprotected(FIELD_USERNAME, "{TITLE}");
        entry.set_unprotected("Shared", "{USERNAME}");
    }
    let before = (session.revision, session.dirty);
    assert_eq!(read(&session, id, "username", false), "Synthetic target");
    assert_eq!(
        read(&session, id, "custom:Shared", true),
        "Synthetic target - {USERNAME}"
    );
    assert_eq!((session.revision, session.dirty), before);
}

#[test]
fn passwords_and_protected_custom_references_remain_masked_without_password_search_oracles() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected(FIELD_PASSWORD, "synthetic-private");
        entry.set_protected("Private", "synthetic-private");
        entry.set_unprotected(FIELD_TITLE, "{PASSWORD}/{S:Private}");
        entry.set_unprotected(
            FIELD_USERNAME,
            format!("{{REF:P@I:{}}}", id.uuid().simple()),
        );
        entry.set_unprotected(FIELD_NOTES, "{REF:U@P:synthetic-private}");
    }
    assert_eq!(read(&session, id, "title", false), "••••••/••••••");
    assert_eq!(read(&session, id, "username", false), "••••••");
    assert_eq!(
        read(&session, id, "notes", false),
        "{REF:U@P:synthetic-private}"
    );
}

#[test]
fn known_otp_seeds_are_masked_even_when_the_file_stores_them_unprotected() {
    let (_dir, mut session, id) = fixture();
    for name in [
        "TimeOtp-Secret",
        "TimeOtp-Secret-Hex",
        "TimeOtp-Secret-Base32",
        "TimeOtp-Secret-Base64",
        "HmacOtp-Secret",
        "HmacOtp-Secret-Hex",
        "HmacOtp-Secret-Base32",
        "HmacOtp-Secret-Base64",
        "otp",
        "TimeOtp",
        "HmacOtp",
        "SteamOtp",
        "steam",
    ] {
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            entry.set_unprotected(name, "synthetic-seed");
            entry.set_unprotected(FIELD_TITLE, format!("{{S:{name}}}"));
        }
        assert_eq!(
            read(&session, id, "title", false),
            if RESERVED_FIELDS.contains(&name) {
                ""
            } else {
                "••••••"
            },
            "known seed public-field policy: {name}"
        );
        let direct = session
            .entry_list_values(
                &[id.to_string()],
                &[format!("custom:{name}")],
                options(false),
                session.revision,
                &|| false,
            )
            .unwrap();
        assert!(
            direct.cells.is_empty(),
            "masked cells require no list projection"
        );
        let db = session.require_db().unwrap();
        let public = serialize::build_entry(&db.entry(id).unwrap(), ROOT_GROUP_UUID);
        let field = public.custom_fields.iter().find(|field| field.name == name);
        if RESERVED_FIELDS.contains(&name) {
            assert!(field.is_none());
        } else {
            let field = field.unwrap();
            assert!(field.protected);
            assert!(field.value.is_empty());
        }
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_TITLE, "{REF:U@O:synthetic-seed}");
        assert_eq!(
            read(&session, id, "title", false),
            "{REF:U@O:synthetic-seed}"
        );
    }
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected("TimeOtp-Secret-label", "ordinary label");
        entry.set_unprotected(FIELD_TITLE, "{S:TimeOtp-Secret-label}");
    }
    assert_eq!(read(&session, id, "title", false), "ordinary label");
}

#[test]
fn root_field_cycles_through_aliases_and_ref_targets_do_not_duplicate_suffixes() {
    let (_dir, mut session, id) = fixture();
    for reference in [
        "{TITLE}".to_owned(),
        "{S:Title}".to_owned(),
        format!("{{REF:T@I:{}}}", id.uuid().simple()),
    ] {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_TITLE, format!("{reference} suffix"));
        assert_eq!(
            read(&session, id, "title", false),
            format!("{reference} suffix")
        );
    }
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected("Shared", "{S:Shared} suffix");
    }
    assert_eq!(
        read(&session, id, "custom:Shared", false),
        "{S:Shared} suffix"
    );
    let other = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    let first_ref = format!("{{REF:T@I:{}}}", id.uuid().simple());
    let other_ref = format!("{{REF:T@I:{}}}", other.uuid().simple());
    {
        let db = session.require_db_mut().unwrap();
        db.entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_TITLE, format!("{other_ref} first"));
        db.entry_mut(other)
            .unwrap()
            .set_unprotected(FIELD_TITLE, format!("{first_ref} second"));
    }
    assert_eq!(
        read(&session, id, "title", false),
        format!("{first_ref} second first")
    );
}

#[test]
fn missing_unknown_and_cycle_tokens_remain_literal_and_multiline_display_is_flattened() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected(FIELD_TITLE, "{TITLE}\r\n{RUN:synthetic}\n{S:missing}");
    }
    assert_eq!(
        read(&session, id, "title", false),
        "{TITLE} {RUN:synthetic} "
    );
}

#[test]
fn stale_disabled_invalid_and_cancelled_requests_refuse_before_publication() {
    let (_dir, session, id) = fixture();
    let query = |ids: &[String], columns: &[String], prefs, revision, cancel: bool| {
        session.entry_list_values(ids, columns, prefs, revision, &move || cancel)
    };
    assert_eq!(
        query(
            &[id.to_string()],
            &["title".into()],
            EntryListDerefOptions {
                enabled: false,
                ..options(false)
            },
            session.revision,
            false
        )
        .err()
        .as_deref(),
        Some("ENTRY_LIST_DISABLED")
    );
    assert_eq!(
        query(
            &[id.to_string()],
            &["title".into()],
            options(false),
            session.revision + 1,
            false
        )
        .err()
        .as_deref(),
        Some("ENTRY_LIST_STALE")
    );
    assert_eq!(
        query(
            &vec![id.to_string(); 257],
            &["title".into()],
            options(false),
            session.revision,
            false
        )
        .err()
        .as_deref(),
        Some("ENTRY_LIST_INVALID_REQUEST")
    );
    assert_eq!(
        query(
            &[id.to_string()],
            &vec!["title".into(); 33],
            options(false),
            session.revision,
            false
        )
        .err()
        .as_deref(),
        Some("ENTRY_LIST_INVALID_REQUEST")
    );
    assert_eq!(
        query(
            &[id.to_string()],
            &["password".into()],
            options(false),
            session.revision,
            false
        )
        .err()
        .as_deref(),
        Some("ENTRY_LIST_INVALID_REQUEST")
    );
    assert_eq!(
        query(
            &[id.to_string()],
            &["title".into()],
            options(false),
            session.revision,
            true
        )
        .err()
        .as_deref(),
        Some("ENTRY_LIST_CANCELLED")
    );
}

#[test]
fn output_uses_utf8_bounds_and_duplicate_entry_ids_do_not_duplicate_cells() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected("Shared", "合".repeat(2000));
        entry.set_unprotected(FIELD_TITLE, "{S:Shared}");
    }
    let value = read(&session, id, "title", false);
    assert!(value.len() <= 4096);
    assert!(value.ends_with('…'));
    let result = session
        .entry_list_values(
            &[id.to_string(), id.to_string()],
            &["title".into()],
            options(false),
            session.revision,
            &|| false,
        )
        .unwrap();
    assert_eq!(result.cells.len(), 1);
}

#[test]
fn recursive_depth_and_oversized_fields_refuse_without_session_changes() {
    let (_dir, mut session, id) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        for index in 0..34 {
            entry.set_unprotected(format!("Chain{index}"), format!("{{S:Chain{}}}", index + 1));
        }
        entry.set_unprotected(FIELD_TITLE, "{S:Chain0}");
    }
    let before = (session.revision, session.dirty);
    assert_eq!(
        session
            .entry_list_values(
                &[id.to_string()],
                &["title".into()],
                options(false),
                session.revision,
                &|| false
            )
            .err()
            .as_deref(),
        Some("ENTRY_LIST_LIMIT")
    );
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_unprotected("TooLarge", "x".repeat(65537));
    assert_eq!(
        session
            .entry_list_values(
                &[id.to_string()],
                &["title".into()],
                options(false),
                session.revision,
                &|| false
            )
            .err()
            .as_deref(),
        Some("ENTRY_LIST_LIMIT")
    );
    assert_eq!((session.revision, session.dirty), before);
}
