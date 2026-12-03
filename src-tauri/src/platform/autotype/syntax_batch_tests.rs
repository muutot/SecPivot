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
