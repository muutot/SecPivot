use super::*;

#[test]
fn unchanged_policy_fast_path_never_acquires_or_clones_full_config() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let (revision, _, _) = store.autotype_policy_after(None).unwrap().unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = store.config.lock().unwrap();
        panic!("synthetic config mutex poison");
    }));
    assert!(result.is_err());
    assert!(store
        .autotype_policy_after(Some(revision))
        .unwrap()
        .is_none());
    assert_eq!(
        store.autotype_policy_after(None).unwrap_err(),
        "AUTOTYPE_POLICY_UNAVAILABLE"
    );
}
