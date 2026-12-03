use super::super::{parse_sequence, SpecialKey};
use super::*;
fn mods(bits: u8) -> AutotypeToken {
    AutotypeToken::Modifiers(ModifierState::from_bits(bits).unwrap())
}
fn text(value: &str) -> AutotypeToken {
    AutotypeToken::Text(value.into())
}
#[test]
fn prefix_applies_to_first_atom_and_group_keeps_scope_for_each_atom() {
    let ctx = AutotypeContext::default();
    assert_eq!(
        parse_sequence("^ab", &ctx).unwrap(),
        vec![mods(2), text("a"), mods(0), text("b")]
    );
    assert_eq!(
        parse_sequence("^(ab)", &ctx).unwrap(),
        vec![mods(2), text("ab"), mods(0)]
    );
    assert_eq!(
        parse_sequence("^(a+(bc)d)e", &ctx).unwrap(),
        vec![
            mods(2),
            text("a"),
            mods(3),
            text("bc"),
            mods(2),
            text("d"),
            mods(0),
            text("e")
        ]
    );
}
#[test]
fn each_modifier_combination_applies_to_all_repeated_keys_then_releases() {
    let ctx = AutotypeContext::default();
    for mask in 0..8 {
        let prefix = format!(
            "{}{}{}",
            if mask & 2 != 0 { "^" } else { "" },
            if mask & 4 != 0 { "%" } else { "" },
            if mask & 1 != 0 { "+" } else { "" }
        );
        let mut expected = Vec::new();
        if mask != 0 {
            expected.push(mods(mask));
        }
        expected.extend([
            AutotypeToken::Key(SpecialKey::Tab),
            AutotypeToken::Key(SpecialKey::Tab),
        ]);
        if mask != 0 {
            expected.push(mods(0));
        }
        assert_eq!(
            parse_sequence(&(prefix + "{TAB 2}"), &ctx).unwrap(),
            expected
        );
    }
}
#[test]
fn single_character_commands_repeat_zero_and_enter_alias_are_bounded() {
    let ctx = AutotypeContext::default();
    assert_eq!(
        parse_sequence("{a 3}~", &ctx).unwrap(),
        vec![text("aaa"), AutotypeToken::Key(SpecialKey::Enter)]
    );
    assert_eq!(parse_sequence("^{a 0}b", &ctx).unwrap(), vec![text("b")]);
    assert_eq!(parse_sequence("{🙂 2}", &ctx).unwrap(), vec![text("🙂🙂")]);
    assert!(parse_sequence("{a 4096}", &ctx).is_ok());
    for source in ["{a 4097}", "{a -1}", "{a 1.2}", "{ab}", "{a 2 3}"] {
        assert!(parse_sequence(source, &ctx).is_err(), "{source}");
    }
}
#[test]
fn malformed_scopes_prefixes_and_depth_are_whole_plan_refusals() {
    let ctx = AutotypeContext::default();
    for source in ["^", "%", "+", ")", "(", "(^)", "a(b", "a)b", "^("] {
        assert!(parse_sequence(source, &ctx).is_err(), "{source}");
    }
    assert!(parse_sequence(&("(".repeat(64) + "a" + &")".repeat(64)), &ctx).is_ok());
    assert!(parse_sequence(&("(".repeat(65) + "a" + &")".repeat(65)), &ctx).is_err());
}
#[test]
fn raw_context_and_compiled_symbols_remain_terminal_without_modifier_leakage() {
    let mut ctx = AutotypeContext::default();
    ctx.password = "^+%~(){}".into();
    assert_eq!(
        parse_sequence("{PASSWORD}", &ctx).unwrap(),
        vec![text("^+%~(){}")]
    );
    assert_eq!(
        parse_sequence("^{PASSWORD}a", &ctx).unwrap(),
        vec![mods(2), text("^"), mods(0), text("+%~(){}"), text("a")]
    );
    let escaped = super::super::escape_value("^+%~(){}");
    assert_eq!(
        parse_sequence(&escaped, &AutotypeContext::default()).unwrap(),
        vec![text("^+%~(){}")]
    );
    assert_eq!(
        parse_sequence("^{PASSWORD}a", &AutotypeContext::default()).unwrap(),
        vec![mods(2), text(""), mods(0), text("a")]
    );
}
#[test]
fn token_event_budget_and_literal_escape_placeholder_exemption_remain_bounded() {
    let ctx = AutotypeContext::default();
    assert!(parse_sequence(&"^a+b".repeat(16383), &ctx).is_ok());
    assert!(parse_sequence(&"^a+b".repeat(16384), &ctx).is_err());
    assert!(parse_sequence(&"{^}".repeat(5000), &ctx).is_ok());
    assert!(parse_sequence(&"{a}".repeat(1025), &ctx).is_err());
}

