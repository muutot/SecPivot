use super::*;
#[test]
fn non_windows_modified_text_refusal_and_named_key_admission_are_explicit() {
    let tokens = vec![
        AutotypeToken::Modifiers(ModifierState::CONTROL),
        AutotypeToken::Text("a".into()),
    ];
    assert!(TargetLayout::preflight(&tokens, None).is_err());
    assert!(TargetLayout::preflight(
        &[
            AutotypeToken::Modifiers(ModifierState::CONTROL),
            AutotypeToken::Key(super::super::SpecialKey::Tab)
        ],
        None
    )
    .is_ok());
    assert!(TargetLayout::preflight(&[AutotypeToken::Text("ordinary🙂".into())], None).is_ok());
}
