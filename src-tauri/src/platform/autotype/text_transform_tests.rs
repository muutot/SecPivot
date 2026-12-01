use super::*;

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