#[test]
fn clearfield_has_exact_home_shift_end_backspace_and_fifty_ms_plan() {
    let ctx = AutotypeContext::default();
    let expected = vec![
        AutotypeToken::Key(SpecialKey::Home),
        mods(1),
        AutotypeToken::Key(SpecialKey::End),
        mods(0),
        AutotypeToken::Key(SpecialKey::Backspace),
        AutotypeToken::Delay(50),
    ];
    for source in ["{CLEARFIELD}", "{clearfield}", "{ClEaRfIeLd}"] {
        assert_eq!(parse_sequence(source, &ctx).unwrap(), expected);
    }
    assert_eq!(
        parse_sequence("{DELAY=200}{CLEARFIELD}{a 2}", &ctx).unwrap(),
        {
            let mut tokens = vec![AutotypeToken::SetDelay(200)];
            tokens.extend(expected);
            tokens.push(text("aa"));
            tokens
        }
    );
}

#[test]
fn clearfield_matches_explicit_official_sequence_in_all_eight_outer_masks_and_nested_scopes() {
    let ctx = AutotypeContext::default();
    const CANONICAL: &str = "{HOME}+({END}){BKSP}{DELAY 50}";
    for mask in 0..8 {
        let prefix = format!(
            "{}{}{}",
            if mask & 2 != 0 { "^" } else { "" },
            if mask & 4 != 0 { "%" } else { "" },
            if mask & 1 != 0 { "+" } else { "" }
        );
        for (macro_text, explicit) in [
            (
                format!("{prefix}{{CLEARFIELD}}x"),
                format!("{prefix}{CANONICAL}x"),
            ),
            (
                format!("{prefix}({{CLEARFIELD}}x)y"),
                format!("{prefix}({CANONICAL}x)y"),
            ),
            (
                format!("{prefix}(a+({{CLEARFIELD}}b)c)d"),
                format!("{prefix}(a+({CANONICAL}b)c)d"),
            ),
        ] {
            assert_eq!(
                parse_sequence(&macro_text, &ctx).unwrap(),
                parse_sequence(&explicit, &ctx).unwrap(),
                "mask {mask}"
            );
            assert_eq!(
                plan(&macro_text, &ctx, false).unwrap().len(),
                plan(&explicit, &ctx, false).unwrap().len()
            );
        }
    }
}

#[test]
fn clearfield_refuses_parameters_and_retains_exact_placeholder_key_and_group_budgets() {
    let ctx = AutotypeContext::default();
    for source in [
        "{CLEARFIELD 0}",
        "{CLEARFIELD 1}",
        "{CLEARFIELD=1}",
        "{CLEARFIELD:1}",
        "{CLEARFIELD -1}",
        "{CLEARFIELD 1.5}",
    ] {
        assert!(parse_sequence(source, &ctx).is_err(), "{source}");
    }
    assert!(parse_sequence(&"{CLEARFIELD}".repeat(256), &ctx).is_ok());
    assert!(parse_sequence(&"{CLEARFIELD}".repeat(257), &ctx).is_err());
    let keys = "{TAB 4096}".repeat(3) + "{TAB 4093}{CLEARFIELD}";
    assert!(parse_sequence(&keys, &ctx).is_ok());
    assert!(parse_sequence(&(keys + "{TAB}"), &ctx).is_err());
    assert!(parse_sequence(&("(".repeat(63) + "{CLEARFIELD}" + &")".repeat(63)), &ctx).is_ok());
    assert!(parse_sequence(&("(".repeat(64) + "{CLEARFIELD}" + &")".repeat(64)), &ctx).is_err());
}

#[test]
fn eight_guide_literal_symbols_remain_text_in_adjacent_commands_and_enclosing_scopes() {
    let ctx = AutotypeContext::default();
    let symbols = "{{}{}}{^}{+}{%}{~}{(}{)}";
    assert_eq!(
        parse_sequence(symbols, &ctx).unwrap(),
        vec![text("{}^+%~()")]
    );
    assert_eq!(
        parse_sequence(&(symbols.to_owned() + "{CLEARFIELD}" + symbols), &ctx).unwrap(),
        {
            let mut tokens = vec![text("{}^+%~()")];
            tokens.extend(parse_sequence("{HOME}+({END}){BKSP}{DELAY 50}", &ctx).unwrap());
            tokens.push(text("{}^+%~()"));
            tokens
        }
    );
    assert_eq!(
        parse_sequence(&("^(".to_owned() + symbols + ")x"), &ctx).unwrap(),
        vec![mods(2), text("{}^+%~()"), mods(0), text("x")]
    );
}
