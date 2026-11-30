//! Public/synthetic values only; no native focus or input.
use super::*;

#[test]
fn sequence_values_resolve_once_keep_escaped_and_unknown_tokens_and_do_not_reexecute_values() {
    let mut seen = Vec::new();
    let expanded = expand_values("{{S:escaped}}{S:literal}{TAB}{UNKNOWN}", |name| {
        seen.push(name.to_owned());
        Ok((name == "S:literal").then(|| "credential{ENTER}{HMACOTP}".to_owned()))
    })
    .unwrap();
    assert_eq!(seen, ["S:literal", "TAB", "UNKNOWN"]);
    assert_eq!(
        expanded,
        "{{S:escaped}}credential{{ENTER}}{{HMACOTP}}{TAB}{UNKNOWN}"
    );
}

#[test]
fn sequence_values_refusal_and_unclosed_placeholders_do_not_return_partial_output() {
    assert!(
        expand_values("safe{S:bad}later", |_| Err(AutotypeError::Policy(
            "SYNTHETIC".into()
        )))
        .is_err()
    );
    assert!(matches!(
        expand_values("safe{UNFINISHED", |_| Ok(None)),
        Err(AutotypeError::UnclosedPlaceholder)
    ));
}

#[test]
fn sequence_values_input_output_escaping_and_placeholder_limits_are_exact() {
    assert!(expand_values(&"x".repeat(256 * 1024), |_| Ok(None)).is_ok());
    assert!(expand_values(&"x".repeat(256 * 1024 + 1), |_| Ok(None)).is_err());
    assert!(expand_values("{S:x}", |_| Ok(Some("x".repeat(256 * 1024)))).is_ok());
    assert!(expand_values("{S:x}", |_| Ok(Some("{".repeat(128 * 1024)))).is_ok());
    assert!(expand_values("{S:x}", |_| Ok(Some("{".repeat(128 * 1024 + 1)))).is_err());
    assert!(expand_values(&"{TAB}".repeat(1024), |_| Ok(None)).is_ok());
    assert!(expand_values(&"{TAB}".repeat(1025), |_| Ok(None)).is_err());
}
