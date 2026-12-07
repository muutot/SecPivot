//! Public/synthetic values only; no native focus or input.
use super::*;
use chrono::TimeZone;

fn oracle() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../../tests/fixtures/autotype-values-official.json"
    ))
    .unwrap()
}

#[test]
fn sequence_metadata_all_fourteen_components_match_official_clock_instants() {
    let data = oracle();
    let mut checks = 0;
    for row in data["dates"].as_array().unwrap() {
        let utc = Utc.timestamp_opt(row["unix"].as_i64().unwrap(), 0).unwrap();
        let offset =
            FixedOffset::east_opt(row["localOffsetSeconds"].as_i64().unwrap() as i32).unwrap();
        let time = SequenceTime {
            utc,
            local: utc.with_timezone(&offset),
        };
        for (name, expected) in row["values"].as_object().unwrap() {
            assert_eq!(time.resolve(name).as_deref(), expected.as_str(), "{name}");
            checks += 1;
        }
        assert_eq!(time.resolve("DT_UNKNOWN"), None);
    }
    assert_eq!(checks, 140);
    // Offset/year transition independent of the workstation's local zone.
    let utc = Utc.timestamp_opt(1609459200, 0).unwrap();
    let time = SequenceTime {
        utc,
        local: utc.with_timezone(&FixedOffset::west_opt(5 * 3600).unwrap()),
    };
    assert_eq!(time.resolve("DT_SIMPLE").as_deref(), Some("20201231190000"));
    assert_eq!(
        time.resolve("DT_UTC_SIMPLE").as_deref(),
        Some("20210101000000")
    );
}

