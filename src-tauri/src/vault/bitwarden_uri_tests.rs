use super::*;

#[test]
fn six_modes_and_source_domain_host_projections_match_the_independent_official_node_oracle() {
    let _domain_guard = domain_worker_test_guard();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/bitwarden-uri-official.json"
    ))
    .unwrap();
    assert_eq!(
        fixture["source"]["commit"],
        "4035e2332dab338d9046a1d7319c644b4368682c"
    );
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() >= 60);
    prepare_domain_engine().unwrap();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let settings: BitwardenUriSettings =
            serde_json::from_value(case["settings"].clone()).unwrap();
        let mode = case["match"]
            .as_u64()
            .map(|n| n as u8)
            .unwrap_or(settings.default_match);
        let saved = case["uri"].as_str().unwrap();
        let target = case["target"].as_str().unwrap();
        let policy = super::super::ValidatedWebsiteRules::new(super::super::WebsiteRuleSet {
            version: 2,
            bitwarden: Some(settings),
            rules: vec![WebsiteRule {
                url: saved.into(),
                mode: super::mode(mode).unwrap(),
            }],
        })
        .unwrap();
        assert_eq!(
            policy.matches(target),
            case["expected"].as_bool().unwrap(),
            "{name}"
        );
        assert_eq!(
            serde_json::to_value(host(saved)).unwrap(),
            case["savedHost"],
            "{name}"
        );
        assert_eq!(
            serde_json::to_value(host(target)).unwrap(),
            case["targetHost"],
            "{name}"
        );
        let projections = domains(
            &[saved, target],
            Instant::now() + Duration::from_millis(100),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(&projections[0]).unwrap(),
            case["savedDomain"],
            "{name}"
        );
        assert_eq!(
            serde_json::to_value(&projections[1]).unwrap(),
            case["targetDomain"],
            "{name}"
        );
    }
}

#[test]
fn source_profiles_and_domain_regex_resources_fail_closed_without_broadening_rules() {
    let profile = BitwardenUriSettings {
        default_match: 0,
        equivalent_domains: vec![],
    };
    let rule = WebsiteRule {
        url: "https://example.com".into(),
        mode: WebsiteMode::Site,
    };
    assert!(!profile.matches(
        std::slice::from_ref(&rule),
        "https://example.com",
        Instant::now()
    ));
    assert!(!profile.matches(
        &[WebsiteRule {
            url: "".into(),
            mode: WebsiteMode::Regex
        }],
        "https://example.com",
        Instant::now() + Duration::from_secs(1)
    ));
    assert!(domains(&["https://example.com"], Instant::now()).is_err());
    assert!(domains(
        &["a".repeat(4097).as_str()],
        Instant::now() + Duration::from_secs(1)
    )
    .is_err());
    assert!(domains(
        &vec!["https://example.com"; 130],
        Instant::now() + Duration::from_secs(1)
    )
    .is_err());
    let v1 = super::super::WebsiteRuleSet {
        version: 1,
        bitwarden: Some(profile.clone()),
        rules: vec![rule],
    };
    assert!(super::super::ValidatedWebsiteRules::new(v1).is_err());
    for raw in [
        r#"{}"#,
        r#"{"defaultMatch":6,"equivalentDomains":[]}"#,
        r#"{"defaultMatch":0,"equivalentDomains":[],"other":true}"#,
    ] {
        assert!(
            serde_json::from_str::<BitwardenUriSettings>(raw).is_err()
                || serde_json::from_str::<BitwardenUriSettings>(raw)
                    .unwrap()
                    .validate()
                    .is_err()
        );
    }
    let invalid = BitwardenUriSettings {
        default_match: 0,
        equivalent_domains: vec![vec!["example.com secret".into()]],
    };
    assert!(invalid.validate().is_err());
    let deny = WebsiteRule {
        url: "https://example.com".into(),
        mode: WebsiteMode::Never,
    };
    let allow = WebsiteRule {
        url: "https://example.com".into(),
        mode: WebsiteMode::Exact,
    };
    assert!(profile.matches(
        &[deny, allow],
        "https://example.com",
        Instant::now() + Duration::from_secs(1)
    ));
}

