use crate::matcher::{ConditionError, Link, Matcher};
use crate::model::{Config, MatchMode, Reason, RouteDecision, SourceApp, Target};
use serde::Serialize;
use url::Url;
use uuid::Uuid;

struct CompiledRule {
    id: Uuid,
    enabled: bool,
    mode: MatchMode,
    /// `None` marks an invalid condition, which never matches.
    conditions: Vec<Option<Matcher>>,
    target: Target,
}

impl CompiledRule {
    fn combine(&self, mut results: impl Iterator<Item = bool>) -> bool {
        !self.conditions.is_empty()
            && match self.mode {
                MatchMode::All => results.all(|m| m),
                MatchMode::Any => results.any(|m| m),
            }
    }

    fn matches(&self, link: &Link) -> bool {
        self.combine(self.conditions.iter().map(|c| hit(c, link)))
    }
}

fn hit(condition: &Option<Matcher>, link: &Link) -> bool {
    condition.as_ref().is_some_and(|m| m.matches(link))
}

/// A configuration compiled for matching. Rebuild it whenever the configuration changes.
pub struct Router {
    rules: Vec<CompiledRule>,
    fallback: Option<Target>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RuleTrace {
    pub rule_id: Uuid,
    pub enabled: bool,
    /// Whether the conditions hold, regardless of `enabled` and priority.
    pub matched: bool,
    pub conditions: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Explanation {
    pub decision: RouteDecision,
    pub rules: Vec<RuleTrace>,
}

impl Router {
    pub fn new(config: &Config) -> Self {
        let rules = config
            .rules
            .iter()
            .map(|rule| CompiledRule {
                id: rule.id,
                enabled: rule.enabled,
                mode: rule.mode,
                conditions: rule.conditions.iter().map(|c| Matcher::compile(c).ok()).collect(),
                target: rule.target.clone(),
            })
            .collect();
        Self { rules, fallback: config.fallback.clone() }
    }

    pub fn route(&self, url: &Url, source: Option<&SourceApp>) -> RouteDecision {
        let link = Link::new(url, source);
        let winner = self.rules.iter().find(|r| r.enabled && r.matches(&link));
        self.decide(winner)
    }

    /// Like [`Router::route`], but evaluates everything so the UI can show why.
    pub fn explain(&self, url: &Url, source: Option<&SourceApp>) -> Explanation {
        let link = Link::new(url, source);
        let traces: Vec<RuleTrace> = self
            .rules
            .iter()
            .map(|rule| {
                let conditions: Vec<bool> = rule.conditions.iter().map(|c| hit(c, &link)).collect();
                RuleTrace {
                    rule_id: rule.id,
                    enabled: rule.enabled,
                    matched: rule.combine(conditions.iter().copied()),
                    conditions,
                }
            })
            .collect();
        let winner = traces.iter().position(|t| t.enabled && t.matched);
        Explanation { decision: self.decide(winner.map(|i| &self.rules[i])), rules: traces }
    }

    fn decide(&self, winner: Option<&CompiledRule>) -> RouteDecision {
        match (winner, &self.fallback) {
            (Some(rule), _) => RouteDecision {
                matched_rule: Some(rule.id),
                target: Some(rule.target.clone()),
                reason: Reason::Rule,
            },
            (None, Some(target)) => {
                RouteDecision { matched_rule: None, target: Some(target.clone()), reason: Reason::Fallback }
            }
            (None, None) => RouteDecision { matched_rule: None, target: None, reason: Reason::NoTarget },
        }
    }
}

/// Checks every condition of a configuration, e.g. before saving it.
pub fn validate(config: &Config) -> Result<(), (Uuid, usize, ConditionError)> {
    for rule in &config.rules {
        for (index, condition) in rule.conditions.iter().enumerate() {
            Matcher::compile(condition).map_err(|e| (rule.id, index, e))?;
        }
    }
    Ok(())
}
