use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub schema_version: u32,
    /// Order is priority: the first matching rule wins.
    #[serde(default)]
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub fallback: Option<Target>,
    #[serde(default)]
    pub preferences: Preferences,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            rules: Vec::new(),
            fallback: None,
            preferences: Preferences::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: Uuid,
    #[serde(default)]
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub mode: MatchMode,
    /// A rule without conditions never matches.
    pub conditions: Vec<Condition>,
    pub target: Target,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchMode {
    #[default]
    All,
    Any,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Condition {
    /// `github.com` (exact) or `*.github.com` (the domain and all subdomains).
    Domain {
        pattern: String,
    },
    /// Case-insensitive substring of the full URL.
    UrlContains {
        keyword: String,
    },
    UrlRegex {
        pattern: String,
    },
    SourceApp {
        app: AppRef,
    },
}

/// An application, identified on both platforms so that backups are portable.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRef {
    pub name: String,
    /// macOS bundle identifiers.
    #[serde(default)]
    pub macos: Vec<String>,
    /// Windows executable file names.
    #[serde(default)]
    pub windows: Vec<String>,
}

impl AppRef {
    /// Two references are the same app when they share an identifier. Names are only labels.
    pub fn same_app(&self, other: &AppRef) -> bool {
        fn overlap(a: &[String], b: &[String]) -> bool {
            a.iter().any(|x| b.iter().any(|y| x.eq_ignore_ascii_case(y)))
        }
        overlap(&self.macos, &other.macos) || overlap(&self.windows, &other.windows)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BrowserRef {
    /// A browser from the built-in catalog, e.g. `chrome`.
    Known {
        id: String,
    },
    Custom {
        app: AppRef,
    },
}

impl BrowserRef {
    pub fn same_browser(&self, other: &BrowserRef) -> bool {
        match (self, other) {
            (BrowserRef::Known { id: a }, BrowserRef::Known { id: b }) => a == b,
            (BrowserRef::Custom { app: a }, BrowserRef::Custom { app: b }) => a.same_app(b),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub browser: BrowserRef,
    /// Chromium profile directory or Firefox profile name; `None` leaves it to the browser.
    #[serde(default)]
    pub profile: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Reported by the system for this very link.
    Exact,
    /// Guessed from the foreground window.
    Inferred,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceApp {
    pub app: AppRef,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preferences {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub theme: Theme,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en")]
    En,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Rule,
    Fallback,
    NoTarget,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteDecision {
    pub matched_rule: Option<Uuid>,
    pub target: Option<Target>,
    pub reason: Reason,
}
