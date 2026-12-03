use super::*;
use std::sync::{Arc, Mutex};
type Events = Arc<Mutex<Vec<(Key, Direction)>>>;
struct Device {
    events: Events,
    fail: Option<(Key, Direction)>,
    panic: Option<(Key, Direction)>,
    cleanup_gate: Option<Arc<super::super::replay::ReplayCoordinator>>,
}
impl InputDevice for Device {
    fn text(&mut self, _: &str) -> Result<(), AutotypeError> {
        Ok(())
    }
    fn key(&mut self, key: Key, direction: Direction) -> Result<(), AutotypeError> {
        self.events.lock().unwrap().push((key, direction));
        if direction == Direction::Release {
            if let Some(c) = &self.cleanup_gate {
                assert!(c.admit(true).unwrap().admit_input(false).is_err());
            }
        }
        if self.panic == Some((key, direction)) {
            panic!("synthetic input unwind");
        }
        if self.fail == Some((key, direction)) {
            return Err(failed());
        }
        Ok(())
    }
}
fn device(events: &Events) -> Device {
    Device {
        events: Arc::clone(events),
        fail: None,
        panic: None,
        cleanup_gate: None,
    }
}
fn focus() -> EntryMenuFocus {
    let _ = crate::tests::app();
    EntryMenuFocus::capture().unwrap()
}

