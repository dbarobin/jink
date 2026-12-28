//! Compiles a single condition into something cheap to evaluate.

use crate::model::{AppRef, Condition, SourceApp};
use percent_encoding::percent_decode_str;
use regex::{Regex, RegexBuilder};
use thiserror::Error;
use url::{Host, Url};

/// Upper bound for a compiled expression, so an imported backup cannot exhaust memory.
const REGEX_SIZE_LIMIT: usize = 1 << 20;

#[derive(Debug, Error, PartialEq)]
pub enum ConditionError {
    #[error("the value is empty")]
    Empty,
    #[error("invalid domain: {0}")]
    Domain(String),
    #[error("invalid regular expression: {0}")]
    Regex(String),
    #[error("the source app has no identifier")]
    App,
}

/// The parts of a link that conditions look at, computed once per link.
pub struct Link<'a> {
    host: Option<String>,
    raw: &'a str,
    raw_lower: String,
    decoded_lower: String,
    source: Option<&'a SourceApp>,
}

impl<'a> Link<'a> {
    pub fn new(url: &'a Url, source: Option<&'a SourceApp>) -> Self {
        let raw = url.as_str();
        Self {
            host: url.host_str().map(|h| h.trim_end_matches('.').to_ascii_lowercase()),
            raw,
            raw_lower: raw.to_lowercase(),
            decoded_lower: percent_decode_str(raw).decode_utf8_lossy().to_lowercase(),
            source,
        }
    }
}

#[derive(Debug)]
pub enum Matcher {
    HostExact(String),
    /// Holds `example.com`; matches it and every subdomain.
    HostTree(String),
    HostGlob(Regex),
    Contains(String),
    Regex(Regex),
    Source(AppRef),
}

impl Matcher {
    pub fn compile(condition: &Condition) -> Result<Self, ConditionError> {
        match condition {
            Condition::Domain { pattern } => compile_domain(pattern),
            Condition::UrlContains { keyword } => {
                let keyword = keyword.trim();
                if keyword.is_empty() {
                    return Err(ConditionError::Empty);
                }
                Ok(Matcher::Contains(keyword.to_lowercase()))
            }
            Condition::UrlRegex { pattern } => {
                if pattern.is_empty() {
                    return Err(ConditionError::Empty);
                }
                build_regex(pattern).map(Matcher::Regex)
            }
            Condition::SourceApp { app } => {
                if app.macos.is_empty() && app.windows.is_empty() {
                    return Err(ConditionError::App);
                }
                Ok(Matcher::Source(app.clone()))
            }
        }
    }

    pub fn matches(&self, link: &Link) -> bool {
        match self {
            Matcher::HostExact(host) => link.host.as_deref() == Some(host.as_str()),
            Matcher::HostTree(root) => link.host.as_deref().is_some_and(|host| {
                host.strip_suffix(root.as_str()).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
            }),
            Matcher::HostGlob(re) => link.host.as_deref().is_some_and(|h| re.is_match(h)),
            Matcher::Contains(k) => link.raw_lower.contains(k) || link.decoded_lower.contains(k),
            Matcher::Regex(re) => re.is_match(link.raw),
            // An unknown source never satisfies a source condition.
            Matcher::Source(app) => link.source.is_some_and(|s| s.app.same_app(app)),
        }
    }
}

fn build_regex(pattern: &str) -> Result<Regex, ConditionError> {
    RegexBuilder::new(pattern)
        .size_limit(REGEX_SIZE_LIMIT)
        .build()
        .map_err(|e| ConditionError::Regex(e.to_string()))
}

fn compile_domain(input: &str) -> Result<Matcher, ConditionError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(ConditionError::Empty);
    }
    let invalid = || ConditionError::Domain(input.to_string());

    // Accept a pasted URL: keep only its host.
    let pattern = input.split_once("://").map_or(input, |(_, rest)| rest);
    let pattern = pattern.split(['/', '?', '#']).next().unwrap_or_default();
    let pattern = pattern.trim_end_matches('.');
    // Drop a port, but leave bracketed IPv6 literals alone.
    let pattern = match pattern.rsplit_once(':') {
        Some((host, port)) if !pattern.ends_with(']') && port.chars().all(|c| c.is_ascii_digit()) => host,
        _ => pattern,
    };

    let parse = |h: &str| Host::parse(h).map(|h| h.to_string()).map_err(|_| invalid());

    if let Some(root) = pattern.strip_prefix("*.") {
        if !root.contains('*') {
            return parse(root).map(Matcher::HostTree);
        }
    }
    if !pattern.contains('*') {
        return parse(pattern).map(Matcher::HostExact);
    }
    if !pattern.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '*' | '.' | '-' | '_')) {
        return Err(invalid());
    }
    let body = regex::escape(&pattern.to_ascii_lowercase()).replace(r"\*", ".*");
    build_regex(&format!("^{body}$")).map(Matcher::HostGlob)
}
