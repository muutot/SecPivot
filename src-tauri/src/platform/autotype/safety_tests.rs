use super::*;

fn snapshot(handle: usize, title: &str) -> WindowSnapshot {
    WindowSnapshot {
        identity: WindowIdentity {
            handle,
            process: 42,
            thread: 7,
        },
        title: title.into(),
    }
}

fn settings(window: bool, title: bool) -> AutoTypeSafetySettings {
    AutoTypeSafetySettings {
        cancel_on_window_change: window,
        cancel_on_title_change: title,
        ..Default::default()
    }
}

#[test]
fn safety_default_policy_does_not_require_native_foreground_availability() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let mut guard = SafetyGuard::new(None);
    assert!(guard.check(&store).unwrap());
    assert!(guard.check_destination(&store, Some(1)).unwrap());
}

#[test]
fn safety_window_and_title_options_are_independent_and_cancellation_is_sticky() {
    for mask in 0..8 {
        let options = AutoTypeSafetySettings {
            allow_interleaved: mask & 1 != 0,
            cancel_on_window_change: mask & 2 != 0,
            cancel_on_title_change: mask & 4 != 0,
            abort_on_windows: Vec::new(),
        };
        for (current, rejected) in [
            (snapshot(100, "Synthetic"), false),
            (snapshot(200, "Synthetic"), options.cancel_on_window_change),
            (snapshot(100, "Changed"), options.cancel_on_title_change),
        ] {
            let mut guard = SafetyGuard::new(Some(snapshot(100, "Synthetic")));
            guard.configure(0, options.clone(), true).unwrap();
            assert_eq!(guard.validate(Some(&current)), !rejected);
            assert_eq!(guard.validate(Some(&snapshot(100, "Synthetic"))), !rejected);
        }
    }
}

#[test]
fn safety_window_policy_checks_process_and_thread_reuse_of_same_handle() {
    for changed in 0..2 {
        let mut guard = SafetyGuard::new(Some(snapshot(100, "Synthetic")));
        guard.configure(0, settings(true, false), true).unwrap();
        let mut reused = snapshot(100, "Synthetic");
        if changed == 0 {
            reused.identity.process += 1;
        } else {
            reused.identity.thread += 1;
        }
        assert!(!guard.validate(Some(&reused)));
    }
}

#[test]
fn safety_missing_start_or_current_identity_fails_closed_for_enabled_controls() {
    for options in [settings(true, false), settings(false, true)] {
        let mut missing_start = SafetyGuard::new(None);
        missing_start.configure(0, options.clone(), true).unwrap();
        assert!(!missing_start.validate(Some(&snapshot(100, "Synthetic"))));
        let mut missing_current = SafetyGuard::new(Some(snapshot(100, "Synthetic")));
        missing_current.configure(0, options, true).unwrap();
        assert!(!missing_current.validate(None));
        assert!(!missing_current.validate(Some(&snapshot(100, "Synthetic"))));
    }
}

#[test]
fn safety_abort_filters_use_complete_exact_wildcard_regex_and_dash_matching() {
    for (filter, title, dashes, forbidden) in [
        ("Synthetic", "Synthetic", true, true),
        ("Synthetic", "Synthetic extended", true, false),
        ("Synthetic *", "synthetic Vault", true, true),
        ("//^Synthetic [0-9]+$//", "synthetic 42", true, true),
        ("//^Synthetic [0-9]+$//", "Synthetic abc", true, false),
        ("Synthetic - Vault", "Synthetic — Vault", true, true),
        ("Synthetic - Vault", "Synthetic — Vault", false, false),
    ] {
        let mut guard = SafetyGuard::new(Some(snapshot(100, title)));
        let options = AutoTypeSafetySettings {
            abort_on_windows: vec![filter.into()],
            ..Default::default()
        };
        guard.configure(0, options, dashes).unwrap();
        assert_eq!(guard.validate(Some(&snapshot(100, title))), !forbidden);
    }
}

#[test]
fn safety_guard_refreshes_changed_policy_without_resetting_start_or_cancelled_state() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let mut guard = SafetyGuard::new(Some(snapshot(100, "Initial")));
    guard.refresh(&store).unwrap();
    assert!(guard.validate(Some(&snapshot(100, "Changed"))));
    let mut config = store.get().unwrap();
    config.integration.auto_type_safety.cancel_on_title_change = true;
    store.set(config).unwrap();
    guard.refresh(&store).unwrap();
    assert!(!guard.validate(Some(&snapshot(100, "Changed"))));
    let mut config = store.get().unwrap();
    config.integration.auto_type_safety.cancel_on_title_change = false;
    store.set(config).unwrap();
    guard.refresh(&store).unwrap();
    assert!(!guard.validate(Some(&snapshot(100, "Initial"))));
}

#[test]
fn safety_invalid_filter_configuration_never_partially_replaces_valid_policy() {
    let mut guard = SafetyGuard::new(Some(snapshot(100, "Synthetic")));
    guard
        .configure(
            2,
            AutoTypeSafetySettings {
                abort_on_windows: vec!["Synthetic".into()],
                ..Default::default()
            },
            true,
        )
        .unwrap();
    let invalid = AutoTypeSafetySettings {
        abort_on_windows: vec!["//(//".into()],
        ..Default::default()
    };
    assert_eq!(
        guard.configure(3, invalid, false).unwrap_err(),
        "AUTOTYPE_FILTER_INVALID:1"
    );
    assert_eq!(guard.revision, Some(2));
    assert!(guard.dashes);
    assert!(!guard.validate(Some(&snapshot(100, "Synthetic"))));
}
