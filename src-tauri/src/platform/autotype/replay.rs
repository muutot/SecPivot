//! Replay admission and cancellation, independent of UI/keyboard APIs.
//! A later replay cannot reset cancellation and resurrect earlier input.

use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

#[derive(Default)]
struct State {
    active: usize,
    cancelled: u64,
}

#[derive(Default)]
pub(super) struct ReplayCoordinator {
    state: Mutex<State>,
    wake: Condvar,
}

pub(super) struct ReplayPermit {
    coordinator: Arc<ReplayCoordinator>,
    epoch: u64,
}

impl ReplayCoordinator {
    pub(super) fn admit(self: &Arc<Self>, allow_interleaved: bool) -> Result<ReplayPermit, String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "AUTOTYPE_REPLAY_UNAVAILABLE")?;
        if !allow_interleaved && state.active != 0 {
            return Err("AUTOTYPE_REPLAY_BUSY".into());
        }
        state.active = state
            .active
            .checked_add(1)
            .ok_or("AUTOTYPE_REPLAY_UNAVAILABLE")?;
        Ok(ReplayPermit {
            coordinator: Arc::clone(self),
            epoch: state.cancelled,
        })
    }

    /// Main-thread WM_SIZE must never wait for a replay's coordinator lock.
    #[cfg(target_os = "windows")]
    pub(super) fn window_state_auto_blocked(&self) -> bool {
        self.state
            .try_lock()
            .map_or(true, |state| state.active != 0)
    }

    pub(super) fn cancel(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.cancelled = state.cancelled.wrapping_add(1);
            self.wake.notify_all();
        }
    }
}

impl ReplayPermit {
    pub(super) fn current(&self) -> bool {
        self.coordinator
            .state
            .lock()
            .is_ok_and(|state| state.cancelled == self.epoch)
    }

    /// A non-owning epoch observer cannot resurrect cancelled focus leases.
    /// It does not increment/decrement the coordinator's admitted active count.
    pub(super) fn cancellation_probe(&self) -> Arc<dyn Fn() -> bool + Send + Sync> {
        let coordinator = Arc::clone(&self.coordinator);
        let epoch = self.epoch;
        Arc::new(move || {
            coordinator
                .state
                .lock()
                .is_ok_and(|state| state.cancelled == epoch)
        })
    }

    /// Close wakes the startup wait immediately so queued secret tokens can be
    /// released. No lock survives the wait into a keyboard/focus operation.
    pub(super) fn wait(&self, delay: Duration) -> bool {
        let Ok(state) = self.coordinator.state.lock() else {
            return false;
        };
        self.coordinator
            .wake
            .wait_timeout_while(state, delay, |state| state.cancelled == self.epoch)
            .is_ok_and(|(state, _)| state.cancelled == self.epoch)
    }
}

impl Drop for ReplayPermit {
    fn drop(&mut self) {
        if let Ok(mut state) = self.coordinator.state.lock() {
            state.active = state.active.saturating_sub(1);
            self.coordinator.wake.notify_all();
        }
    }
}

pub(super) fn coordinator() -> &'static Arc<ReplayCoordinator> {
    static COORDINATOR: OnceLock<Arc<ReplayCoordinator>> = OnceLock::new();
    COORDINATOR.get_or_init(|| Arc::new(ReplayCoordinator::default()))
}

#[cfg(test)]
#[path = "replay_tests.rs"]
mod tests;
