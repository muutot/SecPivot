use super::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

struct MenuOwner(Arc<AtomicUsize>);
impl Drop for MenuOwner {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn request(dropped: &Arc<AtomicUsize>) -> (Request<MenuOwner>, Vec<String>) {
    let nonce = uuid::Uuid::new_v4();
    let ids = vec![
        format!("entry-menu:{nonce}:0"),
        format!("entry-menu:{nonce}:1"),
    ];
    let targets = ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            (
                id.clone(),
                Target {
                    session_id: "synthetic-owner".into(),
                    origin: (uuid::Uuid::new_v4(), 7),
                    uuid: uuid::Uuid::new_v4().to_string(),
                    action: if index == 0 {
                        Action::Username
                    } else {
                        Action::Password
                    },
                },
            )
        })
        .collect();
    (
        Request {
            _menu: MenuOwner(Arc::clone(dropped)),
            targets,
            focus: None,
            expires: Instant::now() + Duration::from_secs(120),
            lease_id: uuid::Uuid::new_v4(),
        },
        ids,
    )
}

#[test]
fn entry_menu_unknown_and_previous_nonce_preserve_new_request_and_native_owner() {
    let dropped = Arc::new(AtomicUsize::new(0));
    let (previous, old_ids) = request(&dropped);
    let (current, ids) = request(&dropped);
    let mut slot = Some(previous);
    let _ = slot.replace(current);
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    for unknown in [old_ids[0].as_str(), "entry-menu:unrelated:0"] {
        assert!(take_request(&mut slot, unknown).is_none());
        assert!(slot.as_ref().unwrap().targets.contains_key(&ids[0]));
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
    let _ = slot.take();
    assert_eq!(dropped.load(Ordering::SeqCst), 2);
}

#[test]
fn entry_menu_valid_action_consumes_entire_request_once_and_moves_native_owner() {
    let dropped = Arc::new(AtomicUsize::new(0));
    {
        let (current, ids) = request(&dropped);
        let mut slot = Some(current);
        let mut taken = take_request(&mut slot, &ids[1]).unwrap();
        assert!(slot.is_none());
        assert!(matches!(
            taken.targets.remove(&ids[1]).unwrap().action,
            Action::Password
        ));
        assert!(take_request(&mut slot, &ids[1]).is_none());
        assert!(take_request(&mut slot, &ids[0]).is_none());
        assert_eq!(dropped.load(Ordering::SeqCst), 0);
    }
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
}

#[test]
fn entry_menu_native_labels_escape_ampersands_and_use_empty_fallback() {
    assert_eq!(text("A&B && C", "Untitled"), "A&&B &&&& C");
    assert_eq!(text("", "Untitled"), "Untitled");
    assert_eq!(text("Synthetic 🔑", "Untitled"), "Synthetic 🔑");
}

fn activity(now: Instant) -> FocusActivity {
    FocusActivity {
        id: uuid::Uuid::new_v4(),
        origins: vec![("synthetic-owner".into(), (uuid::Uuid::new_v4(), 1))],
        focus: None,
        phase: FocusPhase::Popup,
        expires: now + Duration::from_secs(120),
    }
}

#[test]
fn entry_menu_activity_release_requires_current_id_phase_and_expiry_when_requested() {
    let now = Instant::now();
    let current = activity(now);
    assert!(current.matches_release(current.id, Some(FocusPhase::Popup), false, now));
    assert!(current.matches_release(current.id, None, false, now));
    assert!(!current.matches_release(uuid::Uuid::new_v4(), None, false, now));
    assert!(!current.matches_release(current.id, Some(FocusPhase::Action), false, now));
    assert!(!current.matches_release(current.id, None, true, now));
    assert!(current.matches_release(current.id, None, true, current.expires));
}

#[test]
fn entry_menu_activity_only_current_unexpired_popup_transitions_to_ten_second_action() {
    let now = Instant::now();
    let mut current = activity(now);
    let original = current.expires;
    assert!(!current.begin_action(uuid::Uuid::new_v4(), now));
    assert_eq!(current.expires, original);
    assert!(!current.begin_action(current.id, original));
    assert!(matches!(current.phase, FocusPhase::Popup));
    assert!(current.begin_action(current.id, now));
    assert!(matches!(current.phase, FocusPhase::Action));
    assert_eq!(current.expires, now + Duration::from_secs(10));
    assert!(!current.begin_action(current.id, now));
    assert!(!current.matches_release(current.id, Some(FocusPhase::Popup), false, now));
    assert!(current.matches_release(current.id, Some(FocusPhase::Action), false, now));
}

#[test]
fn entry_menu_old_popup_deadline_cannot_expire_a_newer_action_phase_early() {
    let now = Instant::now();
    let mut current = activity(now);
    let old_deadline = current.expires;
    assert!(current.begin_action(current.id, now + Duration::from_secs(119)));
    assert!(!current.matches_release(current.id, None, true, old_deadline));
    assert!(current.matches_release(current.id, None, true, now + Duration::from_secs(129)));
}