#[test]
fn initialized_domain_worker_returns_the_official_projection_for_the_maximum_batch() {
    let _domain_guard = domain_worker_test_guard();
    prepare_domain_engine().unwrap();
    for _ in 0..4 {
        // Correctness is separate from the policy's 100 ms authorization budget:
        // arbitrary scheduling may exhaust that budget and must fail closed.
        let result = domains(
            &vec!["https://a.example.com/path"; 129],
            Instant::now() + Duration::from_secs(2),
        )
        .unwrap();
        assert_eq!(result.len(), 129);
        assert!(result.iter().all(|d| d.as_deref() == Some("example.com")));
    }
}

fn worker_request_with_probe(
    inputs: &[&str],
    deadline: Instant,
    poll_now: Option<Instant>,
) -> (Result<Vec<Option<String>>, ()>, usize) {
    let worker = domain_worker().unwrap();
    let (reply, receive) = mpsc::sync_channel(1);
    let (entered, observed) = mpsc::sync_channel(1);
    let polls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    // Bypass only domains' caller preflight, so an expired request actually
    // enters the real bounded worker and exercises its refusal/cleanup path.
    worker
        .send(DomainRequest {
            inputs: Zeroizing::new(inputs.iter().map(|s| (*s).to_owned()).collect()),
            deadline,
            reply,
            probe: Some(DomainRequestProbe {
                entered,
                polls: polls.clone(),
                poll_now,
            }),
        })
        .unwrap();
    observed.recv_timeout(Duration::from_secs(3)).unwrap();
    let result = receive.recv_timeout(Duration::from_secs(3)).unwrap();
    (result, polls.load(std::sync::atomic::Ordering::SeqCst))
}

#[test]
fn domain_worker_rejects_expired_queued_requests_before_running_javascript_and_recovers() {
    let _domain_guard = domain_worker_test_guard();
    prepare_domain_engine().unwrap();
    let (result, polls) =
        worker_request_with_probe(&["https://synthetic.example"], Instant::now(), None);
    assert!(result.is_err());
    assert_eq!(polls, 0);
    assert_eq!(
        domains(
            &["https://a.example.com/path"],
            Instant::now() + Duration::from_secs(2),
        )
        .unwrap(),
        vec![Some("example.com".into())],
    );
}

#[test]
fn domain_worker_clears_actual_quickjs_interruptions_before_reusing_the_engine() {
    let _domain_guard = domain_worker_test_guard();
    prepare_domain_engine().unwrap();
    for _ in 0..4 {
        let deadline = Instant::now() + Duration::from_secs(2);
        // Expire the clock sample at a real QuickJS interrupt poll. The fixed
        // bundle, call, exception, cleanup and worker reply remain production
        // code; no sleep, fake parser or fabricated error is involved.
        let (result, polls) = worker_request_with_probe(
            &vec!["https://a.example.com/path"; 129],
            deadline,
            Some(deadline),
        );
        assert!(polls > 0, "the request must reach a QuickJS interrupt poll");
        assert!(result.is_err());
        let recovered = domains(
            &vec!["https://a.example.com/path"; 129],
            Instant::now() + Duration::from_secs(2),
        )
        .unwrap();
        assert_eq!(recovered.len(), 129);
        assert!(recovered
            .iter()
            .all(|d| d.as_deref() == Some("example.com")));
    }
}

#[test]
fn official_domain_parser_keeps_private_tenants_localhost_and_unknown_host_boundaries() {
    let _domain_guard = domain_worker_test_guard();
    let input = [
        "https://a.github.io",
        "https://b.github.io",
        "http://localhost:80/a",
        "https://intranet/a",
        "https://foo.local",
        "https://www.食狮.com.cn",
    ];
    let started = Instant::now();
    let parsed = domains(&input, started + Duration::from_secs(2)).unwrap();
    assert_eq!(
        parsed,
        [
            Some("a.github.io".into()),
            Some("b.github.io".into()),
            Some("localhost".into()),
            None,
            Some("foo.local".into()),
            Some("食狮.com.cn".into())
        ]
    );
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn source_host_normalizes_default_ports_and_js_whitespace_without_changing_native_rules() {
    assert_eq!(
        host("\u{feff}https://Example.com:443/a\u{feff}"),
        Some("example.com".into())
    );
    assert_eq!(host("example.com:80/a"), Some("example.com".into()));
    assert_eq!(host("localhost"), None);
    assert_eq!(host("http://localhost:80"), Some("localhost".into()));
    assert_eq!(host("http://[::1]:8080"), Some("[::1]:8080".into()));
    assert_eq!(unicode_domain("xn--mnchen-3ya.de"), "münchen.de");
    assert_eq!(unicode_domain("食狮.com.cn"), "食狮.com.cn");
}
