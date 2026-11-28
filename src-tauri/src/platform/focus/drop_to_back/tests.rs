use super::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

const OWN: u32 = 7;
const ORIGIN: usize = 1;

#[test]
fn expired_copy_admission_prevents_the_final_activation_request() {
    let fixture = Fixture::new();
    assert!(!handoff_if(&fixture, ORIGIN, OWN, || false));
    assert!(fixture.requests.borrow().is_empty());
    assert!(handoff_if(&fixture, ORIGIN, OWN, || true));
    assert_eq!(*fixture.requests.borrow(), vec![2]);
}

fn normal(process_id: u32) -> WindowInfo {
    WindowInfo {
        process_id,
        visible: true,
        enabled: true,
        titled: true,
        minimized: false,
        excluded_style: false,
        shell: false,
    }
}

struct Fixture {
    foreground: Cell<usize>,
    windows: RefCell<HashMap<usize, WindowInfo>>,
    order: HashMap<usize, usize>,
    requests: RefCell<Vec<usize>>,
    queries: Cell<usize>,
    candidate_reads: Cell<usize>,
    change: Cell<u8>,
    accepted: bool,
}

impl Fixture {
    fn new() -> Self {
        Self {
            foreground: Cell::new(ORIGIN),
            windows: RefCell::new(HashMap::from([(ORIGIN, normal(OWN)), (2, normal(8))])),
            order: HashMap::from([(ORIGIN, 2)]),
            requests: RefCell::new(Vec::new()),
            queries: Cell::new(0),
            candidate_reads: Cell::new(0),
            change: Cell::new(0),
            accepted: true,
        }
    }
}

impl WindowApi for Fixture {
    fn foreground(&self) -> usize {
        self.foreground.get()
    }

    fn next(&self, window: usize) -> usize {
        self.queries.set(self.queries.get() + 1);
        *self.order.get(&window).unwrap_or(&0)
    }

    fn info(&self, window: usize) -> Option<WindowInfo> {
        if window == 2 {
            let reads = self.candidate_reads.get() + 1;
            self.candidate_reads.set(reads);
            if reads == 2 {
                match self.change.get() {
                    1 => self.foreground.set(99),
                    2 => {
                        self.windows.borrow_mut().remove(&window);
                    }
                    3 => {
                        self.windows
                            .borrow_mut()
                            .get_mut(&window)
                            .unwrap()
                            .process_id = OWN
                    }
                    4 => self.windows.borrow_mut().get_mut(&window).unwrap().visible = false,
                    5 => {
                        self.windows
                            .borrow_mut()
                            .get_mut(&window)
                            .unwrap()
                            .process_id = 99
                    }
                    _ => {}
                }
            }
        }
        self.windows.borrow().get(&window).copied()
    }

    fn activate(&self, window: usize) -> bool {
        self.requests.borrow_mut().push(window);
        self.accepted
    }
}

#[test]
fn accepted_request_uses_next_window_without_minimizing_or_forcing_focus() {
    let f = Fixture::new();
    assert!(handoff(&f, ORIGIN, OWN));
    assert_eq!(*f.requests.borrow(), [2]);
    assert_eq!(f.foreground.get(), ORIGIN); // API acceptance is not focus confirmation.
}

#[test]
fn absent_foreground_foreign_origin_and_changed_focus_never_request_activation() {
    for mode in 0..4 {
        let f = Fixture::new();
        match mode {
            0 => f.foreground.set(0),
            1 => f.foreground.set(99),
            2 => f.windows.borrow_mut().get_mut(&ORIGIN).unwrap().process_id = 99,
            _ => {
                f.windows.borrow_mut().remove(&ORIGIN);
            }
        }
        assert!(!handoff(&f, ORIGIN, OWN));
        assert!(f.requests.borrow().is_empty());
        assert_eq!(f.queries.get(), 0);
    }
    assert!(!handoff(&Fixture::new(), 0, OWN));
}

#[test]
fn own_hidden_untitled_disabled_minimized_tool_and_shell_windows_are_skipped() {
    let mut blocked = Vec::new();
    for mode in 0..8 {
        let mut i = normal(8);
        match mode {
            0 => i.process_id = OWN,
            1 => i.process_id = 0,
            2 => i.visible = false,
            3 => i.enabled = false,
            4 => i.titled = false,
            5 => i.minimized = true,
            6 => i.excluded_style = true,
            _ => i.shell = true,
        }
        blocked.push(i);
    }
    for info in blocked {
        let mut f = Fixture::new();
        f.windows.borrow_mut().insert(2, info);
        f.windows.borrow_mut().insert(3, normal(9));
        f.order.insert(2, 3);
        assert!(handoff(&f, ORIGIN, OWN));
        assert_eq!(*f.requests.borrow(), [3]);
    }
}

#[test]
fn stale_or_reused_candidate_and_late_focus_change_refuse_activation() {
    for mode in 1..=5 {
        let f = Fixture::new();
        f.change.set(mode);
        assert!(!handoff(&f, ORIGIN, OWN));
        assert!(f.requests.borrow().is_empty());
    }
}

#[test]
fn refusal_and_no_candidate_return_false_without_retry() {
    let mut f = Fixture::new();
    f.accepted = false;
    assert!(!handoff(&f, ORIGIN, OWN));
    assert_eq!(*f.requests.borrow(), [2]);
    f.requests.borrow_mut().clear();
    f.windows.borrow_mut().remove(&2);
    assert!(!handoff(&f, ORIGIN, OWN));
    assert!(f.requests.borrow().is_empty());
    f.order.clear();
    assert!(!handoff(&f, ORIGIN, OWN));
}

#[test]
fn changing_z_order_cycles_and_unbounded_chains_are_bounded() {
    for back in [ORIGIN, 2] {
        let mut f = Fixture::new();
        f.windows.borrow_mut().get_mut(&2).unwrap().titled = false;
        f.order.insert(2, back);
        assert!(!handoff(&f, ORIGIN, OWN));
        assert_eq!(f.queries.get(), 2);
        assert!(f.requests.borrow().is_empty());
    }
    let mut f = Fixture::new();
    for id in 2..=MAX_WINDOWS + 2 {
        f.windows.borrow_mut().insert(id, normal(OWN));
        f.order.insert(id - 1, id);
    }
    assert!(!handoff(&f, ORIGIN, OWN));
    assert_eq!(f.queries.get(), MAX_WINDOWS);
    assert!(f.requests.borrow().is_empty());
    // The last permitted step can still find a valid target.
    f.windows.borrow_mut().insert(MAX_WINDOWS + 1, normal(8));
    assert!(handoff(&f, ORIGIN, OWN));
    assert_eq!(*f.requests.borrow(), [MAX_WINDOWS + 1]);
}
