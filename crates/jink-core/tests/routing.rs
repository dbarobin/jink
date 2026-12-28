use jink_core::router::validate;
use jink_core::*;
use url::Url;
use uuid::Uuid;

fn known(id: &str) -> Target {
    Target { browser: BrowserRef::Known { id: id.into() }, profile: None }
}
fn rule(target: &str, mode: MatchMode, conditions: Vec<Condition>) -> Rule {
    Rule { id: Uuid::new_v4(), name: target.into(), enabled: true, mode, conditions, target: known(target) }
}
fn domain(p: &str) -> Condition {
    Condition::Domain { pattern: p.into() }
}
fn contains(k: &str) -> Condition {
    Condition::UrlContains { keyword: k.into() }
}
fn regex(p: &str) -> Condition {
    Condition::UrlRegex { pattern: p.into() }
}
fn slack() -> AppRef {
    AppRef {
        name: "Slack".into(),
        macos: vec!["com.tinyspeck.slackmacgap".into()],
        windows: vec!["slack.exe".into()],
    }
}
fn from(app: AppRef) -> SourceApp {
    SourceApp { app, confidence: Confidence::Exact }
}
fn config(rules: Vec<Rule>) -> Config {
    Config { rules, fallback: Some(known("safari")), ..Config::default() }
}
fn hits(condition: Condition, url: &str) -> bool {
    let c = config(vec![rule("chrome", MatchMode::All, vec![condition])]);
    Router::new(&c).route(&Url::parse(url).unwrap(), None).reason == Reason::Rule
}

#[test]
fn exact_domain() {
    assert!(hits(domain("github.com"), "https://github.com/a"));
    assert!(hits(domain(" GitHub.com "), "https://GITHUB.com:8443/a"));
    assert!(hits(domain("https://github.com/path"), "https://github.com/"));
    assert!(hits(domain("github.com:443"), "https://github.com/"));
    assert!(!hits(domain("github.com"), "https://api.github.com/"));
    assert!(!hits(domain("github.com"), "https://evil.com/github.com"));
}

#[test]
fn wildcard_domain_includes_apex_but_not_lookalikes() {
    let p = || domain("*.github.com");
    assert!(hits(p(), "https://github.com/"));
    assert!(hits(p(), "https://api.github.com/"));
    assert!(hits(p(), "https://a.b.github.com./"));
    assert!(!hits(p(), "https://notgithub.com/"));
    assert!(!hits(p(), "https://github.com.evil.com/"));
    assert!(!hits(p(), "https://github.com@evil.com/"));
}

#[test]
fn inner_wildcards() {
    assert!(hits(domain("git*.corp.com"), "https://gitlab.corp.com/"));
    assert!(hits(domain("jira.*.com"), "https://jira.acme.com/"));
    assert!(!hits(domain("jira.*.com"), "https://jiraXacme.com/"));
    assert!(hits(domain("*"), "http://localhost:3000/"));
}

#[test]
fn international_domains_and_keywords() {
    assert!(hits(domain("*.例子.中国"), "https://www.例子.中国/"));
    assert!(hits(contains("文档"), "https://a.com/文档"));
}

#[test]
fn url_conditions() {
    assert!(hits(contains("/PULL/"), "https://github.com/a/b/pull/1"));
    assert!(!hits(contains("  "), "https://a.com/"));
    assert!(hits(regex(r"^https://[^/]+/issues/\d+$"), "https://a.com/issues/42"));
    assert!(!hits(regex(r"^https://[^/]+/issues/\d+$"), "https://a.com/issues/x"));
    assert!(!hits(regex("("), "https://a.com/("));
}

#[test]
fn unknown_source_never_matches() {
    let c = config(vec![rule("chrome", MatchMode::All, vec![Condition::SourceApp { app: slack() }])]);
    let router = Router::new(&c);
    let url = Url::parse("https://a.com").unwrap();
    assert_eq!(router.route(&url, None).reason, Reason::Fallback);
    assert_eq!(router.route(&url, Some(&from(slack()))).reason, Reason::Rule);
    // Only one platform's identifier is known at runtime.
    let mac = AppRef { macos: slack().macos, ..AppRef::default() };
    let win = AppRef { windows: vec!["SLACK.EXE".into()], ..AppRef::default() };
    assert_eq!(router.route(&url, Some(&from(mac))).reason, Reason::Rule);
    assert_eq!(router.route(&url, Some(&from(win))).reason, Reason::Rule);
    let same_name = AppRef { name: "Slack".into(), ..AppRef::default() };
    assert_eq!(router.route(&url, Some(&from(same_name))).reason, Reason::Fallback);
}

