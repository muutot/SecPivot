use super::*;

#[test]
fn text_case_aliases_use_deterministic_unicode_scalar_mappings() {
    for mode in ["u", "upper", "U", "UPPER"] {
        for (input, expected) in [
            ("", ""),
            ("aßﬃé中😀", "ASSFFIÉ中😀"),
            ("iıİ", "IIİ"),
            ("{enter}", "{{ENTER}}"),
        ] {
            assert_eq!(
                projected(&format!("{{T-CONV:|{{USERNAME}}|{mode}|}}"), input).unwrap(),
                expected
            );
        }
    }
    for mode in ["l", "lower", "L", "LOWER"] {
        for (input, expected) in [
            ("", ""),
            ("ABCÉ中😀", "abcé中😀"),
            ("İIΣΟΣ", "i\u{0307}iσοσ"),
        ] {
            assert_eq!(
                projected(&format!("{{T-CONV:|{{USERNAME}}|{mode}|}}"), input).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn casing_vectors_compare_complete_pinned_official_method_with_explicit_culture_differences() {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        sequence: String,
        expected_native: String,
        expected_official: String,
        compatible: bool,
        difference: Option<String>,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/autotype-casing-official.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 84);
    let mut agreement = 0;
    let mut differences = 0;
    for case in cases {
        assert!(projected(&case.sequence, "unused").unwrap() == case.expected_native);
        if case.compatible {
            assert!(case.expected_native == case.expected_official && case.difference.is_none());
            agreement += 1;
        } else {
            assert!(case.expected_native != case.expected_official && case.difference.is_some());
            differences += 1;
        }
    }
    assert_eq!((agreement, differences), (66, 18));
}

#[test]
fn strict_text_decoders_accept_empty_canonical_padding_mixed_hex_and_unicode() {
    for (sequence, expected) in [
        ("{T-CONV:||base64-dec|}", ""),
        ("{T-CONV:|Zg==|base64-dec|}", "f"),
        ("{T-CONV:|Zm8=|BASE64-DEC|}", "fo"),
        ("{T-CONV:|Zm9v|base64-dec|}", "foo"),
        ("{T-CONV:|8J+YgA==|base64-dec|}", "😀"),
        ("{T-CONV:||hex-dec|}", ""),
        ("{T-CONV:|e4B8aD|HEX-DEC|}", "中"),
        ("{T-CONV:|00|hex-dec|}", "\0"),
        ("{T-CONV:|7B454E5445527D|hex-dec|}", "{{ENTER}}"),
        ("{T-CONV:|e0VOVEVSfQ==|base64-dec|}", "{{ENTER}}"),
    ] {
        assert_eq!(projected(sequence, "unused").unwrap(), expected);
    }
}

#[test]
fn strict_text_decoder_refusals_remain_static_after_partial_output_and_invalid_utf8() {
    for mode in ["base64-dec", "hex-dec"] {
        let malformed = if mode == "base64-dec" {
            vec![
                "Zg", "Zg=", "Zg===", "Zh==", "Zm9v=", "Zg==x", " Zg==", "Zg==\n", "_w==", "/w==",
                "wK8=", "7aCA",
            ]
        } else {
            vec!["0", "GG", "0x41", "4 1", "41\n", "FF", "c0af", "EDa080"]
        };
        for value in malformed {
            let error = projected(&format!("{{T-CONV:|{{USERNAME}}|{mode}|}}"), value).unwrap_err();
            assert!(
                matches!(error,AutotypeError::Policy(ref code) if code=="AUTOTYPE_TRANSFORM_INVALID")
            );
        }
    }
    for (mode, value) in [
        ("base64-dec", format!("{}!", "QUFB".repeat(1024))),
        ("hex-dec", format!("{}GG", "41".repeat(1024))),
    ] {
        assert!(
            matches!(projected(&format!("{{T-CONV:|{{USERNAME}}|{mode}|}}"),&value),Err(AutotypeError::Policy(ref code)) if code=="AUTOTYPE_TRANSFORM_INVALID")
        );
    }
}

#[test]
fn decoded_command_braces_are_terminal_and_fixed_modes_parse_before_resolver_calls() {
    let sequence = projected("{T-CONV:|e0VOVEVSfQ==|base64-dec|}", "unused").unwrap();
    let context = AutotypeContext {
        username: String::new(),
        password: String::new(),
        title: String::new(),
        url: String::new(),
        notes: String::new(),
        password_reference_used: false,
    };
    assert_eq!(
        parse_sequence(&sequence, &context).unwrap(),
        vec![AutotypeToken::Text("{ENTER}".into())]
    );
    let output = projected(
        "{T-CONV:|{USERNAME}|u|}",
        "|lower|{HMACOTP}{REF:P@I:source}",
    )
    .unwrap();
    assert!(output == "|LOWER|{{HMACOTP}}{{REF:P@I:SOURCE}}");
    for sequence in [
        "{T-CONV:|{USERNAME}|raw|}",
        "{T-CONV:|{USERNAME}|{USERNAME}|}",
        "{T-CONV:|{USERNAME}|upper|extra}",
        "{T-CONV:|{HMACOTP}|base64-dec|}",
        "{T-CONV:|{T-CONV:|x|hex|}|lower|}",
    ] {
        let mut calls = 0;
        assert!(values::expand_values(sequence, |_| {
            calls += 1;
            Ok(Some("Public fixture".into()))
        })
        .is_err());
        assert_eq!(calls, 0);
    }
}

#[test]
fn case_decoders_enforce_utf8_expansion_and_shared_output_placeholder_budgets() {
    let max = 256 * 1024;
    assert_eq!(
        projected("{T-CONV:|{USERNAME}|u|}", &"a".repeat(max))
            .unwrap()
            .len(),
        max
    );
    assert!(projected("X{T-CONV:|{USERNAME}|u|}", &"a".repeat(max)).is_err());
    assert!(projected("{T-CONV:|{USERNAME}|u|}", &"ΐ".repeat(max / 2)).is_err());
    assert!(projected("{T-CONV:|{USERNAME}|l|}", &"İ".repeat(max / 2)).is_err());
    assert_eq!(
        projected("{T-CONV:|{USERNAME}|u|}", &"{".repeat(max / 2))
            .unwrap()
            .len(),
        max
    );
    assert!(projected("{T-CONV:|{USERNAME}|u|}", &"{".repeat(max / 2 + 1)).is_err());
    assert_eq!(
        projected("{T-CONV:|{USERNAME}|base64-dec|}", &"QUFB".repeat(max / 4))
            .unwrap()
            .len(),
        max / 4 * 3
    );
    assert!(projected(
        "{T-CONV:|{USERNAME}|base64-dec|}",
        &"QUFB".repeat(max / 4 + 1)
    )
    .is_err());
    assert_eq!(
        projected("{T-CONV:|{USERNAME}|hex-dec|}", &"41".repeat(max / 2))
            .unwrap()
            .len(),
        max / 2
    );
    assert!(projected("{T-CONV:|{USERNAME}|hex-dec|}", &"41".repeat(max / 2 + 1)).is_err());
    let allowed = format!("{{T-CONV:|{}|upper|}}", "{USERNAME}".repeat(1023));
    assert_eq!(projected(&allowed, "x").unwrap().len(), 1023);
    let refused = format!("{{T-CONV:|{}|upper|}}", "{USERNAME}".repeat(1024));
    assert!(projected(&refused, "x").is_err());
}

fn projected(sequence: &str, value: &str) -> Result<String, AutotypeError> {
    values::expand_values(sequence, |name| {
        Ok((name == "USERNAME").then(|| value.into()))
    })
}

#[test]
fn fixed_utf8_conversion_vectors_cover_base64_hex_and_uri_dialects() {
    for (sequence, expected) in [
        ("{T-CONV:/f/base64/}", "Zg=="),
        ("{T-CONV:/foo/base64/}", "Zm9v"),
        ("{T-CONV:/中/hex/}", "E4B8AD"),
        ("{T-CONV:|a b+/中|uri|}", "a%20b%2B%2F%E4%B8%AD"),
        ("{T-CONV:|a%20b+%2F%E4%B8%AD|uri-dec|}", "a b+/中"),
        ("{T-CONV:|AZaz09-._~|URI|}", "AZaz09-._~"),
    ] {
        assert_eq!(projected(sequence, "unused").unwrap(), expected);
    }
}

#[test]
fn literal_conversion_matches_complete_official_bodies_with_explicit_strict_differences() {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        id: String,
        sequence: String,
        expected: String,
        compatible: bool,
        #[serde(default)]
        expected_native_refusal: bool,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/autotype-transforms-official.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 54);
    let mut compatible = 0;
    let mut differences = 0;
    for case in cases {
        let result = projected(&case.sequence, "unused");
        if case.compatible {
            let escaped = case.expected.replace('{', "{{").replace('}', "}}");
            assert_eq!(result.unwrap(), escaped, "{}", case.id);
            compatible += 1;
        } else if case.expected_native_refusal {
            assert!(result.is_err(), "{}", case.id);
            assert!(!case.expected.is_empty(), "official retains malformed data");
            differences += 1;
        } else {
            // .NET Framework preserves its legacy URI punctuation dialect;
            // the supported encoder deliberately uses RFC3986 unreserved ASCII.
            assert_eq!(result.unwrap(), "%21%27%28%29%2A");
            assert_eq!(case.expected, "!'()*");
            differences += 1;
        }
    }
    assert_eq!((compatible, differences), (49, 5));
}

#[test]
fn resolved_delimiters_and_keys_are_terminal_text_and_cannot_change_conversion_parameters() {
    assert_eq!(
        projected("{T-CONV:|{USERNAME}|hex|}", "|raw|{ENTER}").unwrap(),
        "7C7261777C7B454E5445527D"
    );
    let expanded = projected("{T-CONV:|%7BENTER%7D|uri-dec|}", "unused").unwrap();
    assert_eq!(expanded, "{{ENTER}}");
    let context = AutotypeContext {
        username: String::new(),
        password: String::new(),
        title: String::new(),
        url: String::new(),
        notes: String::new(),
        password_reference_used: false,
    };
    assert_eq!(
        parse_sequence(&expanded, &context).unwrap(),
        vec![AutotypeToken::Text("{ENTER}".into())]
    );
}

#[test]
fn malformed_modes_utf8_percent_and_deferred_hotp_refuse_before_resolving_values() {
    for sequence in [
        "{T-CONV:|x|raw|}",
        "{T-CONV:axabase64a}",
        "{T-CONV:|x|hex|extra}",
        "{T-CONV:|%|uri-dec|}",
        "{T-CONV:|%GG|uri-dec|}",
        "{T-CONV:|%C0%AF|uri-dec|}",
        "{T-CONV:|{HMACOTP}|hex|}",
        "{T-CONV:|{USERNAME}|{USERNAME}|}",
    ] {
        assert!(projected(sequence, "synthetic").is_err(), "{sequence}");
    }
}

#[test]
fn conversion_allocation_and_placeholder_bounds_refuse_large_expansion() {
    assert!(projected("{T-CONV:|{USERNAME}|hex|}", &"a".repeat(131_073)).is_err());
    assert!(projected("{T-CONV:|{USERNAME}|uri|}", &"中".repeat(30_000)).is_err());
    let sequence = format!("{{T-CONV:|{}|hex|}}", "{USERNAME}".repeat(1024));
    assert!(projected(&sequence, "x").is_err());
}
