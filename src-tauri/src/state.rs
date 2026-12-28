use jink_core::{AppRef, Config, Explanation, Language, Router, SourceApp, Store, Target};
use jink_platform::resolve::resolve;
use jink_platform::{config_dir, native, InstalledBrowser};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{PoisonError, RwLock, RwLockReadGuard};
use url::Url;

pub struct AppState {
    store: Store,
    inner: RwLock<Inner>,
    launched_by_link: AtomicBool,
    /// The saved configuration was unreadable and has been set aside.
    pub reset: bool,
}

pub struct Inner {
    pub config: Config,
    pub browsers: Vec<InstalledBrowser>,
    router: Router,
}

/// What a link would open, for the rule tester.
#[derive(serde::Serialize)]
pub struct Preview {
    #[serde(flatten)]
    explanation: Explanation,
    url: Url,
    opens: Option<Target>,
}

impl AppState {
    /// For the GUI: creates the configuration on first launch.
    pub fn load() -> Self {
        let mut state = Self::load_read_only();
        if state.reset {
            if let Err(e) = state.store.quarantine() {
                eprintln!("jink: {e}");
            }
        }
        let inner = state.inner.get_mut().unwrap_or_else(PoisonError::into_inner);
        if inner.config.fallback.is_none() {
            // Links keep opening where they did before Jink took over.
            inner.config.fallback = native()
                .current_default(&inner.browsers)
                .or_else(|| inner.browsers.first().map(|b| b.browser.clone()))
                .map(|browser| Target { browser, profile: None });
            inner.router = Router::new(&inner.config);
            if let Err(e) = state.store.save(&inner.config) {
                eprintln!("jink: {e}");
            }
        }
        state
    }

    pub fn load_read_only() -> Self {
        let store = Store::new(config_dir().unwrap_or_else(std::env::temp_dir));
        let (config, reset) = match store.load() {
            Ok(config) => (config.unwrap_or_default(), false),
            Err(e) => {
                eprintln!("jink: {e}");
                (Config::default(), true)
            }
        };
        let router = Router::new(&config);
        let browsers = native().list_browsers();
        Self {
            store,
            inner: RwLock::new(Inner { config, browsers, router }),
            launched_by_link: AtomicBool::new(false),
            reset,
        }
    }

    pub fn read(&self) -> RwLockReadGuard<'_, Inner> {
        self.inner.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn launched_by_link(&self) -> bool {
        self.launched_by_link.load(Ordering::Relaxed)
    }

    pub fn save(&self, config: Config) -> Result<(), String> {
        let mut inner = self.inner.write().unwrap_or_else(PoisonError::into_inner);
        self.store.save(&config).map_err(|e| e.to_string())?;
        inner.router = Router::new(&config);
        inner.config = config;
        Ok(())
    }

    pub fn rescan(&self) {
        let browsers = native().list_browsers();
        self.inner.write().unwrap_or_else(PoisonError::into_inner).browsers = browsers;
    }

    #[cfg(target_os = "macos")]
    pub fn open_link(&self, url: &Url, source: Option<&SourceApp>) {
        self.launched_by_link.store(true, Ordering::Relaxed);
        if let Err(e) = self.try_open_link(url, source) {
            eprintln!("jink: {e}");
        }
    }

    pub fn try_open_link(&self, url: &Url, source: Option<&SourceApp>) -> Result<(), String> {
        let start = std::time::Instant::now();
        if self.is_stale(url, source) {
            self.rescan();
        }
        let inner = self.read();
        let decision = inner.router.route(url, source);
        let resolved = resolve(&decision, inner.config.fallback.as_ref(), &inner.browsers)
            .ok_or("No browser is installed.")?;
        let browser = &inner.browsers[resolved.browser];
        let result = native().open(url, browser, resolved.profile).map_err(|e| e.to_string());
        // Off by default: links are private. Set JINK_TRACE=1 to diagnose routing.
        if std::env::var_os("JINK_TRACE").is_some() {
            eprintln!(
                "jink: {url} from {source:?} -> {} {:?} ({:?}) in {:?}",
                browser.name,
                resolved.profile,
                decision.reason,
                start.elapsed()
            );
        }
        result
    }

    /// The wanted browser, or its profile, is not in the list from the last scan.
    fn is_stale(&self, url: &Url, source: Option<&SourceApp>) -> bool {
        let inner = self.read();
        let Some(target) = inner.router.route(url, source).target else {
            return false;
        };
        let known = inner.browsers.iter().find(|b| b.browser.same_browser(&target.browser));
        !known.is_some_and(|b| {
            b.path.symlink_metadata().is_ok()
                && target.profile.is_none_or(|id| b.profiles.iter().any(|p| p.id == id))
        })
    }

    pub fn preview(&self, url: Url, app: Option<AppRef>) -> Preview {
        let source = app.map(|app| SourceApp { app, confidence: jink_core::Confidence::Exact });
        let inner = self.read();
        let explanation = inner.router.explain(&url, source.as_ref());
        let fallback = inner.config.fallback.as_ref();
        let opens = resolve(&explanation.decision, fallback, &inner.browsers).map(|r| Target {
            browser: inner.browsers[r.browser].browser.clone(),
            profile: r.profile.map(Into::into),
        });
        Preview { explanation, url, opens }
    }

    pub fn is_chinese(&self) -> bool {
        match self.read().config.preferences.language {
            Language::ZhCn => true,
            Language::En => false,
            Language::System => system_is_chinese(),
        }
    }
}

pub fn system_is_chinese() -> bool {
    sys_locale::get_locale().is_some_and(|l| l.to_lowercase().starts_with("zh"))
}
