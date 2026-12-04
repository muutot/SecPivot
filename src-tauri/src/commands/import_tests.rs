use super::*;

const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/onepux/stored.1pux");

#[cfg(test)]
fn import_worker_test_guard() -> std::sync::MutexGuard<'static, ()> {
    static GUARD: OnceLock<Mutex<()>> = OnceLock::new();
    GUARD
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

fn open(vaults: &VaultSessions, active: &Mutex<VaultSession>, path: &Path) -> String {
    vaults
        .open(&mut active.lock().unwrap(), |session| {
            session.create(path, "synthetic-master", "Aes", "Aes256", "None", None)
        })
        .unwrap()
        .session_id
}

#[test]
fn file_type_uses_native_local_extension_or_provider_display_name() {
    let uri = Path::new("content://synthetic/document/42");
    assert!(validate_path(uri, Some("Export.1PUX")).is_ok());
    assert!(validate_path(uri, None).is_err());
    assert!(validate_path(uri, Some("Export.json")).is_err());
    assert!(validate_path(Path::new("synthetic.txt"), Some("Export.1pux")).is_err());
    assert!(validate_path(Path::new("Export.1PUX"), None).is_ok());
}

#[test]
fn native_file_preparation_rejects_wrong_format_and_reads_only_synthetic_data() {
    let dir = tempfile::tempdir().unwrap();
    let valid = dir.path().join("export.1pux");
    std::fs::write(&valid, FIXTURE).unwrap();
    let plan = prepare_file(&valid, None).unwrap();
    assert_eq!(plan.counts().items, 0);
    assert_eq!(plan.counts().unreferenced_files, 3);
    let invalid = dir.path().join("invalid.1pux");
    std::fs::write(&invalid, b"synthetic-invalid-marker").unwrap();
    let error = prepare_file(&invalid, None).err().unwrap();
    assert!(!error.contains("synthetic-invalid-marker"));
    assert!(prepare_file(&dir.path().join("missing.json"), None)
        .err()
        .unwrap()
        .contains("仅支持"));
}

#[test]
fn actual_worker_path_returns_masked_state_counts_and_one_revision() {
    let _test_guard = import_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let id = open(&vaults, &active, &dir.path().join("target.kdbx"));
    let input = dir.path().join("export.1pux");
    std::fs::write(&input, FIXTURE).unwrap();
    let before = active.lock().unwrap().state().unwrap().unwrap();
    let result = tauri::async_runtime::block_on(import_for_session(
        &vaults,
        &active,
        id,
        input.to_string_lossy().into_owned(),
        None,
        None,
    ))
    .unwrap();
    assert_eq!(result.state.revision, before.revision + 1);
    assert_eq!(result.counts.unreferenced_files, 3);
    let wire: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&result).unwrap()).unwrap();
    assert!(wire["counts"].get("unreferencedFiles").is_some());
    let fields = wire["state"]["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["name"] == "1Password")
        .unwrap()["entries"][0]["customFields"]
        .as_array()
        .unwrap();
    assert!(fields
        .iter()
        .all(|field| field["protected"] == true && field["value"] == ""));
    assert!(!serde_json::to_string(&result)
        .unwrap()
        .contains("synthetic attachment"));
}

#[test]
fn completion_after_switch_updates_only_its_parked_origin() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let a = open(&vaults, &active, &dir.path().join("a.kdbx"));
    let lifetime = with_vault_session(&vaults, &active, Some(&a), |session| {
        session.native_import_lifetime("root")
    })
    .unwrap();
    let plan = vault::prepare_1pux_import(FIXTURE).unwrap();
    let b = open(&vaults, &active, &dir.path().join("b.kdbx"));
    let before = active.lock().unwrap().require_db().unwrap().clone();
    let result = complete(&vaults, &active, &a, "root", lifetime, plan).unwrap();
    assert!(result.state.path.ends_with("a.kdbx"));
    assert_eq!(active.lock().unwrap().require_db().unwrap(), &before);
    with_vault_session(&vaults, &active, Some(&b), |session| {
        assert!(session
            .state()?
            .unwrap()
            .root
            .children
            .iter()
            .all(|g| g.name != "1Password"));
        Ok(())
    })
    .unwrap();
}

#[test]
fn closed_origin_cannot_read_or_redirect_late_completion_to_another_vault() {
    let _test_guard = import_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let a = open(&vaults, &active, &dir.path().join("a.kdbx"));
    let lifetime = with_vault_session(&vaults, &active, Some(&a), |session| {
        session.native_import_lifetime("root")
    })
    .unwrap();
    let plan = vault::prepare_1pux_import(FIXTURE).unwrap();
    open(&vaults, &active, &dir.path().join("b.kdbx"));
    vaults.close(&mut active.lock().unwrap(), Some(&a)).unwrap();
    let before = active.lock().unwrap().require_db().unwrap().clone();
    assert!(complete(&vaults, &active, &a, "root", lifetime, plan).is_err());
    // The actual orchestration rejects the closed origin before even trying a
    // missing input path. Its error must come from session admission, not I/O.
    let result = tauri::async_runtime::block_on(import_for_session(
        &vaults,
        &active,
        a,
        dir.path()
            .join("missing.1pux")
            .to_string_lossy()
            .into_owned(),
        None,
        None,
    ));
    let error = result.err().unwrap();
    assert!(!error.contains("无法读取 1PUX"));
    assert_eq!(active.lock().unwrap().require_db().unwrap(), &before);
}

