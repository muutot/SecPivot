//! Bounded special-key repetitions, planned completely before native input.
use super::{AutotypeError, AutotypeToken, SpecialKey};

pub(crate) const MAX_KEY_REPETITIONS: usize = 4096;
pub(crate) const MAX_SEQUENCE_KEY_EVENTS: usize = 16_384;

/// Recognize only fixed key names. Field placeholders remain terminal values;
/// their parameters cannot become a repetition count or a native key command.
pub(crate) fn parse_key(name: &str) -> Result<Option<(SpecialKey, usize)>, AutotypeError> {
    let name = name.trim_start();
    let boundary = name.find(char::is_whitespace).unwrap_or(name.len());
    let (command, parameters) = name.split_at(boundary);
    let Some(key) = SpecialKey::from_name(command) else {
        return Ok(None);
    };
    let parameters = parameters.trim();
    let count = if parameters.is_empty() {
        1
    } else {
        parameters
            .parse::<u32>()
            .map_err(|_| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_INVALID".into()))?
            as usize
    };
    if count > MAX_KEY_REPETITIONS {
        return Err(AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()));
    }
    // Zero repetitions still require a supported command on this platform.
    key.ensure_supported()?;
    Ok(Some((key, count)))
}

pub(crate) fn append_keys(
    tokens: &mut Vec<AutotypeToken>,
    key: SpecialKey,
    count: usize,
    key_events: &mut usize,
) -> Result<(), AutotypeError> {
    let total = key_events
        .checked_add(count)
        .filter(|total| *total <= MAX_SEQUENCE_KEY_EVENTS)
        .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()))?;
    tokens
        .try_reserve(count)
        .map_err(|_| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()))?;
    tokens.extend((0..count).map(|_| AutotypeToken::Key(key)));
    *key_events = total;
    Ok(())
}

/// Direct token callers cannot bypass the planner's complete key budget or
/// platform checks. This runs before constructing any native input object.
#[cfg(desktop)]
pub(crate) fn validate_tokens(tokens: &[AutotypeToken]) -> Result<(), AutotypeError> {
    let mut key_events = 0usize;
    for token in tokens {
        if let AutotypeToken::Key(key) = token {
            key.ensure_supported()?;
            key_events += 1;
            if key_events > MAX_SEQUENCE_KEY_EVENTS {
                return Err(AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod batch_tests {
    use super::super::{parse_sequence, AutotypeContext};
    use super::*;

    #[test]
    fn fixed_repetitions_keep_zero_one_and_maximum_and_refuse_bad_counts() {
        for (name, count) in [
            ("TAB", 1),
            (" tab 0 ", 0),
            ("TAB +2", 2),
            ("TAB\t4096", 4096),
            ("TAB 0002", 2),
        ] {
            assert_eq!(parse_key(name).unwrap(), Some((SpecialKey::Tab, count)));
        }
        for name in [
            "TAB -1",
            "TAB 1.1",
            "TAB 2 3",
            "TAB 1e2",
            "TAB ４",
            "TAB 4294967296",
            "TAB 4097",
        ] {
            assert!(parse_key(name).is_err(), "{name}");
        }
        assert!(parse_key("PASSWORD 3").unwrap().is_none());
        assert!(parse_key("VKEY 9").unwrap().is_none());
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn fixed_aliases_and_function_and_numpad_names_are_case_insensitive() {
        for names in [
            ["BACKSPACE", "BKSP", "BS"],
            ["DELETE", "DEL", "DEL"],
            ["ESC", "ESCAPE", "ESC"],
            ["PAGEUP", "PGUP", "PGUP"],
            ["PAGEDOWN", "PGDN", "PGDN"],
            ["INSERT", "INS", "INS"],
            ["WIN", "LWIN", "LWIN"],
        ] {
            let expected = parse_key(names[0]).unwrap();
            for name in names {
                assert_eq!(parse_key(&name.to_lowercase()).unwrap(), expected);
            }
        }
        for n in 1..=24 {
            assert!(parse_key(&format!("F{n}")).unwrap().is_some());
        }
        for n in 0..=9 {
            assert!(parse_key(&format!("NUMPAD{n}")).unwrap().is_some());
        }
        for name in ["F0", "F25", "NUMPAD10", "VKEY", "ENTERx"] {
            assert!(parse_key(name).unwrap().is_none());
        }
    }

    #[test]
    fn full_parser_plans_all_repeats_before_returning_and_limits_aggregate() {
        let ctx = AutotypeContext::default();
        assert_eq!(
            parse_sequence("a{TAB 0}b", &ctx).unwrap(),
            vec![AutotypeToken::Text("ab".into())]
        );
        let accepted = "{TAB 4096}".repeat(4);
        assert_eq!(
            parse_sequence(&accepted, &ctx).unwrap().len(),
            MAX_SEQUENCE_KEY_EVENTS
        );
        assert!(parse_sequence(&(accepted + "{ENTER}"), &ctx).is_err());
        assert!(parse_sequence("before{TAB 4097}after", &ctx).is_err());
        assert_eq!(
            parse_sequence("{{TAB 3}}", &ctx).unwrap(),
            vec![AutotypeToken::Text("{TAB 3}".into())]
        );
    }

    #[test]
    fn planner_refuses_overflow_without_extending_existing_tokens() {
        let mut tokens = vec![AutotypeToken::Text("before".into())];
        let mut count = MAX_SEQUENCE_KEY_EVENTS;
        assert!(append_keys(&mut tokens, SpecialKey::Tab, 1, &mut count).is_err());
        assert_eq!(tokens, vec![AutotypeToken::Text("before".into())]);
        assert_eq!(count, MAX_SEQUENCE_KEY_EVENTS);
    }

    #[test]
    fn parser_literal_and_placeholder_budgets_are_complete_admission() {
        let ctx = AutotypeContext::default();
        assert!(parse_sequence(&"x".repeat(256 * 1024), &ctx).is_ok());
        assert!(parse_sequence(&"x".repeat(256 * 1024 + 1), &ctx).is_err());
        assert!(parse_sequence(&"{TAB 0}".repeat(1024), &ctx).is_ok());
        assert!(parse_sequence(&"{TAB 0}".repeat(1025), &ctx).is_err());
    }

    #[cfg(desktop)]
    #[test]
    fn direct_replay_token_admission_cannot_bypass_key_count() {
        assert!(validate_tokens(&vec![
            AutotypeToken::Key(SpecialKey::Tab);
            MAX_SEQUENCE_KEY_EVENTS
        ])
        .is_ok());
        assert!(validate_tokens(&vec![
            AutotypeToken::Key(SpecialKey::Tab);
            MAX_SEQUENCE_KEY_EVENTS + 1
        ])
        .is_err());
    }
}
