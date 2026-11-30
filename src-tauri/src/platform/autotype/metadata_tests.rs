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
        "ftp://example.com/a",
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