#[test]
fn same_session_id_reopen_refuses_old_lifetime_and_accepts_new_lifetime() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let path = dir.path().join("same-id.kdbx");
    let id = open(&vaults, &active, &path);
    let old_lifetime = with_vault_session(&vaults, &active, Some(&id), |session| {
        session.native_import_lifetime("root")
    })
    .unwrap();
    let old_plan = vault::prepare_1pux_import(FIXTURE).unwrap();
    with_vault_session(&vaults, &active, Some(&id), |session| {
        session.close();
        session.open(&path, "synthetic-master", None)
    })
    .unwrap();
    assert_eq!(vaults.resolve_id(Some(&id)).unwrap(), id);
    let new_lifetime = with_vault_session(&vaults, &active, Some(&id), |session| {
        session.native_import_lifetime("root")
    })
    .unwrap();
    assert_ne!(new_lifetime, old_lifetime);
    let before_db = active.lock().unwrap().require_db().unwrap().clone();
    let before_state = serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap();
    let before_hash = active.lock().unwrap().local_base_hash;
    let before_file = std::fs::read(&path).unwrap();
    let refusal = complete(&vaults, &active, &id, "root", old_lifetime, old_plan);
    assert_eq!(
        refusal.err().as_deref(),
        Some("数据库会话已更换；未导入任何内容")
    );
    assert_eq!(active.lock().unwrap().require_db().unwrap(), &before_db);
    assert_eq!(
        serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap(),
        before_state
    );
    assert_eq!(active.lock().unwrap().local_base_hash, before_hash);
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
    assert_eq!(vaults.resolve_id(Some(&id)).unwrap(), id);
    assert_eq!(
        active
            .lock()
            .unwrap()
            .native_import_lifetime("root")
            .unwrap(),
        new_lifetime
    );
    let new_plan = vault::prepare_1pux_import(FIXTURE).unwrap();
    let accepted = complete(&vaults, &active, &id, "root", new_lifetime, new_plan).unwrap();
    assert_eq!(
        accepted.state.revision,
        before_state["revision"].as_u64().unwrap() + 1
    );
    assert_eq!(accepted.counts.unreferenced_files, 3);
    assert!(accepted
        .state
        .root
        .children
        .iter()
        .any(|group| group.name == "1Password"));
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
}

#[test]
fn production_worker_busy_refuses_before_input_io_and_release_allows_retry() {
    let _test_guard = import_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let path = dir.path().join("busy.kdbx");
    let id = open(&vaults, &active, &path);
    let before_db = active.lock().unwrap().require_db().unwrap().clone();
    let before_state = serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap();
    let before_file = std::fs::read(&path).unwrap();
    let permit = import_worker().clone().try_acquire_owned().unwrap();
    let refused = tauri::async_runtime::block_on(import_for_session(
        &vaults,
        &active,
        id.clone(),
        dir.path()
            .join("missing.1pux")
            .to_string_lossy()
            .into_owned(),
        None,
        None,
    ));
    assert_eq!(
        refused.err().as_deref(),
        Some("1PUX 导入任务正在进行，请稍后重试")
    );
    assert_eq!(active.lock().unwrap().require_db().unwrap(), &before_db);
    assert_eq!(
        serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap(),
        before_state
    );
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
    assert_eq!(import_worker().available_permits(), 0);
    drop(permit);
    assert_eq!(import_worker().available_permits(), 1);
    let input = dir.path().join("retry.1pux");
    std::fs::write(&input, FIXTURE).unwrap();
    let accepted = tauri::async_runtime::block_on(import_for_session(
        &vaults,
        &active,
        id,
        input.to_string_lossy().into_owned(),
        None,
        None,
    ))
    .unwrap();
    assert_eq!(
        accepted.state.revision,
        before_state["revision"].as_u64().unwrap() + 1
    );
    assert_eq!(accepted.counts.unreferenced_files, 3);
    assert_eq!(import_worker().available_permits(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
}

#[test]
fn actual_worker_parse_refusal_releases_production_permit_for_retry() {
    let _test_guard = import_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let vaults = VaultSessions::default();
    let active = Mutex::new(VaultSession::default());
    let path = dir.path().join("parse-error.kdbx");
    let id = open(&vaults, &active, &path);
    let before_db = active.lock().unwrap().require_db().unwrap().clone();
    let before_state = serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap();
    let before_file = std::fs::read(&path).unwrap();
    let invalid = dir.path().join("invalid.1pux");
    std::fs::write(&invalid, b"synthetic-worker-parse-refusal").unwrap();
    let expected_error = prepare_file(&invalid, None).err().unwrap();
    let refused = tauri::async_runtime::block_on(import_for_session(
        &vaults,
        &active,
        id.clone(),
        invalid.to_string_lossy().into_owned(),
        None,
        None,
    ));
    let error = refused.err().unwrap();
    assert_eq!(error, expected_error);
    assert!(!error.contains("synthetic-worker-parse-refusal"));
    assert_eq!(active.lock().unwrap().require_db().unwrap(), &before_db);
    assert_eq!(
        serde_json::to_value(active.lock().unwrap().state().unwrap()).unwrap(),
        before_state
    );
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
    assert_eq!(import_worker().available_permits(), 1);
    let valid = dir.path().join("valid.1pux");
    std::fs::write(&valid, FIXTURE).unwrap();
    let accepted = tauri::async_runtime::block_on(import_for_session(
        &vaults,
        &active,
        id,
        valid.to_string_lossy().into_owned(),
        None,
        None,
    ))
    .unwrap();
    assert_eq!(
        accepted.state.revision,
        before_state["revision"].as_u64().unwrap() + 1
    );
    assert_eq!(accepted.counts.unreferenced_files, 3);
    assert_eq!(import_worker().available_permits(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
}
