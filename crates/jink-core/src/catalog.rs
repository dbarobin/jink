//! Well-known browsers and link sources, with their identifiers on each platform.

use crate::model::{AppRef, BrowserRef};

/// How a browser stores and selects profiles. Paths are relative to the
/// per-user application data directory of the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profiles {
    Unsupported,
    Chromium { macos: &'static str, windows: &'static str },
    Firefox { macos: &'static str, windows: &'static str },
}

#[derive(Debug)]
pub struct KnownBrowser {
    pub id: &'static str,
    pub name: &'static str,
    pub macos: &'static [&'static str],
    pub windows: &'static [&'static str],
    pub profiles: Profiles,
}

const fn browser(
    id: &'static str,
    name: &'static str,
    macos: &'static [&'static str],
    windows: &'static [&'static str],
    profiles: Profiles,
) -> KnownBrowser {
    KnownBrowser { id, name, macos, windows, profiles }
}

use Profiles::{Chromium, Firefox, Unsupported};

pub const BROWSERS: &[KnownBrowser] = &[
    browser("safari", "Safari", &["com.apple.Safari"], &[], Unsupported),
    browser(
        "chrome",
        "Google Chrome",
        &["com.google.Chrome"],
        &["chrome.exe"],
        Chromium { macos: "Google/Chrome", windows: r"Google\Chrome\User Data" },
    ),
    browser("arc", "Arc", &["company.thebrowser.Browser"], &["arc.exe"], Unsupported),
    browser(
        "edge",
        "Microsoft Edge",
        &["com.microsoft.edgemac"],
        &["msedge.exe"],
        Chromium { macos: "Microsoft Edge", windows: r"Microsoft\Edge\User Data" },
    ),
    browser(
        "firefox",
        "Firefox",
        &["org.mozilla.firefox"],
        &["firefox.exe"],
        Firefox { macos: "Firefox", windows: r"Mozilla\Firefox" },
    ),
    browser(
        "brave",
        "Brave",
        &["com.brave.Browser"],
        &["brave.exe"],
        Chromium { macos: "BraveSoftware/Brave-Browser", windows: r"BraveSoftware\Brave-Browser\User Data" },
    ),
    browser(
        "vivaldi",
        "Vivaldi",
        &["com.vivaldi.Vivaldi"],
        &["vivaldi.exe"],
        Chromium { macos: "Vivaldi", windows: r"Vivaldi\User Data" },
    ),
    browser("opera", "Opera", &["com.operasoftware.Opera"], &["opera.exe"], Unsupported),
    browser(
        "chromium",
        "Chromium",
        &["org.chromium.Chromium"],
        &[],
        Chromium { macos: "Chromium", windows: r"Chromium\User Data" },
    ),
    browser("zen", "Zen Browser", &["app.zen-browser.zen"], &["zen.exe"], Unsupported),
    browser("dia", "Dia", &["company.thebrowser.dia"], &[], Unsupported),
    browser("orion", "Orion", &["com.kagi.kagimacOS"], &[], Unsupported),
    browser("duckduckgo", "DuckDuckGo", &["com.duckduckgo.macos.browser"], &["duckduckgo.exe"], Unsupported),
];

/// Apps that links commonly come from: (name, macOS bundle ids, Windows executables).
const APPS: &[(&str, &[&str], &[&str])] = &[
    ("Slack", &["com.tinyspeck.slackmacgap"], &["slack.exe"]),
    ("微信 WeChat", &["com.tencent.xinWeChat"], &["Weixin.exe", "WeChat.exe"]),
    ("企业微信 WeCom", &["com.tencent.WeWorkMac"], &["WXWork.exe"]),
    ("飞书 Feishu / Lark", &["com.electron.lark", "com.larksuite.larkApp"], &["Feishu.exe", "Lark.exe"]),
    ("钉钉 DingTalk", &["com.alibaba.DingTalkMac"], &["DingTalk.exe"]),
    ("QQ", &["com.tencent.qq"], &["QQ.exe"]),
    ("Telegram", &["ru.keepcoder.Telegram", "org.telegram.desktop"], &["Telegram.exe"]),
    ("Discord", &["com.hnc.Discord"], &["Discord.exe"]),
    ("WhatsApp", &["net.whatsapp.WhatsApp"], &["WhatsApp.exe"]),
    ("Microsoft Teams", &["com.microsoft.teams2"], &["ms-teams.exe"]),
    ("Zoom", &["us.zoom.xos"], &["Zoom.exe"]),
    ("Microsoft Outlook", &["com.microsoft.Outlook"], &["OUTLOOK.EXE", "olk.exe"]),
    ("Apple Mail", &["com.apple.mail"], &[]),
    ("Notion", &["notion.id"], &["Notion.exe"]),
    ("Obsidian", &["md.obsidian"], &["Obsidian.exe"]),
    ("Visual Studio Code", &["com.microsoft.VSCode"], &["Code.exe"]),
];

fn contains(ids: &[&str], id: &str) -> bool {
    ids.iter().any(|x| x.eq_ignore_ascii_case(id))
}

pub fn browser_by_id(id: &str) -> Option<&'static KnownBrowser> {
    BROWSERS.iter().find(|b| b.id == id)
}

pub fn browser_by_bundle_id(id: &str) -> Option<&'static KnownBrowser> {
    BROWSERS.iter().find(|b| contains(b.macos, id))
}

pub fn browser_by_exe(exe: &str) -> Option<&'static KnownBrowser> {
    BROWSERS.iter().find(|b| contains(b.windows, exe))
}

impl KnownBrowser {
    pub fn reference(&self) -> BrowserRef {
        BrowserRef::Known { id: self.id.to_string() }
    }
}

pub fn apps() -> Vec<AppRef> {
    let own = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect();
    APPS.iter()
        .map(|(name, macos, windows)| AppRef {
            name: name.to_string(),
            macos: own(macos),
            windows: own(windows),
        })
        .collect()
}

/// Replaces a platform-specific reference with the cross-platform catalog entry, if any.
pub fn enrich(app: AppRef) -> AppRef {
    apps().into_iter().find(|known| known.same_app(&app)).unwrap_or(app)
}