#[test]
fn owned_input_all_masks_press_only_at_actual_key_and_release_in_reverse_order() {
    for mask in 0..8 {
        let _ = focus();
        let events: Events = Arc::default();
        {
            let mut input = OwnedInput::new(
                device(&events),
                TargetLayout {
                    expected: Some(0x409),
                },
            );
            input
                .set_modifiers(ModifierState::from_bits(mask).unwrap())
                .unwrap();
            assert!(events.lock().unwrap().is_empty());
            input.key(Key::Tab).unwrap();
        }
        let modifiers = MODIFIERS
            .iter()
            .filter(|(flag, _)| ModifierState::from_bits(mask).unwrap().contains(*flag))
            .map(|(_, key)| *key)
            .collect::<Vec<_>>();
        let expected = modifiers
            .iter()
            .map(|key| (*key, Direction::Press))
            .chain(std::iter::once((Key::Tab, Direction::Click)))
            .chain(modifiers.iter().rev().map(|key| (*key, Direction::Release)))
            .collect::<Vec<_>>();
        assert_eq!(*events.lock().unwrap(), expected);
    }
}
#[test]
fn owned_input_partial_press_failure_and_unwind_retain_cleanup_ownership() {
    for panic in [false, true] {
        let _ = focus();
        let events: Events = Arc::default();
        let mut d = device(&events);
        if panic {
            d.panic = Some((Key::Control, Direction::Press));
        } else {
            d.fail = Some((Key::Control, Direction::Press));
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut input = OwnedInput::new(
                d,
                TargetLayout {
                    expected: Some(0x409),
                },
            );
            input
                .set_modifiers(ModifierState::from_bits(7).unwrap())
                .unwrap();
            if panic {
                let _ = input.key(Key::Tab);
            } else {
                assert!(input.key(Key::Tab).is_err());
            }
        }));
        assert_eq!(result.is_err(), panic);
        assert_eq!(
            *events.lock().unwrap(),
            vec![
                (Key::Shift, Direction::Press),
                (Key::Control, Direction::Press),
                (Key::Control, Direction::Release),
                (Key::Shift, Direction::Release)
            ]
        );
    }
}
#[test]
fn owned_input_drop_attempts_remaining_release_after_error_or_panic() {
    for panic in [false, true] {
        let _ = focus();
        let events: Events = Arc::default();
        let mut d = device(&events);
        if panic {
            d.panic = Some((Key::Alt, Direction::Release));
        } else {
            d.fail = Some((Key::Alt, Direction::Release));
        }
        {
            let mut input = OwnedInput::new(
                d,
                TargetLayout {
                    expected: Some(0x409),
                },
            );
            input
                .set_modifiers(ModifierState::from_bits(7).unwrap())
                .unwrap();
            input.key(Key::Tab).unwrap();
        }
        assert_eq!(
            events
                .lock()
                .unwrap()
                .iter()
                .filter(|(_, direction)| *direction == Direction::Release)
                .map(|(key, _)| *key)
                .collect::<Vec<_>>(),
            vec![Key::Alt, Key::Control, Key::Shift]
        );
    }
}
#[test]
fn captured_layout_maps_whole_modified_text_before_input_and_uses_only_low_virtual_byte() {
    let focus = focus();
    let tokens = vec![
        AutotypeToken::Modifiers(ModifierState::CONTROL),
        AutotypeToken::Text("Ab".into()),
    ];
    let layout = TargetLayout::preflight(&tokens, Some(&focus)).unwrap();
    assert_eq!(crate::input(|s| s.map_calls), 2);
    assert!(crate::input(
        |s| s.key_actions.is_empty() && s.text.is_empty()
    ));
    let events: Events = Arc::default();
    {
        let mut input = OwnedInput::new(device(&events), layout);
        input.set_modifiers(ModifierState::CONTROL).unwrap();
        input.text('A', "A").unwrap();
    }
    assert!(events
        .lock()
        .unwrap()
        .contains(&(Key::Other(65), Direction::Click)));
    assert!(!events
        .lock()
        .unwrap()
        .contains(&(Key::Other(321), Direction::Click)));
    assert!(events
        .lock()
        .unwrap()
        .contains(&(Key::Shift, Direction::Press)));
}
#[test]
fn captured_layout_refuses_unmappable_nonbmp_unknown_shift_pressed_keys_and_changes() {
    for stage in [
        "unmappable",
        "nonbmp",
        "flags",
        "zero",
        "pressed",
        "missing",
    ] {
        let focus = focus();
        crate::input(|s| {
            if stage == "unmappable" {
                s.map_override = Some(-1);
            }
            if stage == "flags" {
                s.map_override = Some(0x841);
            }
            if stage == "zero" {
                s.map_override = Some(0);
            }
            if stage == "pressed" {
                s.physical_modifiers = 2;
            }
        });
        let tokens = vec![
            AutotypeToken::Modifiers(ModifierState::CONTROL),
            AutotypeToken::Text(if stage == "nonbmp" { "🙂" } else { "a" }.into()),
        ];
        assert!(
            TargetLayout::preflight(
                &tokens,
                if stage == "missing" {
                    None
                } else {
                    Some(&focus)
                }
            )
            .is_err(),
            "{stage}"
        );
        assert!(crate::input(
            |s| s.key_actions.is_empty() && s.text.is_empty()
        ));
    }
    let focus = focus();
    let tokens = vec![
        AutotypeToken::Modifiers(ModifierState::CONTROL),
        AutotypeToken::Text("a".into()),
    ];
    let layout = TargetLayout::preflight(&tokens, Some(&focus)).unwrap();
    crate::input(|s| s.keyboard_layout = 0x411);
    assert!(!layout.current(Some(&focus)));
}
#[test]
fn direct_token_input_preflight_refuses_text_event_and_nul_limits() {
    let focus = focus();
    assert!(
        TargetLayout::preflight(&vec![AutotypeToken::SetDelay(0); 65536], Some(&focus)).is_ok()
    );
    assert!(
        TargetLayout::preflight(&vec![AutotypeToken::SetDelay(0); 65537], Some(&focus)).is_err()
    );
    assert!(
        TargetLayout::preflight(&[AutotypeToken::Text("x".repeat(256 * 1024))], Some(&focus))
            .is_ok()
    );
    for value in ["x".repeat(256 * 1024 + 1), "a\0b".into()] {
        assert!(TargetLayout::preflight(&[AutotypeToken::Text(value)], Some(&focus)).is_err());
    }
}
#[test]
fn input_permit_remains_exclusive_during_cancellation_and_owned_key_drop() {
    let _ = focus();
    let events: Events = Arc::default();
    let coordinator = Arc::new(super::super::replay::ReplayCoordinator::default());
    let replay = coordinator.admit(true).unwrap();
    let gate = replay.admit_input(true).unwrap();
    let mut d = device(&events);
    d.cleanup_gate = Some(Arc::clone(&coordinator));
    let mut input = OwnedInput::new(
        d,
        TargetLayout {
            expected: Some(0x409),
        },
    );
    input.set_modifiers(ModifierState::CONTROL).unwrap();
    input.key(Key::Tab).unwrap();
    coordinator.cancel();
    assert!(!replay.current());
    assert!(coordinator.admit(true).unwrap().admit_input(false).is_err());
    drop(input);
    assert!(coordinator.admit(true).unwrap().admit_input(false).is_err());
    drop(gate);
    assert!(coordinator.admit(true).unwrap().admit_input(false).is_ok());
}
