use super::*;
use crate::vault::{EntryInput, HistoryVersion};
use keepass::db::{AutoType, AutoTypeAssociation, EntryId, Times};
use serde_json::{json, Value};

fn config() -> AutoType {
    AutoType {
        enabled: false,
        default_sequence: Some("  synthetic-literal{TAB}\r\n{PASSWORD}  ".into()),
        data_transfer_obfuscation: DataTransferObfuscation::UseClipboard,
        associations: vec![
            AutoTypeAssociation {
                window: "  Synthetic *  ".into(),
                sequence: "literal{ENTER}".into(),
            },
            AutoTypeAssociation {
                window: "Synthetic *".into(),
                sequence: String::new(),
            },
            AutoTypeAssociation {
                window: String::new(),
                sequence: "{USERNAME}".into(),
            },
        ],
    }
}

fn fixture() -> (tempfile::TempDir, VaultSession, EntryId) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = VaultSession::default();
    session
        .create(
            &dir.path().join("synthetic.kdbx"),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    let input: EntryInput = serde_json::from_value(json!({"groupUuid":"root", "title":"Synthetic", "username":"", "password":"synthetic-password", "url":"", "notes":""})).unwrap();
    let uuid = session.add_entry(&input).unwrap().root.entries[0]
        .uuid
        .clone();
    (dir, session, parse_entry_id(&uuid).unwrap())
}

fn change(session: &mut VaultSession, id: EntryId, auto: Option<AutoType>, url: Option<&str>) {
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .edit_tracking(|tracked| {
            let mut entry = tracked.as_mut();
            entry.autotype = auto;
            entry.override_url = url.map(str::to_owned);
            entry.times.last_modification = Some(Times::now());
        });
    session.mark_dirty();
}

fn read(session: &VaultSession, id: EntryId, selected: &HistoryVersion) -> Value {
    serde_json::to_value(
        session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn history_properties_diff_compares_every_native_option_and_order_independently() {
    let base = config();
    let mut cases = vec![None, Some(base.clone())];
    for mutation in 0..7 {
        let mut candidate = base.clone();
        match mutation {
            0 => candidate.enabled = true,
            1 => candidate.default_sequence = None,
            2 => candidate.default_sequence = Some(String::new()),
            3 => candidate.data_transfer_obfuscation = DataTransferObfuscation::None,
            4 => candidate.associations.reverse(),
            5 => candidate.associations[0].window.push(' '),
            _ => candidate.associations[1].sequence.push(' '),
        }
        cases.push(Some(candidate));
    }
    for (index, candidate) in cases.into_iter().enumerate() {
        let (_dir, mut session, id) = fixture();
        change(
            &mut session,
            id,
            Some(base.clone()),
            Some("  cmd://synthetic-literal/{PASSWORD}  "),
        );
        change(
            &mut session,
            id,
            candidate,
            Some("  cmd://synthetic-literal/{PASSWORD}  "),
        );
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        assert_eq!(selected.diff.auto_type, index != 1, "case {index}");
        assert!(!selected.diff.override_url);
        assert!(selected.has_auto_type && selected.has_override_url);
        let pair = read(&session, id, &selected);
        assert_eq!(pair["version"]["autoType"]["dataTransferObfuscation"], 1);
        assert_eq!(
            pair["version"]["autoType"]["defaultSequence"],
            base.default_sequence.clone().unwrap()
        );
        assert_eq!(
            pair["version"]["autoType"]["associations"][1]["sequence"],
            ""
        );
        let wire =
            serde_json::to_string(&session.get_entry_history(&id.to_string()).unwrap()).unwrap();
        assert!(!wire.contains("synthetic-literal") && !wire.contains("{PASSWORD}"));
        let timeline = session.change_timeline().unwrap();
        assert_eq!(
            timeline.iter().filter(|e| e.diff.auto_type).count(),
            if index == 1 { 1 } else { 2 }
        );
        assert!(!serde_json::to_string(&timeline)
            .unwrap()
            .contains("synthetic-literal"));
    }
    for (old, new, changed) in [
        (None, Some(""), true),
        (Some(""), Some(" "), true),
        (Some("x"), Some("x"), false),
    ] {
        let (_dir, mut session, id) = fixture();
        change(&mut session, id, None, old);
        change(&mut session, id, None, new);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        assert_eq!(selected.diff.override_url, changed);
        assert!(!selected.diff.auto_type);
        let pair = read(&session, id, &selected);
        assert_eq!(pair["version"]["overrideUrl"], json!(old));
        assert_eq!(pair["current"]["overrideUrl"], json!(new));
        assert_eq!(pair["version"]["autoType"], Value::Null);
    }
}

#[test]
fn history_properties_pair_is_read_only_and_survives_reopen_restore_and_undo() {
    let (dir, mut session, id) = fixture();
    let old = config();
    let mut current = config();
    current.enabled = true;
    current.associations.reverse();
    change(
        &mut session,
        id,
        Some(old),
        Some("cmd://synthetic-old/{PASSWORD}"),
    );
    change(
        &mut session,
        id,
        Some(current),
        Some("cmd://synthetic-current/{PASSWORD}"),
    );
    let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    let expected = read(&session, id, &selected);
    session.save().unwrap();
    let before = serde_json::to_value(session.state().unwrap()).unwrap();
    assert_eq!(read(&session, id, &selected), expected);
    assert_eq!(
        serde_json::to_value(session.state().unwrap()).unwrap(),
        before
    );
    session.close();
    session
        .open(&dir.path().join("synthetic.kdbx"), "synthetic-master", None)
        .unwrap();
    assert!(session
        .get_history_entry_properties(&id.to_string(), selected.index, &selected.selection_token)
        .is_err());
    let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    assert_eq!(read(&session, id, &selected), expected);
    session
        .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
        .unwrap();
    let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    let restored = read(&session, id, &undo);
    assert_eq!(restored["current"], expected["version"]);
    assert_eq!(restored["version"], expected["current"]);
    session
        .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
        .unwrap();
    let fresh = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    assert_eq!(read(&session, id, &fresh)["current"], expected["current"]);
}

#[test]
fn history_properties_rejects_stale_selection_without_changing_session() {
    let (_dir, mut session, id) = fixture();
    change(&mut session, id, Some(config()), None);
    let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    let before = serde_json::to_value(session.state().unwrap()).unwrap();
    for (uuid, index, token) in [
        (id.to_string(), usize::MAX, selected.selection_token.clone()),
        (id.to_string(), selected.index, String::new()),
        (
            "invalid".into(),
            selected.index,
            selected.selection_token.clone(),
        ),
    ] {
        assert!(session
            .get_history_entry_properties(&uuid, index, &token)
            .is_err());
    }
    assert_eq!(
        serde_json::to_value(session.state().unwrap()).unwrap(),
        before
    );
    session.mark_dirty();
    assert!(session
        .get_history_entry_properties(&id.to_string(), selected.index, &selected.selection_token)
        .is_err());
    let fresh = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    session.save_failures = 3;
    assert!(session.is_read_only());
    assert!(session
        .get_history_entry_properties(&id.to_string(), fresh.index, &fresh.selection_token)
        .is_ok());
    session.close();
    assert!(session
        .get_history_entry_properties(&id.to_string(), fresh.index, &fresh.selection_token)
        .is_err());
}
