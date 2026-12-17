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
fn sequence_metadata_ipv6_host_matches_official_while_idna_stays_canonical() {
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
        ipv6["components"]["URL:HOST"].as_str()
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
fn sequence_metadata_ipv6_hosts_use_expanded_uppercase_groups_across_schemes() {
    for (value, expected) in [
        (
            "http://[2001:DB8:0:0:0:0:0:1]/",
            "[2001:0DB8:0000:0000:0000:0000:0000:0001]",
        ),
        (
            "https://[::ffff:192.0.2.128]/",
            "[0000:0000:0000:0000:0000:FFFF:C000:0280]",
        ),
        (
            "wss://[2001:db8::1]:8443/a",
            "[2001:0DB8:0000:0000:0000:0000:0000:0001]",
        ),
        (
            "ws://[0:0:0:0:0:FFFF:C000:0280]/a",
            "[0000:0000:0000:0000:0000:FFFF:C000:0280]",
        ),
        (
            "ftp://[::1]/a",
            "[0000:0000:0000:0000:0000:0000:0000:0001]",
        ),
        (
            "file://[::1]/share/a",
            "[0000:0000:0000:0000:0000:0000:0000:0001]",
        ),
        (
            "mailto:user@[2001:db8::1]",
            "[2001:0DB8:0000:0000:0000:0000:0000:0001]",
        ),
    ] {
        assert_eq!(
            url_component(value, "URL:HOST")
                .unwrap()
                .as_deref(),
            Some(expected),
            "synthetic IPv6 host"
        );
    }
    assert_eq!(
        url_component("wss://[2001:db8::1]:8443/a", "URL:PORT")
            .unwrap()
            .as_deref(),
        Some("8443")
    );
    assert_eq!(
        url_component("ftp://[::1]/a", "URL:PORT")
            .unwrap()
            .as_deref(),
        Some("21")
    );
    assert_eq!(
        url_component("file://[::1]/share/a", "URL:PORT")
            .unwrap()
            .as_deref(),
        Some("-1")
    );
    assert_eq!(
        url_component("mailto:user@[2001:db8::1]", "URL:PORT")
            .unwrap()
            .as_deref(),
        Some("25")
    );
}

#[test]
fn sequence_metadata_invalid_urls_refuse_known_components_only() {
    for value in [
        "",
        "example.com/a",
        "gopher://synthetic.example/path",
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
        (
            "mailto:synthetic@example.com",
            "mailto",
            "synthetic@example.com",
        ),
        (
            "file:///C:/Synthetic Path/file.txt",
            "file",
            "/C:/Synthetic Path/file.txt",
        ),
        (
            r"C:\Synthetic Path\file.txt",
            "C",
            r"\Synthetic Path\file.txt",
        ),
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
        url_component(&exact_unicode, "URL:RMVSCM")
            .unwrap()
            .as_deref(),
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
    assert!(url_component(&("ftp://host/".to_owned() + &"x".repeat(65536)), "URL:HOST").is_err());
}

#[test]
fn sequence_metadata_file_url_parts_cover_dos_root_localhost_and_unc_sources() {
    let rows = [
        (
            "file:///C:/Synthetic/a.txt",
            "file",
            "/C:/Synthetic/a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            "FILE:///c:/Synthetic/a%20b.txt",
            "FILE",
            "/c:/Synthetic/a%20b.txt",
            "",
            "c:/Synthetic/a%20b.txt",
        ),
        (
            "file://C:/Synthetic/a.txt",
            "file",
            "C:/Synthetic/a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            "file:/C:/Synthetic/a.txt",
            "file",
            "/C:/Synthetic/a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            "file:C:/Synthetic/a.txt",
            "file",
            "C:/Synthetic/a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            "file:///C|/Synthetic/a.txt",
            "file",
            "/C|/Synthetic/a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            "file:///opt/synthetic/a.txt",
            "file",
            "/opt/synthetic/a.txt",
            "",
            "/opt/synthetic/a.txt",
        ),
        (
            "file://SERVER/share/a.txt",
            "file",
            "SERVER/share/a.txt",
            "server",
            "/share/a.txt",
        ),
        (
            "file://LOCALHOST/C:/Synthetic/a.txt",
            "file",
            "LOCALHOST/C:/Synthetic/a.txt",
            "localhost",
            "/C:/Synthetic/a.txt",
        ),
        (
            "file://server/C:/Synthetic/a.txt",
            "file",
            "server/C:/Synthetic/a.txt",
            "server",
            "/C:/Synthetic/a.txt",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, path) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", "-1"),
            ("URL:PATH", path),
            ("URL:QUERY", ""),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "{value} {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 90);
}

#[test]
fn sequence_metadata_file_url_admission_refuses_relative_credentials_and_control_sources() {
    for invalid in [
        "file:relative/path",
        "file:/opt/synthetic/a.txt",
        "file:C:relative",
        "file:///C:/Synthetic/a.txt ",
        "file:///C:/Synthetic/a\n.txt",
        "file:C|relative",
        "file://synthetic-user:synthetic-pass@server/share/a.txt",
        "file://server:99/share/a.txt",
        "gopher://synthetic.example/path",
    ] {
        assert!(url_component(invalid, "URL:HOST").is_err(), "{invalid}");
    }
    let large = "file:///C:/".to_owned() + &"x".repeat(65536);
    assert!(url_component(&large, "URL:PATH").is_err());
    assert_eq!(
        url_component("file:relative\n", "URL:UNKNOWN").unwrap(),
        None
    );
}

#[test]
fn sequence_metadata_ftp_path_questions_preserve_encoding_and_file_host_fallback_refuses_non_hosts()
{
    for (value, expected) in [
        (
            "FTP://synthetic-user:synthetic-pass@example.com:2121/a?q=1",
            [
                "FTP",
                "synthetic-user:synthetic-pass@example.com:2121/a?q=1",
                "example.com",
                "2121",
                "/a%3Fq=1",
                "",
                "synthetic-user:synthetic-pass",
                "synthetic-user",
                "synthetic-pass",
            ],
        ),
        (
            "FTP://synthetic-user:synthetic-pass@example.com:2121/a%3Fb%2fc?x=%2f?next#fragment?ignored",
            [
                "FTP",
                "synthetic-user:synthetic-pass@example.com:2121/a%3Fb%2fc?x=%2f?next#fragment?ignored",
                "example.com",
                "2121",
                "/a%3Fb%2fc%3Fx=%2f%3Fnext",
                "",
                "synthetic-user:synthetic-pass",
                "synthetic-user",
                "synthetic-pass",
            ],
        ),
        (
            "ftp://example.com/a?",
            [
                "ftp",
                "example.com/a?",
                "example.com",
                "21",
                "/a%3F",
                "",
                "",
                "",
                "",
            ],
        ),
    ] {
        for (name, wanted) in [
            "URL:SCM",
            "URL:RMVSCM",
            "URL:HOST",
            "URL:PORT",
            "URL:PATH",
            "URL:QUERY",
            "URL:USERINFO",
            "URL:USERNAME",
            "URL:PASSWORD",
        ]
        .into_iter()
        .zip(expected)
        {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(wanted),
                "{name}"
            );
        }
    }
    for invalid in [
        "file://synthetic-user:synthetic-pass@server/C:/Synthetic/a.txt",
        "file://server:99/C:/Synthetic/a.txt",
        "file://server%40example/C:/Synthetic/a.txt",
        "file://%2Fserver/C:/Synthetic/a.txt",
        "file://[bad]/C:/Synthetic/a.txt",
        "file://server|bad/C:/Synthetic/a.txt",
    ] {
        for name in [
            "URL:HOST",
            "URL:PORT",
            "URL:PATH",
            "URL:QUERY",
            "URL:USERINFO",
            "URL:USERNAME",
            "URL:PASSWORD",
        ] {
            assert!(matches!(
                url_component(invalid, name),
                Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID"
            ));
        }
    }
}

#[test]
fn sequence_metadata_implicit_file_paths_keep_literal_scheme_and_project_native_components() {
    let rows = [
        (
            r"C:\Synthetic\a.txt",
            "C",
            r"\Synthetic\a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            "c:/Synthetic/a.txt",
            "c",
            "/Synthetic/a.txt",
            "",
            "c:/Synthetic/a.txt",
        ),
        (r"C:\", "C", r"\", "", "C:/"),
        (
            "C|/Synthetic/a.txt",
            "",
            "C|/Synthetic/a.txt",
            "",
            "C:/Synthetic/a.txt",
        ),
        (
            r"C:\Synthetic Path\a b.txt",
            "C",
            r"\Synthetic Path\a b.txt",
            "",
            "C:/Synthetic%20Path/a%20b.txt",
        ),
        (
            r"C:\Synthetic\a%20b.txt",
            "C",
            r"\Synthetic\a%20b.txt",
            "",
            "C:/Synthetic/a%2520b.txt",
        ),
        (
            "C:/Synthetic/a?x=1#fragment",
            "C",
            "/Synthetic/a?x=1#fragment",
            "",
            "C:/Synthetic/a%3Fx=1%23fragment",
        ),
        (
            r"C:\Synthetic\a\..\b.txt",
            "C",
            r"\Synthetic\a\..\b.txt",
            "",
            "C:/Synthetic/b.txt",
        ),
        (
            r"\\SERVER\share\a.txt",
            "",
            r"\\SERVER\share\a.txt",
            "server",
            "/share/a.txt",
        ),
        (
            "//SERVER/share/a.txt",
            "",
            "//SERVER/share/a.txt",
            "server",
            "/share/a.txt",
        ),
        (
            r"\\LOCALHOST\share\a.txt",
            "",
            r"\\LOCALHOST\share\a.txt",
            "localhost",
            "/share/a.txt",
        ),
        (
            r"\\server\share\a?x=1#fragment%20.txt",
            "",
            r"\\server\share\a?x=1#fragment%20.txt",
            "server",
            "/share/a%3Fx=1%23fragment%2520.txt",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, path) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", "-1"),
            ("URL:PATH", path),
            ("URL:QUERY", ""),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic path component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 108);
}

#[test]
fn sequence_metadata_implicit_file_paths_refuse_invalid_roots_devices_controls_and_oversized_sources(
) {
    for invalid in [
        "C:relative/path",
        "C|relative/path",
        r"\Synthetic\a.txt",
        r"\\server",
        r"\\.\pipe\synthetic",
        r"\\?\C:\Synthetic\a.txt",
        r"\\synthetic-user:synthetic-pass@server\share\a.txt",
        r"\\server:99\share\a.txt",
        " C:/Synthetic/a.txt",
        "C:/Synthetic/a.txt ",
        "https://example.com/a b",
        r"https://example.com\a",
        "file:///C:/Synthetic/a.txt ",
        "file:C|relative",
    ] {
        for name in [
            "URL:HOST",
            "URL:PORT",
            "URL:PATH",
            "URL:QUERY",
            "URL:USERINFO",
            "URL:USERNAME",
            "URL:PASSWORD",
        ] {
            assert!(
                matches!(url_component(invalid, name), Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID")
            );
        }
    }
    for control in ['\0', '\t', '\n', '\r', '\u{007f}', '\u{0085}'] {
        for value in [
            format!("C:/Synthetic/{control}"),
            format!(r"\\server\share\{control}"),
        ] {
            assert!(url_component(&value, "URL:PATH").is_err());
        }
    }
    let exact = r"C:\".to_owned() + &"x".repeat(65533);
    assert_eq!(exact.len(), 65536);
    assert_eq!(
        url_component(&exact, "URL:PATH").unwrap().unwrap(),
        "C:/".to_owned() + &"x".repeat(65533)
    );
    let exact_unicode = "C:/".to_owned() + &"界".repeat(21844) + "x";
    assert_eq!(exact_unicode.len(), 65536);
    assert!(url_component(&exact_unicode, "URL:PATH").unwrap().is_some());
    for value in [exact + "x", exact_unicode + "x"] {
        assert!(url_component(&value, "URL:PATH").is_err());
        assert_eq!(url_component(&value, "URL:UNKNOWN").unwrap(), None);
    }
}

#[test]
fn sequence_metadata_implicit_reserved_characters_are_distinct_from_explicit_file_uri_components() {
    for (source, path, query) in [
        (
            r"C:\Synthetic\a%20b.txt?x=1#f",
            "C:/Synthetic/a%2520b.txt%3Fx=1%23f",
            "",
        ),
        (
            "file:///C:/Synthetic/a%20b.txt?x=1#f",
            "C:/Synthetic/a%20b.txt%3Fx=1",
            "",
        ),
    ] {
        assert_eq!(
            url_component(source, "URL:PATH").unwrap().as_deref(),
            Some(path)
        );
        assert_eq!(
            url_component(source, "URL:QUERY").unwrap().as_deref(),
            Some(query)
        );
    }
    assert_eq!(
        url_component(r"\\server\share\C:\a.txt", "URL:SCM")
            .unwrap()
            .as_deref(),
        Some(r"\\server\share\C")
    );
    assert_eq!(
        url_component(r"\\server\share\C:\a.txt", "URL:RMVSCM")
            .unwrap()
            .as_deref(),
        Some(r"\a.txt")
    );
    assert_eq!(url_component("C:/bad\n", "URL:UNKNOWN").unwrap(), None);
}

#[test]
fn sequence_metadata_explicit_file_spaces_and_separators_keep_uri_component_semantics() {
    let rows = [
        (
            r"file:///C:\Synthetic\a.txt",
            "file",
            r"/C:\Synthetic\a.txt",
            "",
            "C:/Synthetic/a.txt",
            "",
        ),
        (
            r"FILE:\\SERVER\share\a b.txt",
            "FILE",
            r"\\SERVER\share\a b.txt",
            "server",
            "/share/a%20b.txt",
            "",
        ),
        (
            "file:///C:/Synthetic Path/a b.txt",
            "file",
            "/C:/Synthetic Path/a b.txt",
            "",
            "C:/Synthetic%20Path/a%20b.txt",
            "",
        ),
        (
            r"file:C:\Synthetic\a.txt",
            "file",
            r"C:\Synthetic\a.txt",
            "",
            "C:/Synthetic/a.txt",
            "",
        ),
        (
            r"file:\C:\Synthetic\a.txt",
            "file",
            r"\C:\Synthetic\a.txt",
            "",
            "C:/Synthetic/a.txt",
            "",
        ),
        (
            r"file:\\C:\Synthetic\a.txt",
            "file",
            r"\\C:\Synthetic\a.txt",
            "",
            "C:/Synthetic/a.txt",
            "",
        ),
        (
            r"file:\\\C:\Synthetic\a.txt",
            "file",
            r"\\\C:\Synthetic\a.txt",
            "",
            "C:/Synthetic/a.txt",
            "",
        ),
        (
            r"file://LOCALHOST\share\a b.txt",
            "file",
            r"LOCALHOST\share\a b.txt",
            "localhost",
            "/share/a%20b.txt",
            "",
        ),
        (
            "file:///C:/Synthetic/a%20b.txt?x=1#fragment",
            "file",
            "/C:/Synthetic/a%20b.txt?x=1#fragment",
            "",
            "C:/Synthetic/a%20b.txt%3Fx=1",
            "",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, path, query) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", "-1"),
            ("URL:PATH", path),
            ("URL:QUERY", query),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic file component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 81);
}

#[test]
fn sequence_metadata_explicit_file_normalization_preserves_control_size_boundary_and_network_refusals(
) {
    let exact = "file:///C:/".to_owned() + &" ".repeat(65524) + "x";
    assert_eq!(exact.len(), 65536);
    assert_eq!(
        url_component(&exact, "URL:PATH").unwrap().unwrap(),
        "C:/".to_owned() + &"%20".repeat(65524) + "x"
    );
    assert!(url_component(&(exact + "x"), "URL:PATH").is_err());
    for control in ['\0', '\t', '\n', '\r', '\u{007f}', '\u{0085}'] {
        assert!(url_component(&format!("file:///C:/Synthetic/{control}"), "URL:HOST").is_err());
    }
    for invalid in [
        " file:///C:/Synthetic/a.txt",
        "file:///C:/Synthetic/a.txt ",
        "file:C|relative",
        "file:C:relative",
        r"https://example.com\a",
        "https://example.com/a b",
        "ftp://example.com/a b",
    ] {
        assert!(url_component(invalid, "URL:HOST").is_err());
    }
    assert_eq!(
        url_component("file:///C:/bad\n", "URL:UNKNOWN").unwrap(),
        None
    );
}

#[test]
fn sequence_metadata_single_mailto_authority_preserves_literal_source_and_registered_port() {
    let rows = [
        (
            "mailto:synthetic@example.com",
            "mailto",
            "synthetic@example.com",
            "example.com",
            "25",
            "",
            "synthetic",
            "synthetic",
            "",
        ),
        (
            "MAILTO:synthetic@EXAMPLE.COM:25?subject=hello#fragment",
            "MAILTO",
            "synthetic@EXAMPLE.COM:25?subject=hello#fragment",
            "example.com",
            "25",
            "?subject=hello",
            "synthetic",
            "synthetic",
            "",
        ),
        (
            "mailto:synthetic-user:synthetic-pass@example.com:80",
            "mailto",
            "synthetic-user:synthetic-pass@example.com:80",
            "example.com",
            "80",
            "",
            "synthetic-user:synthetic-pass",
            "synthetic-user",
            "synthetic-pass",
        ),
        (
            "mailto:u%40name:p%3Ass@example.com:2525?body=%7BENTER%7D",
            "mailto",
            "u%40name:p%3Ass@example.com:2525?body=%7BENTER%7D",
            "example.com",
            "2525",
            "?body=%7BENTER%7D",
            "u%40name:p%3Ass",
            "u%40name",
            "p%3Ass",
        ),
        (
            "mailto:synthetic@example.com?",
            "mailto",
            "synthetic@example.com?",
            "example.com",
            "25",
            "?",
            "synthetic",
            "synthetic",
            "",
        ),
        (
            "mailto:example.com",
            "mailto",
            "example.com",
            "example.com",
            "25",
            "",
            "",
            "",
            "",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, port, query, userinfo, username, password) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", port),
            ("URL:PATH", ""),
            ("URL:QUERY", query),
            ("URL:USERINFO", userinfo),
            ("URL:USERNAME", username),
            ("URL:PASSWORD", password),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic mailto component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 54);
}

#[test]
fn sequence_metadata_mailto_subset_keeps_complete_refusal_and_utf8_bounds() {
    for invalid in [
        "mailto:",
        "mailto:?subject=hello",
        "mailto://synthetic@example.com",
        "mailto:synthetic@example.com/path",
        "mailto:synthetic@example.com,other@example.org",
        "mailto:synthetic@example.com;other@example.org",
        "mailto:synthetic@@example.com",
        "mailto:synthetic@example.com:65536",
        "mailto:synthetic@example.com:-1",
        " mailto:synthetic@example.com",
        "mailto:synthetic@example.com ",
        r"mailto:synthetic@example.com\path",
    ] {
        for name in [
            "URL:HOST",
            "URL:PORT",
            "URL:PATH",
            "URL:QUERY",
            "URL:USERINFO",
            "URL:USERNAME",
            "URL:PASSWORD",
        ] {
            assert!(
                matches!(url_component(invalid, name), Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID")
            );
        }
        assert!(url_component(invalid, "URL:SCM").is_ok());
        assert!(url_component(invalid, "URL:RMVSCM").is_ok());
    }
    for control in ['\0', '\t', '\n', '\r', '\u{007f}', '\u{0085}'] {
        assert!(url_component(
            &format!("mailto:synthetic@example.com?body={control}"),
            "URL:QUERY"
        )
        .is_err());
    }
    let prefix = "mailto:synthetic@example.com?body=";
    let exact = prefix.to_owned() + &"x".repeat(65536 - prefix.len());
    assert_eq!(exact.len(), 65536);
    assert_eq!(
        url_component(&exact, "URL:QUERY").unwrap().unwrap(),
        "?body=".to_owned() + &"x".repeat(65536 - prefix.len())
    );
    let mut exact_unicode = prefix.to_owned() + &"界".repeat((65536 - prefix.len()) / 3);
    exact_unicode.push_str(&"x".repeat(65536 - exact_unicode.len()));
    assert_eq!(exact_unicode.len(), 65536);
    assert!(url_component(&exact_unicode, "URL:QUERY")
        .unwrap()
        .is_some());
    for value in [exact + "x", exact_unicode + "x"] {
        assert!(url_component(&value, "URL:HOST").is_err());
        assert_eq!(url_component(&value, "URL:UNKNOWN").unwrap(), None);
    }
}

#[test]
fn sequence_metadata_websocket_components_preserve_http_style_ports_and_terminal_uri_parts() {
    let rows = [
        (
            "ws://example.com",
            "ws",
            "example.com",
            "example.com",
            "80",
            "/",
            "",
            "",
            "",
            "",
        ),
        (
            "wss://example.com/a",
            "wss",
            "example.com/a",
            "example.com",
            "443",
            "/a",
            "",
            "",
            "",
            "",
        ),
        (
            "WS://EXAMPLE.COM:80/a/../b?q=1#fragment",
            "WS",
            "EXAMPLE.COM:80/a/../b?q=1#fragment",
            "example.com",
            "80",
            "/b",
            "?q=1",
            "",
            "",
            "",
        ),
        (
            "WSS://EXAMPLE.COM:443/path?",
            "WSS",
            "EXAMPLE.COM:443/path?",
            "example.com",
            "443",
            "/path",
            "?",
            "",
            "",
            "",
        ),
        (
            "ws://synthetic-user:synthetic-pass@example.com:8080/a",
            "ws",
            "synthetic-user:synthetic-pass@example.com:8080/a",
            "example.com",
            "8080",
            "/a",
            "",
            "synthetic-user:synthetic-pass",
            "synthetic-user",
            "synthetic-pass",
        ),
        (
            "wss://u%40name:p%3Ass@example.com:8443/a%20b?q=%7BENTER%7D",
            "wss",
            "u%40name:p%3Ass@example.com:8443/a%20b?q=%7BENTER%7D",
            "example.com",
            "8443",
            "/a%20b",
            "?q=%7BENTER%7D",
            "u%40name:p%3Ass",
            "u%40name",
            "p%3Ass",
        ),
        (
            "wss://example.com:80/a",
            "wss",
            "example.com:80/a",
            "example.com",
            "80",
            "/a",
            "",
            "",
            "",
            "",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, port, path, query, userinfo, username, password) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", port),
            ("URL:PATH", path),
            ("URL:QUERY", query),
            ("URL:USERINFO", userinfo),
            ("URL:USERNAME", username),
            ("URL:PASSWORD", password),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic websocket component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 63);
}

#[test]
fn sequence_metadata_websocket_admission_keeps_authority_control_and_utf8_bounds() {
    for invalid in [
        "ws:example.com/a",
        "ws:///a",
        "wss://",
        "ws://example.com:65536/a",
        "wss://example.com:-1/a",
        "ws://example.com/a b",
        r"wss://example.com\a",
        " wss://example.com/a",
        "wss://example.com/a ",
    ] {
        for name in [
            "URL:HOST",
            "URL:PORT",
            "URL:PATH",
            "URL:QUERY",
            "URL:USERINFO",
            "URL:USERNAME",
            "URL:PASSWORD",
        ] {
            assert!(
                matches!(url_component(invalid, name), Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID")
            );
        }
    }
    for control in ['\0', '\t', '\n', '\r', '\u{007f}', '\u{0085}'] {
        assert!(url_component(&format!("wss://example.com/a{control}"), "URL:PATH").is_err());
    }
    let prefix = "wss://example.com/";
    let exact = prefix.to_owned() + &"x".repeat(65536 - prefix.len());
    assert_eq!(exact.len(), 65536);
    assert_eq!(
        url_component(&exact, "URL:PATH").unwrap().unwrap(),
        "/".to_owned() + &"x".repeat(65536 - prefix.len())
    );
    assert!(url_component(&(exact + "x"), "URL:PATH").is_err());
    assert_eq!(url_component("ws://bad\n", "URL:UNKNOWN").unwrap(), None);
}

#[test]
fn sequence_metadata_file_queries_join_escaped_paths_without_absorbing_fragments() {
    let rows = [
        (
            "file:///C:/Synthetic/a%20b.txt?x=1#fragment",
            "file",
            "/C:/Synthetic/a%20b.txt?x=1#fragment",
            "",
            "C:/Synthetic/a%20b.txt%3Fx=1",
        ),
        (
            "file:///C:/Synthetic/a%20b.txt?x=1#f",
            "file",
            "/C:/Synthetic/a%20b.txt?x=1#f",
            "",
            "C:/Synthetic/a%20b.txt%3Fx=1",
        ),
        (
            r"file:///C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f",
            "file",
            r"/C:\Synthetic Path\{PASSWORD}{HMACOTP}{ENTER}%20.txt?x=1#f",
            "",
            "C:/Synthetic%20Path/%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D%20.txt%3Fx=1",
        ),
        (
            "file:///C:/Synthetic/a%20b.txt?#fragment?ignored",
            "file",
            "/C:/Synthetic/a%20b.txt?#fragment?ignored",
            "",
            "C:/Synthetic/a%20b.txt%3F",
        ),
        (
            "file:///C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored",
            "file",
            "/C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored",
            "",
            "C:/Synthetic/a%3Fb/c%3Fx=/%3Fnext",
        ),
        (
            "FILE://SERVER/share/a%20b.txt?x=1#f",
            "FILE",
            "SERVER/share/a%20b.txt?x=1#f",
            "server",
            "/share/a%20b.txt%3Fx=1",
        ),
        (
            "file://LOCALHOST/C:/Synthetic/a%20b.txt?x=1#f",
            "file",
            "LOCALHOST/C:/Synthetic/a%20b.txt?x=1#f",
            "localhost",
            "/C:/Synthetic/a%20b.txt%3Fx=1",
        ),
        (
            "file:///C:/Synthetic/a%20b.txt#fragment?x=1",
            "file",
            "/C:/Synthetic/a%20b.txt#fragment?x=1",
            "",
            "C:/Synthetic/a%20b.txt",
        ),
        (
            "file://SERVER/share/a%20b.txt?next={PASSWORD}{HMACOTP}{ENTER}#fragment?ignored",
            "file",
            "SERVER/share/a%20b.txt?next={PASSWORD}{HMACOTP}{ENTER}#fragment?ignored",
            "server",
            "/share/a%20b.txt%3Fnext=%7BPASSWORD%7D%7BHMACOTP%7D%7BENTER%7D",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, path) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", "-1"),
            ("URL:PATH", path),
            ("URL:QUERY", ""),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic file query component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 81);
}

#[test]
fn sequence_metadata_explicit_file_escape_normalization_keeps_path_and_source_boundaries() {
    let rows = [
        (
            "file:///C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored",
            "file",
            "/C:/Synthetic/a%3Fb%2fc?x=%2f?next#fragment?ignored",
            "",
            "C:/Synthetic/a%3Fb/c%3Fx=/%3Fnext",
        ),
        (
            "file:///C:/Synthetic/a%2F..%2Fb",
            "file",
            "/C:/Synthetic/a%2F..%2Fb",
            "",
            "C:/Synthetic/b",
        ),
        (
            "file:///C:/Synthetic/a%5C..%5cb",
            "file",
            "/C:/Synthetic/a%5C..%5cb",
            "",
            "C:/Synthetic/b",
        ),
        (
            "file:///C:/Synthetic/a%252Fb",
            "file",
            "/C:/Synthetic/a%252Fb",
            "",
            "C:/Synthetic/a%252Fb",
        ),
        (
            "file:///C:/Synthetic/a?x=%2F..%2Fb#f",
            "file",
            "/C:/Synthetic/a?x=%2F..%2Fb#f",
            "",
            "C:/Synthetic/b",
        ),
        (
            "FILE://SERVER/share/a%2F..%2Fb",
            "FILE",
            "SERVER/share/a%2F..%2Fb",
            "server",
            "/share/b",
        ),
        (
            "file:///C:/Synthetic/keep%2eext%2fnext",
            "file",
            "/C:/Synthetic/keep%2eext%2fnext",
            "",
            "C:/Synthetic/keep.ext/next",
        ),
        (
            "file:///C:/Synthetic/%2F{PASSWORD}%5C{HMACOTP}%2f{ENTER}#ignored%2F..",
            "file",
            "/C:/Synthetic/%2F{PASSWORD}%5C{HMACOTP}%2f{ENTER}#ignored%2F..",
            "",
            "C:/Synthetic//%7BPASSWORD%7D/%7BHMACOTP%7D/%7BENTER%7D",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, path) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", "-1"),
            ("URL:PATH", path),
            ("URL:QUERY", ""),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic file escape component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 72);
    // Preserve HTTP/FTP path escapes and implicit-DOS literal percent signs.
    // WS now uses its own System.Uri-aligned path canonicalization below.
    for (value, expected) in [
        ("https://example.com/a%2Fb%5Cc%2Ed", "/a%2Fb%5Cc%2Ed"),
        ("ftp://example.com/a%2Fb%5Cc%2Ed", "/a%2Fb%5Cc%2Ed"),
        ("C:/Synthetic/a%2F..%2Fb", "C:/Synthetic/a%252F..%252Fb"),
    ] {
        assert_eq!(
            url_component(value, "URL:PATH").unwrap().as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn sequence_metadata_websocket_escaped_paths_follow_uri_dot_and_separator_compression() {
    let rows = [
        (
            "ws://example.com/a%2Fb%5Cc%2Ed",
            "ws",
            "example.com/a%2Fb%5Cc%2Ed",
            "example.com",
            "80",
            "/a/b/c.d",
            "",
        ),
        (
            "wss://example.com:8443/a%5C..%5Cb?q=%2F%5C#%2F",
            "wss",
            "example.com:8443/a%5C..%5Cb?q=%2F%5C#%2F",
            "example.com",
            "8443",
            "/b",
            "?q=%2F%5C",
        ),
        (
            "WS://EXAMPLE.COM:80/a/%2e%2E/b",
            "WS",
            "EXAMPLE.COM:80/a/%2e%2E/b",
            "example.com",
            "80",
            "/b",
            "",
        ),
        (
            "ws://example.com/a/.%2e/b",
            "ws",
            "example.com/a/.%2e/b",
            "example.com",
            "80",
            "/b",
            "",
        ),
        (
            "ws://example.com/a%2f%5cb%2ed",
            "ws",
            "example.com/a%2f%5cb%2ed",
            "example.com",
            "80",
            "/a//b.d",
            "",
        ),
        (
            "ws://example.com/a%252Fb%5Cc",
            "ws",
            "example.com/a%252Fb%5Cc",
            "example.com",
            "80",
            "/a%252Fb/c",
            "",
        ),
        (
            "ws://example.com/a%41b%20c%3Fd%252F",
            "ws",
            "example.com/a%41b%20c%3Fd%252F",
            "example.com",
            "80",
            "/a%41b%20c%3Fd%252F",
            "",
        ),
        (
            "ws://example.com/%2F%2Fa",
            "ws",
            "example.com/%2F%2Fa",
            "example.com",
            "80",
            "///a",
            "",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, port, path, query) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", port),
            ("URL:PATH", path),
            ("URL:QUERY", query),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic websocket escape component {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 72);
}

#[test]
fn sequence_metadata_file_encoded_drive_roots_refuse_nonliteral_boundaries() {
    for invalid in [
        "file:///C:%2FSynthetic/a",
        "file:///C:%2fSynthetic/a",
        "file:///C:%5CSynthetic/a",
        "file:///C:%252FSynthetic/a",
        "file:///C|%2FSynthetic/a",
        "file:///c:%5csynthetic/a",
        "file:///C:foo",
        "file:///C|foo",
        "file:///C:",
        "file:///C|",
        "file:////C:%2FSynthetic/a",
        "file:///C:?x=1",
        "file:///C:#fragment",
    ] {
        for name in [
            "URL:HOST",
            "URL:PORT",
            "URL:PATH",
            "URL:QUERY",
            "URL:USERINFO",
            "URL:USERNAME",
            "URL:PASSWORD",
        ] {
            assert!(
                matches!(url_component(invalid, name), Err(AutotypeError::Policy(ref code)) if code == "AUTOTYPE_URL_INVALID"),
                "synthetic malformed file root {name}"
            );
        }
    }
}

#[test]
fn sequence_metadata_file_encoded_root_controls_keep_host_and_encoded_marker_boundaries() {
    let rows = [
        (
            "file:///C:/Synthetic/a%2Fb",
            "file",
            "/C:/Synthetic/a%2Fb",
            "",
            "C:/Synthetic/a/b",
        ),
        (
            "file:///C%3A/Synthetic/a%2Fb",
            "file",
            "/C%3A/Synthetic/a%2Fb",
            "",
            "/C%3A/Synthetic/a/b",
        ),
        (
            "file:///C%7C/Synthetic/a%2Fb",
            "file",
            "/C%7C/Synthetic/a%2Fb",
            "",
            "/C%7C/Synthetic/a/b",
        ),
        (
            "file://server/C:%2FSynthetic/a",
            "file",
            "server/C:%2FSynthetic/a",
            "server",
            "/C:/Synthetic/a",
        ),
        (
            "file://localhost/C:%2FSynthetic/a",
            "file",
            "localhost/C:%2FSynthetic/a",
            "localhost",
            "/C:/Synthetic/a",
        ),
    ];
    let mut checks = 0;
    for (value, scheme, remainder, host, path) in rows {
        for (name, expected) in [
            ("URL:SCM", scheme),
            ("URL:RMVSCM", remainder),
            ("URL:HOST", host),
            ("URL:PORT", "-1"),
            ("URL:PATH", path),
            ("URL:QUERY", ""),
            ("URL:USERINFO", ""),
            ("URL:USERNAME", ""),
            ("URL:PASSWORD", ""),
        ] {
            assert_eq!(
                url_component(value, name).unwrap().as_deref(),
                Some(expected),
                "synthetic file root control {name}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 45);
}

#[test]
fn sequence_metadata_trailing_dot_and_long_dot_paths_match_official_system_uri_matrix() {
    let selectors = [
        "URL:RMVSCM",
        "URL:SCM",
        "URL:HOST",
        "URL:PORT",
        "URL:PATH",
        "URL:QUERY",
        "URL:USERINFO",
        "URL:USERNAME",
        "URL:PASSWORD",
    ];
    let rows = [
        (
            r"ws://example.com/a%2E/b",
            [
                r"example.com/a%2E/b",
                r"ws",
                r"example.com",
                r"80",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ws://example.com/a./b",
            [
                r"example.com/a./b",
                r"ws",
                r"example.com",
                r"80",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ws://example.com/a%2E%2E/b",
            [
                r"example.com/a%2E%2E/b",
                r"ws",
                r"example.com",
                r"80",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ws://example.com/a/.../b",
            [
                r"example.com/a/.../b",
                r"ws",
                r"example.com",
                r"80",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ws://example.com/a/.../../b",
            [
                r"example.com/a/.../../b",
                r"ws",
                r"example.com",
                r"80",
                r"/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"wss://example.com:8443/a%5Cb%2E/c?q=a%2E#f%2E",
            [
                r"example.com:8443/a%5Cb%2E/c?q=a%2E#f%2E",
                r"wss",
                r"example.com",
                r"8443",
                r"/a/b/c",
                r"?q=a%2E",
                "",
                "",
                "",
            ],
        ),
        (
            r"ws://example.com/a%252E/b",
            [
                r"example.com/a%252E/b",
                r"ws",
                r"example.com",
                r"80",
                r"/a%252E/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a%2E/b",
            [
                r"/C:/Synthetic/a%2E/b",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a%2e%2E/b",
            [
                r"/C:/Synthetic/a%2e%2E/b",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a./b",
            [
                r"/C:/Synthetic/a./b",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a/.../b",
            [
                r"/C:/Synthetic/a/.../b",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a/.../../b",
            [
                r"/C:/Synthetic/a/.../../b",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file://server/share/a%2E/b?q=x#f",
            [
                r"server/share/a%2E/b?q=x#f",
                r"file",
                r"server",
                r"-1",
                r"/share/a/b%3Fq=x",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file://localhost/share/a%2E%2E/b#f",
            [
                r"localhost/share/a%2E%2E/b#f",
                r"file",
                r"localhost",
                r"-1",
                r"/share/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a%252E/b",
            [
                r"/C:/Synthetic/a%252E/b",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/a%252E/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"http://example.com/a./b",
            [
                r"example.com/a./b",
                r"http",
                r"example.com",
                r"80",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"http://example.com/a/.../b",
            [
                r"example.com/a/.../b",
                r"http",
                r"example.com",
                r"80",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"http://example.com/a/.../../b",
            [
                r"example.com/a/.../../b",
                r"http",
                r"example.com",
                r"80",
                r"/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"http://example.com/a%2E/b",
            [
                r"example.com/a%2E/b",
                r"http",
                r"example.com",
                r"80",
                r"/a%2E/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"http://example.com/a%2E%2E/b",
            [
                r"example.com/a%2E%2E/b",
                r"http",
                r"example.com",
                r"80",
                r"/a%2E%2E/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"http://example.com/a//b./c",
            [
                r"example.com/a//b./c",
                r"http",
                r"example.com",
                r"80",
                r"/a//b/c",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ftp://example.com/a./b",
            [
                r"example.com/a./b",
                r"ftp",
                r"example.com",
                r"21",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ftp://example.com/a/.../b",
            [
                r"example.com/a/.../b",
                r"ftp",
                r"example.com",
                r"21",
                r"/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"ftp://example.com/a%2E/b",
            [
                r"example.com/a%2E/b",
                r"ftp",
                r"example.com",
                r"21",
                r"/a%2E/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"file:///C:/Synthetic/a//b./c",
            [
                r"/C:/Synthetic/a//b./c",
                r"file",
                "",
                r"-1",
                r"C:/Synthetic/a//b/c",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"C:\Synthetic\a.\b",
            [
                r"\Synthetic\a.\b",
                r"C",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"C:\Synthetic\a...\b",
            [
                r"\Synthetic\a...\b",
                r"C",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"C:\Synthetic\a\...\b",
            [
                r"\Synthetic\a\...\b",
                r"C",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"C:\Synthetic\a\...\..\b",
            [
                r"\Synthetic\a\...\..\b",
                r"C",
                "",
                r"-1",
                r"C:/Synthetic/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"C|/Synthetic/a./b",
            [
                r"C|/Synthetic/a./b",
                "",
                "",
                r"-1",
                r"C:/Synthetic/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"\\server\share\a.\b",
            [
                r"\\server\share\a.\b",
                "",
                r"server",
                r"-1",
                r"/share/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"\\server\share\a\...\b",
            [
                r"\\server\share\a\...\b",
                "",
                r"server",
                r"-1",
                r"/share/a/b",
                "",
                "",
                "",
                "",
            ],
        ),
        (
            r"\\server\share\a%2E\b",
            [
                r"\\server\share\a%2E\b",
                "",
                r"server",
                r"-1",
                r"/share/a%252E/b",
                "",
                "",
                "",
                "",
            ],
        ),
    ];
    let mut checks = 0;
    for (value, expected) in rows {
        for (selector, expected) in selectors.into_iter().zip(expected) {
            assert_eq!(
                url_component(value, selector).unwrap().as_deref(),
                Some(expected),
                "{value} {selector}"
            );
            checks += 1;
        }
    }
    assert_eq!(checks, 297);
}

#[test]
fn sequence_metadata_http_ftp_encoded_dot_segments_preserve_official_literals_after_trailing_dot_trimming(
) {
    let path_rows = [
        (r"http://example.com/a/%2E/b", r"/a/%2E/b"),
        (r"http://example.com/a/%2E./b", r"/a/%2E/b"),
        (r"http://example.com/a/.%2E/b", r"/a/.%2E/b"),
        (r"http://example.com/a/%2E%2E/b", r"/a/%2E%2E/b"),
        (r"http://example.com/a/%2e/b", r"/a/%2e/b"),
        (r"http://example.com/a/%2e./b", r"/a/%2e/b"),
        (r"http://example.com/a/.%2e/b", r"/a/.%2e/b"),
        (r"http://example.com/a/%2e%2e/b", r"/a/%2e%2e/b"),
        (r"http://example.com/a/%2E%2e/b", r"/a/%2E%2e/b"),
        (r"http://example.com/a/%2e%2E/b", r"/a/%2e%2E/b"),
        (r"http://example.com/a/%2E../b", r"/a/%2E/b"),
        (r"http://example.com/a/%2E%2E./b", r"/a/%2E%2E/b"),
        (r"http://example.com/a/.%2E./b", r"/a/.%2E/b"),
        (r"http://example.com/a/%2E./../b", r"/a/b"),
        (r"http://example.com/a/%2E../../b", r"/a/b"),
        (r"http://example.com/a/%2E//b", r"/a/%2E//b"),
        (r"http://example.com/a//%2E../b", r"/a//%2E/b"),
        (r"http://example.com/a/%252E/b", r"/a/%252E/b"),
        (r"http://example.com/a/%252E./b", r"/a/%252E/b"),
        (
            r"http://example.com/a/~secpivot-uri-dot-0-0~/%2E/b",
            r"/a/~secpivot-uri-dot-0-0~/%2E/b",
        ),
        (r"http://example.com/%2E/b", r"/%2E/b"),
        (r"ftp://example.com/a/%2E/b", r"/a/%2E/b"),
        (r"ftp://example.com/a/%2E./b", r"/a/%2E/b"),
        (r"ftp://example.com/a/.%2E/b", r"/a/.%2E/b"),
        (r"ftp://example.com/a/%2E%2E/b", r"/a/%2E%2E/b"),
        (r"ftp://example.com/a/%2e/b", r"/a/%2e/b"),
        (r"ftp://example.com/a/%2e./b", r"/a/%2e/b"),
        (r"ftp://example.com/a/.%2e/b", r"/a/.%2e/b"),
        (r"ftp://example.com/a/%2e%2e/b", r"/a/%2e%2e/b"),
        (r"ftp://example.com/a/%2E%2e./b", r"/a/%2E%2e/b"),
        (r"ftp://example.com/a/%2E%2E./b", r"/a/%2E%2E/b"),
        (r"ftp://example.com/a//%2e%2E./b", r"/a//%2e%2E/b"),
        (r"ftp://example.com/a/%2E./../b", r"/a/b"),
        (r"ftp://example.com/a/%252E/b", r"/a/%252E/b"),
        (r"ftp://example.com/?q=/%2E./b", r"/%3Fq=/%2E/b"),
    ];
    let mut checks = 0;
    for (value, expected) in path_rows {
        assert_eq!(
            url_component(value, "URL:PATH").unwrap().as_deref(),
            Some(expected),
            "{value}"
        );
        checks += 1;
    }
    assert_eq!(checks, 35);

    for (value, expected_path, expected_query) in [
        (
            r"http://example.com/a/%2E./?q=%2E#f%2E",
            r"/a/%2E/",
            r"?q=%2E",
        ),
        (
            r"ftp://example.com/a/%2E./?q=%2E#f%2E",
            r"/a/%2E/%3Fq=%2E",
            "",
        ),
        (
            r"http://example.com/a/.%2E/b?q=%2E#f%2E",
            r"/a/.%2E/b",
            r"?q=%2E",
        ),
        (
            r"ftp://example.com/a/.%2E/b?q=%2E#f%2E",
            r"/a/.%2E/b%3Fq=%2E",
            "",
        ),
    ] {
        assert_eq!(
            url_component(value, "URL:PATH").unwrap().as_deref(),
            Some(expected_path),
            "{value} PATH"
        );
        assert_eq!(
            url_component(value, "URL:QUERY").unwrap().as_deref(),
            Some(expected_query),
            "{value} QUERY"
        );
        checks += 2;
    }
    assert_eq!(checks, 43);
}
