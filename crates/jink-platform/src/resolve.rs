//! Turns a routing decision into a browser that is really installed.

use crate::InstalledBrowser;
use jink_core::{BrowserRef, RouteDecision, Target};

#[derive(Debug, PartialEq, Eq)]
pub struct Resolved<'a> {
    pub browser: usize,
    pub profile: Option<&'a str>,
}

pub fn find<'b>(browser: &BrowserRef, installed: &'b [InstalledBrowser]) -> Option<&'b InstalledBrowser> {
    installed.iter().find(|b| b.browser.same_browser(browser))
}

/// Rule target, then fallback, then any installed browser. The profile is
/// dropped when it no longer exists: Chromium would create an empty one.
pub fn resolve<'a>(
    decision: &'a RouteDecision,
    fallback: Option<&'a Target>,
    installed: &[InstalledBrowser],
) -> Option<Resolved<'a>> {
    let candidates = decision.target.iter().chain(fallback);
    for target in candidates {
        let found = installed.iter().position(|b| b.browser.same_browser(&target.browser));
        if let Some(index) = found {
            let profile =
                target.profile.as_deref().filter(|id| installed[index].profiles.iter().any(|p| p.id == *id));
            return Some(Resolved { browser: index, profile });
        }
    }
    (!installed.is_empty()).then_some(Resolved { browser: 0, profile: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Profile;
    use jink_core::Reason;

    fn target(id: &str, profile: Option<&str>) -> Target {
        Target { browser: BrowserRef::Known { id: id.into() }, profile: profile.map(Into::into) }
    }
    fn installed(id: &str) -> InstalledBrowser {
        InstalledBrowser {
            browser: target(id, None).browser,
            name: id.into(),
            path: id.into(),
            profiles: vec![Profile { id: "Work".into(), name: "Work".into() }],
            profile_names_hidden: false,
        }
    }
    fn decision(t: Option<Target>) -> RouteDecision {
        RouteDecision { matched_rule: None, target: t, reason: Reason::Rule }
    }

    #[test]
    fn degrades_step_by_step() {
        let list = [installed("safari"), installed("chrome")];
        let fallback = target("chrome", Some("Work"));
        let cases = [
            (Some(target("safari", Some("Work"))), Some(&fallback), 0, Some("Work")),
            (Some(target("safari", Some("Gone"))), Some(&fallback), 0, None),
            (Some(target("arc", None)), Some(&fallback), 1, Some("Work")),
            (Some(target("arc", None)), None, 0, None),
            (None, None, 0, None),
        ];
        for (wanted, fallback, browser, profile) in cases {
            let d = decision(wanted);
            assert_eq!(resolve(&d, fallback, &list), Some(Resolved { browser, profile }));
        }
        assert_eq!(resolve(&decision(None), Some(&fallback), &[]), None);
    }
}
