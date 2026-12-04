// Full native history reads; synthetic database and disposable KDBX only.
fn historical_icon_pair(
    old_fallback: Option<usize>,
    current_fallback: Option<usize>,
    distinct_custom: bool,
) -> (VaultSession, EntryId, keepass::db::CustomIconId) {
    let (mut db, id) = merge_base_db();
    let first = db.create_custom_icon(vec![11, 12, 13]).id();
    let second = if distinct_custom {
        db.create_custom_icon(vec![21, 22, 23]).id()
    } else {
        first
    };
    {
        let mut entry = db.entry_mut(id).unwrap();
        entry
            .set_icon_custom_with_builtin(first, old_fallback)
            .unwrap();
        entry.fields.insert(
            "Password".into(),
            Value::protected("synthetic-icon-metadata-secret"),
        );
        entry.fields.insert(
            "IconSecret".into(),
            Value::protected("synthetic-icon-metadata-secret"),
        );
    }
    let mut old = (*db.entry(id).unwrap()).clone();
    old.history = None;
    {
        let mut entry = db.entry_mut(id).unwrap();
        entry
            .set_icon_custom_with_builtin(second, current_fallback)
            .unwrap();
        entry.history = Some(History::from_entries(vec![old]));
    }
    (
        VaultSession {
            db: Some(db),
            ..Default::default()
        },
        id,
        first,
    )
}

#[test]
fn history_icon_projection_preserves_custom_uuid_and_independent_optional_fallback() {
    for (old, current) in [
        (None, None),
        (None, Some(0)),
        (Some(0), None),
        (Some(0), Some(0)),
        (Some(68), Some(0)),
        (Some(68), Some(68)),
    ] {
        for distinct_custom in [false, true] {
            let (session, id, custom) = historical_icon_pair(old, current, distinct_custom);
            let before = session.require_db().unwrap().clone();
            let flags = (session.dirty, session.revision, session.status_revision);
            let versions = session.get_entry_history(&id.uuid().to_string()).unwrap();
            assert_eq!(versions.len(), 1);
            assert_eq!(versions[0].icon, old.map(|index| index as u32));
            assert_eq!(
                versions[0].custom_icon.as_deref(),
                Some(custom.uuid().to_string().as_str())
            );
            let value = serde_json::to_value(&versions[0]).unwrap();
            assert_eq!(value.get("icon"), old.map(|index| json!(index)).as_ref());
            assert_eq!(value["customIcon"], json!(custom.uuid().to_string()));
            assert_eq!(value["diff"]["icon"], json!(old != current || distinct_custom));
            assert_eq!(
                value["customFields"],
                json!([{"name": "IconSecret", "value": "", "protected": true}])
            );
            assert!(!value.to_string().contains("synthetic-icon-metadata-secret"));
            let again = session.get_entry_history(&id.uuid().to_string()).unwrap();
            assert_eq!(again[0].selection_token, versions[0].selection_token);
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!((session.dirty, session.revision, session.status_revision), flags);
        }
    }
}

#[test]
fn history_icon_projection_keeps_builtin_zero_and_absent_default_separate() {
    for icon in [None, Some(0), Some(68)] {
        let (mut db, id) = merge_base_db();
        {
            let mut entry = db.entry_mut(id).unwrap();
            if let Some(index) = icon {
                entry.set_icon_builtin(index);
            } else {
                entry.set_icon_none();
            }
        }
        let mut old = (*db.entry(id).unwrap()).clone();
        old.history = None;
        db.entry_mut(id).unwrap().history = Some(History::from_entries(vec![old]));
        let session = VaultSession {
            db: Some(db),
            ..Default::default()
        };
        let row = session.get_entry_history(&id.uuid().to_string()).unwrap().remove(0);
        assert_eq!(row.icon, icon.map(|index| index as u32));
        assert_eq!(row.custom_icon, None);
        assert!(!row.diff.icon);
        let value = serde_json::to_value(&row).unwrap();
        assert_eq!(value.get("icon"), icon.map(|index| json!(index)).as_ref());
        assert!(value.get("customIcon").is_none());
    }
}

#[test]
fn history_icon_projection_survives_kdbx_reopen_restore_and_undo() {
    let dir = TempDir::new().unwrap();
    for fallback in [None, Some(0), Some(68)] {
        let (mut session, id, custom) = historical_icon_pair(fallback, Some(37), false);
        let path = dir.path().join(format!("synthetic-history-icons-{fallback:?}.kdbx"));
        save_database(
            session.require_db().unwrap(),
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        session.open(&path, "synthetic-only", None).unwrap();
        let historical = session.get_entry_history(&id.uuid().to_string()).unwrap().remove(0);
        assert_eq!(historical.icon, fallback.map(|index| index as u32));
        assert_eq!(
            historical.custom_icon.as_deref(),
            Some(custom.uuid().to_string().as_str())
        );
        assert!(historical.diff.icon);
        session
            .restore_entry_version(&id.uuid().to_string(), historical.index, &historical.selection_token)
            .unwrap();
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon_builtin(), fallback);
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(custom)));
        let undo = session.get_entry_history(&id.uuid().to_string()).unwrap().remove(0);
        assert_eq!(undo.icon, Some(37));
        assert_eq!(undo.custom_icon, historical.custom_icon);
        session
            .restore_entry_version(&id.uuid().to_string(), undo.index, &undo.selection_token)
            .unwrap();
        assert_eq!(session.require_db().unwrap().entry(id).unwrap().icon_builtin(), Some(37));
        session.save().unwrap();
        session.open(&path, "synthetic-only", None).unwrap();
        let current = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(current.icon(), Some(&keepass::db::Icon::Custom(custom)));
        assert_eq!(current.icon_builtin(), Some(37));
        let row = session.get_entry_history(&id.uuid().to_string()).unwrap().remove(0);
        assert_eq!(row.icon, fallback.map(|index| index as u32));
        assert_eq!(row.custom_icon.as_deref(), Some(custom.uuid().to_string().as_str()));
    }
}
