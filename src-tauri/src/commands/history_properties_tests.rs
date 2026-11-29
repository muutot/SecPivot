use super::*;
use crate::vault::EntryInput;
use serde_json::{json, Value};

fn request(uuid: &str, index: usize, token: &str) -> HistoryPropertiesRead {
    serde_json::from_value(json!({"uuid":uuid,"index":index,"selectionToken":token})).unwrap()
}

#[test]
fn history_properties_request_requires_exact_shape() {
    for bad in [
        json!({}),
        json!({"uuid":"synthetic","index":0}),
        json!({"uuid":"synthetic","index":-1,"selectionToken":"token"}),
        json!({"uuid":"synthetic","index":0.5,"selectionToken":"token"}),
        json!({"uuid":"synthetic","index":0,"selectionToken":"token","source":"current"}),
    ] {
        assert!(serde_json::from_value::<HistoryPropertiesRead>(bad).is_err());
    }
    request("synthetic", 0, "token");
}

#[test]
fn history_properties_command_addresses_parked_session_and_refuses_closed_origin() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let a = vaults.open(&mut active.lock().unwrap(), |target| {
        target.create(&dir.path().join("a.kdbx"), "synthetic-master", "Aes", "Aes256", "None", None)?;
        let input: EntryInput = serde_json::from_value(json!({"groupUuid":"root","title":"Before","username":"","password":"","url":"","notes":""})).unwrap();
        let uuid = target.add_entry(&input)?.root.entries[0].uuid.clone();
        let input: EntryInput = serde_json::from_value(json!({"groupUuid":"root","title":"After","username":"","password":"","url":"","notes":""})).unwrap();
        target.update_entry(&uuid, &input)
    }).unwrap();
    let uuid = &a.state.root.entries[0].uuid;
    let selected = with_vault_session(&vaults, &active, Some(&a.session_id), |target| {
        target.get_entry_history(uuid)
    })
    .unwrap()[0]
        .clone();
    let b = vaults
        .open(&mut active.lock().unwrap(), |target| {
            target.create(
                &dir.path().join("b.kdbx"),
                "synthetic-master",
                "Aes",
                "Aes256",
                "None",
                None,
            )
        })
        .unwrap();
    let before = serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap();
    let pair = serde_json::to_value(
        get_for_session(
            &vaults,
            &active,
            &a.session_id,
            request(uuid, selected.index, &selected.selection_token),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(pair["version"]["autoType"], Value::Null);
    assert_eq!(pair["current"]["overrideUrl"], Value::Null);
    assert!(get_for_session(
        &vaults,
        &active,
        &b.session_id,
        request(uuid, selected.index, &selected.selection_token)
    )
    .is_err());
    assert_eq!(
        serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap(),
        before
    );
    vaults
        .close(&mut active.lock().unwrap(), Some(&a.session_id))
        .unwrap();
    assert!(get_for_session(
        &vaults,
        &active,
        &a.session_id,
        request(uuid, selected.index, &selected.selection_token)
    )
    .is_err());
}
