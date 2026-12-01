use super::*;

#[test]
fn official_delay_commands_have_distinct_wait_and_interval_tokens() {
    for (source, delay, set) in [
        ("{DELAY 0}", 0, false),
        ("{delay 35}", 35, false),
        ("{DELAY=0}", 0, true),
        ("{ DELAY=12 ignored}", 12, true),
        ("{DELAY 4294967295}", u32::MAX, false),
    ] {
        let tokens = parse_sequence(source, &AutotypeContext::default()).unwrap();
        assert_eq!(tokens.len(), 1);
        match (&tokens[0], set) {
            (AutotypeToken::Delay(value), false) | (AutotypeToken::SetDelay(value), true) => {
                assert_eq!(*value, delay)
            }
            _ => panic!("wrong delay token"),
        }
    }
    for source in [
        "{DELAY}",
        "{DELAY -1}",
        "{DELAY 1.5}",
        "{DELAY 4294967296}",
        "{DELAY=}",
        "{DELAY=x}",
    ] {
        assert!(matches!(
            parse_sequence(source, &AutotypeContext::default()),
            Err(AutotypeError::Policy(_))
        ));
    }
}

#[cfg(desktop)]
#[test]
fn replay_pacing_has_no_initial_wait_and_distinguishes_global_zero_from_inline_zero() {
    use std::time::Duration;
    assert_eq!(timing::default_interval(-1), 35);
    assert_eq!(timing::default_interval(0), 1);
    assert_eq!(timing::default_interval(100), 100);
    let mut clock = timing::ReplayClock::new(-1);
    assert_eq!(clock.before_input(), None);
    assert_eq!(
        clock.remaining(Duration::from_millis(35)),
        Duration::from_millis(35)
    );
    clock.mark_input();
    assert_eq!(clock.before_input(), Some(Duration::from_millis(35)));
    assert_eq!(clock.after_tab(), Some(Duration::from_millis(35)));
    assert!(clock.remaining(Duration::from_millis(35)) <= Duration::from_millis(35));
    clock.set_delay(0);
    assert_eq!(clock.before_input(), Some(Duration::ZERO));
    clock.set_delay(100);
    assert_eq!(clock.after_tab(), None);
    clock.set_delay(u32::MAX);
    assert_eq!(
        clock.before_input(),
        Some(Duration::from_millis(u64::from(u32::MAX)))
    );
}
