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

#[test]
fn configured_clearfield_bypasses_resolver_and_all_terminal_values_cannot_introduce_it() {
    use crate::platform::autotype::{parse_sequence, AutotypeContext, AutotypeToken};
    let configured = expand_values("{clearfield}", |_| {
        panic!("configured command must not resolve a field")
    })
    .unwrap();
    assert_eq!(configured, "{CLEARFIELD}");
    for source in ["{S:PIN}", "{PASSWORD}"] {
        let output = expand_values(source, |_| Ok(Some("{CLEARFIELD}^+%~(){}".into()))).unwrap();
        assert_eq!(
            parse_sequence(&output, &AutotypeContext::default()).unwrap(),
            vec![AutotypeToken::Text("{CLEARFIELD}^+%~(){}".into())]
        );
    }
    let transformed = expand_values("{T-CONV:/%7BCLEARFIELD%7D/uri-dec/}", |_| Ok(None)).unwrap();
    assert_eq!(
        parse_sequence(&transformed, &AutotypeContext::default()).unwrap(),
        vec![AutotypeToken::Text("{CLEARFIELD}".into())]
    );
}

#[test]
fn picker_source_refuses_clearfield_without_resolution_and_accepts_escaped_terminal_spelling() {
    use crate::platform::autotype::picking;
    for source in ["{CLEARFIELD}", "before{clearfield}after"] {
        let error = picking::compile_source(source, &mut |_| {
            panic!("clearfield must refuse before field resolution")
        })
        .unwrap_err();
        assert!(
            matches!(error, AutotypeError::Policy(ref value) if value == "AUTOTYPE_CHARACTER_SELECTION_INVALID")
        );
    }
    assert_eq!(
        picking::compile_source("{{}CLEARFIELD{}}", &mut |_| Ok(None)).unwrap(),
        "{CLEARFIELD}"
    );
    assert_eq!(
        picking::compile_source("{S:PIN}", &mut |_| Ok(Some("{CLEARFIELD}".into()))).unwrap(),
        "{CLEARFIELD}"
    );
}

#[test]
fn both_modern_guide_pickchars_examples_keep_default_password_source_and_exact_count() {
    use crate::platform::autotype::{picking, syntax, AutotypeContext};
    for (source, count) in [("{PICKCHARS}", 0), ("{PICKCHARS:Password:C=3}", 3)] {
        let mut seen = Vec::new();
        let expanded = expand_values_with_picks(source, |name| {
            seen.push(name.to_owned());
            Ok(Some("a😀b".into()))
        })
        .unwrap();
        assert_eq!(seen, ["PASSWORD"]);
        let plans = syntax::plan(&expanded, &AutotypeContext::default(), true).unwrap();
        let picking::ReplayStep::Pick(spec, _) = &plans[0] else {
            panic!("expected native pick plan");
        };
        assert_eq!(spec.count, count);
        assert_eq!(spec.source, "a😀b");
    }
    let mut resolved = 0;
    assert!(expand_values_with_picks("{PICKCHARS:Password:C=3}", |_| {
        resolved += 1;
        Ok(Some("{CLEARFIELD}".into()))
    })
    .is_err());
    assert_eq!(resolved, 1);
}