#[test]
fn all_any_and_empty() {
    let url = Url::parse("https://github.com/x").unwrap();
    let two = || vec![domain("github.com"), contains("missing")];
    let run = |r| Router::new(&config(vec![r])).route(&url, None).reason;
    assert_eq!(run(rule("chrome", MatchMode::All, two())), Reason::Fallback);
    assert_eq!(run(rule("chrome", MatchMode::Any, two())), Reason::Rule);
    assert_eq!(run(rule("chrome", MatchMode::All, vec![])), Reason::Fallback);
}

#[test]
fn priority_disabled_and_explain_agree_with_route() {
    let mut off = rule("edge", MatchMode::All, vec![domain("github.com")]);
    off.enabled = false;
    let first = rule("chrome", MatchMode::All, vec![contains("github")]);
    let second = rule("firefox", MatchMode::All, vec![domain("github.com")]);
    let id = first.id;
    let router = Router::new(&config(vec![off, first, second]));
    let url = Url::parse("https://github.com/").unwrap();
    let explained = router.explain(&url, None);
    assert_eq!(explained.decision, router.route(&url, None));
    assert_eq!(explained.decision.matched_rule, Some(id));
    assert_eq!(explained.decision.target, Some(known("chrome")));
    assert!(explained.rules.iter().all(|r| r.matched));
    assert!(!explained.rules[0].enabled);
}

#[test]
fn no_fallback_means_no_target() {
    let d = Router::new(&Config::default()).route(&Url::parse("https://a.com").unwrap(), None);
    assert_eq!(d.reason, Reason::NoTarget);
}

#[test]
fn validation_reports_the_bad_condition() {
    let r = rule("chrome", MatchMode::Any, vec![domain("ok.com"), regex("(")]);
    let id = r.id;
    let (rule_id, index, _) = validate(&config(vec![r])).unwrap_err();
    assert_eq!((rule_id, index), (id, 1));
}

#[test]
fn store_round_trip_backup_and_quarantine() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("nested"));
    assert!(store.load().unwrap().is_none());
    let first = config(vec![rule("chrome", MatchMode::All, vec![domain("a.com")])]);
    store.save(&first).unwrap();
    assert_eq!(store.load().unwrap().unwrap(), first);
    store.save(&Config::default()).unwrap();

    let file = dir.path().join("nested/config.json");
    std::fs::write(&file, "{ broken").unwrap();
    assert_eq!(store.load().unwrap().unwrap(), first, "recovers from the backup");
    // Saving over a broken file must not poison the good backup.
    store.save(&Config::default()).unwrap();
    std::fs::write(&file, "{ broken").unwrap();
    assert_eq!(store.load().unwrap().unwrap(), first);

    std::fs::remove_file(dir.path().join("nested/config.json.bak")).unwrap();
    assert!(store.load().is_err());
    assert!(store.quarantine().unwrap().exists());
}

#[test]
fn newer_schema_is_refused() {
    let r = store::parse(br#"{"schema_version": 99, "something": 1}"#);
    assert!(matches!(r, Err(StoreError::TooNew(99))));
}

#[test]
fn routing_a_thousand_rules_is_fast() {
    let rules =
        (0..1000).map(|i| rule("chrome", MatchMode::All, vec![domain(&format!("*.site{i}.com"))])).collect();
    let router = Router::new(&config(rules));
    let url = Url::parse("https://www.nothing.com/some/path").unwrap();
    let start = std::time::Instant::now();
    for _ in 0..100 {
        router.route(&url, None);
    }
    let each = start.elapsed() / 100;
    println!("1000 rules: {each:?} per link");
    assert!(each.as_millis() < 5);
}
