use super::*;

fn spec(request: &str, source: &str) -> picking::PickSpec {
    let request = picking::request(request).unwrap().unwrap();
    let token = picking::encode(request, source.into()).unwrap();
    picking::decode(&token[1..token.len() - 1]).unwrap()
}

#[test]
fn character_request_options_and_encoded_payload_are_bounded_and_redacted() {
    let ordinary = spec("PICKCHARS:username:count=2,hide=no,id=shared", "synthetic");
    assert_eq!(ordinary.count, 2);
    assert_eq!(ordinary.hidden, Some(false));
    assert_eq!(ordinary.key, "id:shared");
    assert!(!format!("{ordinary:?}").contains("synthetic"));
    let legacy = spec("PICKPASSWORDCHARS:3", "abcdef");
    assert_eq!(legacy.count, 3);
    assert_eq!(
        picking::request("PICKCHARS:custom").unwrap().unwrap().field,
        "S:custom"
    );
    assert!(picking::request("PICKCHARS::count=4097").is_err());
    assert!(picking::request(&format!("PICKCHARS::id={}", "x".repeat(513))).is_err());
    assert!(picking::decode("SECPIVOT-PICK:not base64").is_err());
    assert!(picking::encode(
        picking::request("PICKCHARS").unwrap().unwrap(),
        "x".repeat(4097)
    )
    .is_err());
}

#[test]
fn character_selection_preserves_repeated_utf16_positions_and_refuses_surrogate_fragments() {
    let selected_spec = spec("PICKCHARS::count=3", "A😀B");
    assert_eq!(selected_spec.selected(&[1, 2, 0]).unwrap(), "😀A");
    assert_eq!(selected_spec.selected(&[0, 0, 3]).unwrap(), "AAB");
    for indices in [&[1, 0, 0][..], &[2, 0, 0], &[4, 0, 0], &[0, 0]] {
        assert!(selected_spec.selected(indices).is_err());
    }
    assert!(spec("PICKCHARS", "A\0B").selected(&[1]).is_err());
}

#[test]
fn picker_sources_compile_readonly_values_once_and_refuse_executable_or_nested_input() {
    for (value, expected) in [
        ("{ENTER}", "prefix{ENTER}suffix"),
        ("{{ENTER}}", "prefix{{ENTER}}suffix"),
    ] {
        let result = picking::compile_source("prefix{USERNAME}suffix", &mut |name| {
            Ok((name == "USERNAME").then(|| value.into()))
        })
        .unwrap();
        assert_eq!(result, expected);
    }
    for source in [
        "{ENTER}",
        "{DELAY 1}",
        "{PICKCHARS}",
        "{PICKPASSWORDCHARS:2}",
        "{HMACOTP}",
    ] {
        assert!(picking::compile_source(source, &mut |_| Ok(None)).is_err());
    }
}

#[test]
fn repeated_picker_ids_choose_once_and_terminal_selected_braces_never_become_keys() {
    let a = picking::encode(
        picking::request("PICKCHARS::id=x,count=1")
            .unwrap()
            .unwrap(),
        "{ENTER}".into(),
    )
    .unwrap();
    let b = picking::encode(
        picking::request("PICKCHARS::id=x,count=1")
            .unwrap()
            .unwrap(),
        "OTHER".into(),
    )
    .unwrap();
    let steps = picking::plan(&format!("A{a}{b}B"), &AutotypeContext::default()).unwrap();
    let mut choices = 0;
    let tokens = picking::resolve(&steps, |_| {
        choices += 1;
        Ok(Some(vec![0]))
    })
    .unwrap()
    .unwrap();
    assert_eq!(choices, 1);
    let mut output = String::new();
    for token in &tokens {
        match token {
            AutotypeToken::Text(text) => output.push_str(text),
            _ => panic!("selected text executed as a key"),
        }
    }
    assert_eq!(output, "A{{B");
    assert!(picking::resolve(&steps, |_| Ok(None)).unwrap().is_none());
}

#[test]
fn down_conversion_uses_layout_indices_offsets_and_refuses_unbounded_expansion() {
    let conversion = spec("PICKCHARS::conv=d,conv-fmt=1,conv-offset=1", "10");
    let output = conversion.output("10").unwrap();
    assert_eq!(output.len(), 11);
    assert!(output
        .iter()
        .all(|token| matches!(token, AutotypeToken::Key(SpecialKey::Down))));
    assert_eq!(
        spec("PICKCHARS::conv=d,conv-offset=-99", "a")
            .output("a")
            .unwrap()
            .len(),
        0
    );
    assert!(spec("PICKCHARS::conv=d,conv-offset=2147483647", "a")
        .output("a")
        .is_err());
}