#[test]
fn sequence_metadata_literal_http_components_match_the_official_supported_subset() {
    let data = oracle();
    let compatible = [
        "ordinary",
        "credentials",
        "default-http",
        "default-https",
        "uppercase",
        "percent",
        "dot-segments",
    ];
    let mut checks = 0;
    for row in data["urls"].as_array().unwrap() {
        if !compatible.contains(&row["id"].as_str().unwrap()) {
            continue;
        }
        for (name, expected) in row["components"].as_object().unwrap() {
            assert_eq!(
                url_component(row["value"].as_str().unwrap(), name)
                    .unwrap()
                    .as_deref(),
                expected.as_str(),
                "{} {name}",
                row["id"]
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 63);
}

#[test]
fn sequence_metadata_empty_query_preserves_explicit_question_mark() {
    // Direct official projection and the requested query-prefix boundary.
    assert_eq!(
        url_component("https://example.com/path?", "URL:QUERY")
            .unwrap()
            .as_deref(),
        Some("?")
    );
}

#[test]
fn sequence_metadata_native_ipv6_and_idna_difference_is_explicit() {
    let data = oracle();
    let ipv6 = data["urls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "ipv6")
        .unwrap();
    assert_eq!(
        url_component(ipv6["value"].as_str().unwrap(), "URL:HOST")
            .unwrap()
            .as_deref(),
        Some("[::1]")
    );
    assert_eq!(
        ipv6["components"]["URL:HOST"],
        "[0000:0000:0000:0000:0000:0000:0000:0001]"
    );
    let idna = data["urls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "idna")
        .unwrap();
    let actual = url_component(idna["value"].as_str().unwrap(), "URL:HOST")
        .unwrap()
        .unwrap();
    assert!(actual.is_ascii() && actual.starts_with("xn--"));
    assert_ne!(actual, idna["components"]["URL:HOST"].as_str().unwrap());
}

#[test]
fn sequence_metadata_invalid_urls_refuse_known_components_only() {
    for value in [
        "",
        "example.com/a",
        "mailto:synthetic@example.com",
        "https:///a",
        "https://",
        "https://example.com/a b",
        "https://example.com/a\n",
        "https://example.com\\a",
    ] {
        assert!(
            url_component(value, "URL:HOST").is_err(),
            "synthetic invalid case"
        );
    }
    assert!(url_component(&"x".repeat(65537), "URL:HOST").is_err());
    assert_eq!(url_component("invalid", "URL:UNKNOWN").unwrap(), None);
}

#[test]
fn sequence_metadata_lexical_url_parts_match_every_official_literal_row() {
    let data = oracle();
    let rows = data["urls"].as_array().unwrap();
    assert_eq!(rows.len(), 15);
    let mut checks = 0;
    for row in rows {
        for name in ["URL:SCM", "URL:RMVSCM"] {
            assert_eq!(
                url_component(row["value"].as_str().unwrap(), name)
                    .unwrap()
                    .as_deref(),
                row["components"][name].as_str(),
                "{} {name}",
                row["id"]
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 30);
}

#[test]
fn sequence_metadata_lexical_url_parts_preserve_cmd_paths_colons_slashes_and_unicode() {
    for (value, scheme, remainder) in [
        (
            "cmd://tool {PASSWORD} {HMACOTP} {ENTER}",
            "cmd",
            "tool {PASSWORD} {HMACOTP} {ENTER}",
        ),
        (
            r#"CMD://"C:\Synthetic Path\tool.exe" --arg="%20""#,
            "CMD",
            r#""C:\Synthetic Path\tool.exe" --arg="%20""#,
        ),
        ("mailto:synthetic@example.com", "mailto", "synthetic@example.com"),
        (
            "file:///C:/Synthetic Path/file.txt",
            "file",
            "/C:/Synthetic Path/file.txt",
        ),
        (r"C:\Synthetic Path\file.txt", "C", r"\Synthetic Path\file.txt"),
        (
            r"\\synthetic-host\share\file.txt",
            "",
            r"\\synthetic-host\share\file.txt",
        ),
        (
            "relative/file.txt?x=1#fragment",
            "",
            "relative/file.txt?x=1#fragment",
        ),
        ("//relative/file.txt", "", "//relative/file.txt"),
        ("", "", ""),
        (":", "", ""),
        ("://host", "", "host"),
        ("scheme:", "scheme", ""),
        ("scheme:one:two", "scheme", "one:two"),
        ("scheme:/absolute", "scheme", "/absolute"),
        ("scheme://authority", "scheme", "authority"),
        ("scheme:///absolute", "scheme", "/absolute"),
        ("scheme:////two", "scheme", "//two"),
        ("scheme://", "scheme", ""),
        ("scheme:/", "scheme", "/"),
        ("  CuStOm:// value  ", "  CuStOm", " value  "),
        ("协议://食狮/中文?值=中", "协议", "食狮/中文?值=中"),
        (
            "cmd://\u{2003}wide space\u{00a0}",
            "cmd",
            "\u{2003}wide space\u{00a0}",
        ),
        (
            "cmd://line\u{2028}separator\u{2029}",
            "cmd",
            "line\u{2028}separator\u{2029}",
        ),
        (
            "https://u%40name:p%3Ass@host/a%20b?x=%7BENTER%7D",
            "https",
            "u%40name:p%3Ass@host/a%20b?x=%7BENTER%7D",
        ),
    ] {
        assert_eq!(
            url_component(value, "URL:SCM").unwrap().as_deref(),
            Some(scheme)
        );
        assert_eq!(
            url_component(value, "URL:RMVSCM").unwrap().as_deref(),
            Some(remainder)
        );
    }
}

#[test]
fn sequence_metadata_lexical_url_parts_bound_utf8_and_refuse_controls_before_projection() {
    let exact_unicode = "界".repeat(21845) + "x";
    let exact_scheme = "cmd:".to_owned() + &"x".repeat(65532);
    for value in [&exact_unicode, &exact_scheme] {
        assert_eq!(value.len(), 65536);
        for name in ["URL:SCM", "URL:RMVSCM"] {
            assert!(url_component(value, name).unwrap().is_some());
            assert!(matches!(
                url_component(&(value.to_owned() + "x"), name),
                Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID"
            ));
        }
    }
    assert_eq!(
        url_component(&exact_unicode, "URL:RMVSCM").unwrap().as_deref(),
        Some(exact_unicode.as_str())
    );
    assert_eq!(
        url_component(&exact_scheme, "URL:SCM").unwrap().as_deref(),
        Some("cmd")
    );
    for control in [
        '\0', '\t', '\n', '\r', '\u{001b}', '\u{007f}', '\u{0085}', '\u{009f}',
    ] {
        for value in [
            format!("cmd://synthetic{control}"),
            format!("{control}:synthetic"),
        ] {
            for name in ["URL:SCM", "URL:RMVSCM"] {
                assert!(matches!(
                    url_component(&value, name),
                    Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID"
                ));
            }
        }
    }
    for value in ["invalid\n".to_owned(), "x".repeat(65537)] {
        assert_eq!(url_component(&value, "URL:UNKNOWN").unwrap(), None);
        assert_eq!(url_component(&value, "OTHER:SCM").unwrap(), None);
    }
}

#[test]
fn sequence_metadata_ftp_components_match_the_complete_official_literal_row() {
    let data = oracle();
    let row = data["urls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "ftp")
        .unwrap();
    let mut checks = 0;
    for (name, expected) in row["components"].as_object().unwrap() {
        assert_eq!(
            url_component(row["value"].as_str().unwrap(), name)
                .unwrap()
                .as_deref(),
            expected.as_str(),
            "{name}"
        );
        checks += 1;
    }
    assert_eq!(checks, 9);
    for (value, port) in [
        ("ftp://example.com/a", "21"),
        ("FTP://EXAMPLE.COM:21/a", "21"),
        ("ftp://example.com:2121/a", "2121"),
    ] {
        assert_eq!(
            url_component(value, "URL:PORT").unwrap().as_deref(),
            Some(port)
        );
        assert_eq!(
            url_component(value, "URL:HOST").unwrap().as_deref(),
            Some("example.com")
        );
    }
    for invalid in [
        "ftp://",
        "ftp:///a",
        "ftp://example.com/a b",
        "ftp://example.com/a\n",
        r"ftp://example.com\a",
        "ftps://example.com/a",
    ] {
        assert!(url_component(invalid, "URL:HOST").is_err());
    }
    assert!(url_component(
        &("ftp://host/".to_owned() + &"x".repeat(65536)),
        "URL:HOST"
    )
    .is_err());
}
