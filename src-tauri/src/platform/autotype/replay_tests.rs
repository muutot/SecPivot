use super::*;
use std::sync::mpsc;

#[test]
fn replay_coordinator_refuses_busy_noninterleaved_replay_until_owner_drops() {
    let coordinator = Arc::new(ReplayCoordinator::default());
    {
        let first = coordinator.admit(false).unwrap();
        assert!(first.current());
        assert_eq!(
            coordinator.admit(false).err().unwrap(),
            "AUTOTYPE_REPLAY_BUSY"
        );
    }
    assert!(coordinator.admit(false).unwrap().current());
}

#[test]
fn replay_coordinator_interleaved_owners_keep_busy_admission_until_all_drop() {
    let coordinator = Arc::new(ReplayCoordinator::default());
    let first = coordinator.admit(false).unwrap();
    let second = coordinator.admit(true).unwrap();
    assert!(first.current() && second.current());
    drop(first);
    assert_eq!(
        coordinator.admit(false).err().unwrap(),
        "AUTOTYPE_REPLAY_BUSY"
    );
    drop(second);
    assert!(coordinator.admit(false).is_ok());
}

#[test]
fn replay_cancelled_epochs_never_revive_when_new_interleaved_owners_are_admitted() {
    let coordinator = Arc::new(ReplayCoordinator::default());
    let first = coordinator.admit(true).unwrap();
    let second = coordinator.admit(true).unwrap();
    coordinator.cancel();
    let next = coordinator.admit(true).unwrap();
    assert!(!first.current() && !second.current());
    assert!(next.current());
    coordinator.cancel();
    let latest = coordinator.admit(true).unwrap();
    assert!(!first.current() && !second.current() && !next.current());
    assert!(latest.current());
    drop((first, second, next, latest));
    assert!(coordinator.admit(false).is_ok());
}

#[test]
fn replay_cancel_wakes_startup_wait_without_waiting_for_deadline() {
    let coordinator = Arc::new(ReplayCoordinator::default());
    let permit = coordinator.admit(false).unwrap();
    let (ready_tx, ready_rx) = mpsc::channel();
    let (complete_tx, complete_rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        ready_tx.send(()).unwrap();
        complete_tx
            .send(permit.wait(Duration::from_secs(30)))
            .unwrap();
    });
    ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    coordinator.cancel();
    let result = complete_rx.recv_timeout(Duration::from_secs(1));
    worker.join().unwrap();
    assert!(!result.unwrap());
    assert!(coordinator.admit(false).is_ok());
}

#[test]
fn replay_normal_wait_and_other_owner_drop_preserve_current_epoch() {
    let coordinator = Arc::new(ReplayCoordinator::default());
    let first = coordinator.admit(true).unwrap();
    let second = coordinator.admit(true).unwrap();
    assert!(first.wait(Duration::ZERO));
    drop(second);
    assert!(first.wait(Duration::ZERO));
    coordinator.cancel();
    assert!(!first.wait(Duration::ZERO));
}

#[test]
fn replay_admission_refuses_active_count_overflow_without_mutating_it() {
    let coordinator = Arc::new(ReplayCoordinator::default());
    coordinator.state.lock().unwrap().active = usize::MAX;
    assert_eq!(
        coordinator.admit(true).err().unwrap(),
        "AUTOTYPE_REPLAY_UNAVAILABLE"
    );
    assert_eq!(coordinator.state.lock().unwrap().active, usize::MAX);
}
