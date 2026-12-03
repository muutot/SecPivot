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
        "{{S:escaped}}credential{{}ENTER{}}{{}HMACOTP{}}{TAB}{UNKNOWN}"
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
    use crate::platform::autotype::{parse_sequence, AutotypeContext, AutotypeToken};
    let max = 256 * 1024;
    assert!(expand_values(&"x".repeat(max), |_| Ok(None)).is_ok());
    assert!(expand_values(&"x".repeat(max + 1), |_| Ok(None)).is_err());
    assert!(expand_values("{S:x}", |_| Ok(Some("x".repeat(max)))).is_ok());
    assert!(expand_values("{S:x}", |_| Ok(Some("x".repeat(max + 1)))).is_err());
    for (symbol, escaped) in [
        ("{", "{{}"),
        ("}", "{}}"),
        ("^", "{^}"),
        ("+", "{+}"),
        ("%", "{%}"),
        ("~", "{~}"),
        ("(", "{(}"),
        (")", "{)}"),
    ] {
        // 87381 literal escapes use 262143 bytes; one ASCII byte reaches max.
        let literal = symbol.repeat(max / 3) + "x";
        let output = expand_values("{S:x}", |_| Ok(Some(literal.clone()))).unwrap();
        assert_eq!(output.len(), max);
        assert_eq!(output, escaped.repeat(max / 3) + "x");
        assert_eq!(
            parse_sequence(&output, &AutotypeContext::default()).unwrap(),
            vec![AutotypeToken::Text(literal.clone())]
        );
        assert!(expand_values("{S:x}", |_| Ok(Some(literal.clone() + "x"))).is_err());
        assert!(expand_values("{S:x}", |_| Ok(Some(symbol.repeat(max / 3 + 1)))).is_err());
    }
    let unicode = "{".repeat(max / 3 - 1) + "😀";
    let output = expand_values("{S:x}", |_| Ok(Some(unicode.clone()))).unwrap();
    assert_eq!(output.len(), max);
    assert_eq!(output, "{{}".repeat(max / 3 - 1) + "😀");
    assert!(expand_values("{S:x}", |_| Ok(Some(unicode.clone() + "x"))).is_err());
    assert!(expand_values(&"{TAB}".repeat(1024), |_| Ok(None)).is_ok());
    assert!(expand_values(&"{TAB}".repeat(1025), |_| Ok(None)).is_err());
}
