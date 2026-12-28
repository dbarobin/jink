use crate::*;
use block2::RcBlock;
use jink_core::catalog::{self, Profiles};
use jink_core::{Confidence, SourceApp};
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread};
use objc2_app_kit::{
    NSApplicationActivationPolicy, NSApplicationDidFinishLaunchingNotification,
    NSApplicationWillFinishLaunchingNotification, NSBitmapImageFileType, NSBitmapImageRep,
    NSRunningApplication, NSWorkspace, NSWorkspaceOpenConfiguration,
};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSArray, NSBundle, NSDictionary, NSError, NSNotification,
    NSNotificationCenter, NSObject, NSPoint, NSRect, NSSize, NSString, NSURL,
};
use objc2_uniform_type_identifiers::UTTypeHTML;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub struct Native;

fn ns_url(url: &Url) -> Option<Retained<NSURL>> {
    NSURL::URLWithString(&NSString::from_str(url.as_str()))
}

fn https_probe() -> Retained<NSURL> {
    NSURL::URLWithString(&NSString::from_str("https://example.com")).expect("a constant URL")
}

fn url_path(url: &NSURL) -> Option<PathBuf> {
    url.path().map(|p| PathBuf::from(p.to_string()))
}

/// (bundle identifier, display name) of an app bundle.
fn bundle_info(path: &Path) -> Option<(String, String)> {
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(path.to_str()?))?;
    let id = bundle.bundleIdentifier()?.to_string();
    let name = path.file_stem()?.to_string_lossy().into_owned();
    Some((id, name))
}

fn browser_ref(id: &str, name: &str) -> BrowserRef {
    match catalog::browser_by_bundle_id(id) {
        Some(known) => known.reference(),
        None => {
            BrowserRef::Custom { app: AppRef { name: name.into(), macos: vec![id.into()], windows: vec![] } }
        }
    }
}

/// Apps that register for web links and HTML without being browsers.
fn is_not_a_browser(bundle_id: &str) -> bool {
    ["com.googlecode.iterm2", "org.hammerspoon.Hammerspoon"].contains(&bundle_id)
}

fn is_self(bundle_id: &str) -> bool {
    bundle_id.eq_ignore_ascii_case(APP_ID)
}

fn scan_browsers() -> Vec<InstalledBrowser> {
    let workspace = NSWorkspace::sharedWorkspace();
    // Terminals and editors claim https or HTML alone; browsers claim both.
    let html: Vec<PathBuf> = workspace
        .URLsForApplicationsToOpenContentType(unsafe { UTTypeHTML })
        .iter()
        .filter_map(|u| url_path(&u))
        .collect();
    let mut browsers: Vec<InstalledBrowser> = Vec::new();
    for app in workspace.URLsForApplicationsToOpenURL(&https_probe()).iter() {
        let Some(path) = url_path(&app) else { continue };
        let Some((id, name)) = bundle_info(&path) else { continue };
        let known = catalog::browser_by_bundle_id(&id);
        if is_self(&id) || is_not_a_browser(&id) || (known.is_none() && !html.contains(&path)) {
            continue;
        }
        // Parallels mirrors Windows browsers under their original names.
        let name = match id.starts_with("com.parallels.winapp.") {
            true => format!("{name} (Parallels)"),
            false => name,
        };
        let browser = browser_ref(&id, &name);
        // The system lists the preferred copy of an app first.
        if browsers.iter().any(|b| b.browser.same_browser(&browser)) {
            continue;
        }
        let (profiles, profile_names_hidden) = known.map(profiles::list).unwrap_or_default();
        browsers.push(InstalledBrowser {
            browser,
            name: known.map_or(name, |k| k.name.to_string()),
            path,
            profiles,
            profile_names_hidden,
        });
    }
    browsers.sort_by_key(|b| b.name.to_lowercase());
    browsers
}

fn running_apps() -> Vec<AppRef> {
    let mut apps: Vec<AppRef> = Vec::new();
    for app in NSWorkspace::sharedWorkspace().runningApplications().iter() {
        if app.activationPolicy() != NSApplicationActivationPolicy::Regular {
            continue;
        }
        if let Some(app) = describe(&app) {
            if !apps.iter().any(|a| a.same_app(&app)) {
                apps.push(app);
            }
        }
    }
    apps
}

impl Platform for Native {
    fn list_browsers(&self) -> Vec<InstalledBrowser> {
        autoreleasepool(|_| scan_browsers())
    }

    fn list_running_apps(&self) -> Vec<AppRef> {
        autoreleasepool(|_| running_apps())
    }

    fn default_status(&self) -> DefaultStatus {
        if own_bundle().is_none() {
            return DefaultStatus::Unavailable;
        }
        match default_handler() {
            Some((id, _)) if is_self(&id) => DefaultStatus::Default,
            _ => DefaultStatus::NotDefault,
        }
    }

    fn current_default(&self, browsers: &[InstalledBrowser]) -> Option<BrowserRef> {
        let (id, name) = default_handler().filter(|(id, _)| !is_self(id))?;
        resolve::find(&browser_ref(&id, &name), browsers).map(|b| b.browser.clone())
    }

    fn request_default(&self) -> Result<RequestOutcome> {
        let app = own_bundle().ok_or(PlatformError::NotBundled)?;
        let workspace = NSWorkspace::sharedWorkspace();
        for scheme in ["http", "https"] {
            workspace.setDefaultApplicationAtURL_toOpenURLsWithScheme_completionHandler(
                &app,
                &NSString::from_str(scheme),
                None,
            );
        }
        Ok(RequestOutcome::Prompted)
    }

    fn open(&self, url: &Url, browser: &InstalledBrowser, profile: Option<&str>) -> Result<()> {
        let target = ns_url(url).ok_or_else(|| PlatformError::Launch("invalid URL".into()))?;
        let path = browser.path.to_str().ok_or_else(|| PlatformError::Launch("invalid path".into()))?;
        let app = NSURL::fileURLWithPath(&NSString::from_str(path));
        let config = NSWorkspaceOpenConfiguration::configuration();
        let workspace = NSWorkspace::sharedWorkspace();
        let done = RcBlock::new(|_: *mut NSRunningApplication, error: *mut NSError| {
            if let Some(error) = unsafe { error.as_ref() } {
                eprintln!("jink: {}", error.localizedDescription());
            }
        });

        let kind = match &browser.browser {
            BrowserRef::Known { id } => catalog::browser_by_id(id).map(|k| k.profiles),
            BrowserRef::Custom { .. } => None,
        };
        match (profile, kind) {
            (Some(profile), Some(kind)) if kind != Profiles::Unsupported => {
                // Arguments only reach a new process; the browser hands them
                // over to its running instance and exits.
                let args: Vec<_> = profiles::args(kind, profile, url)
                    .iter()
                    .map(|a| NSString::from_str(&a.to_string_lossy()))
                    .collect();
                config.setArguments(&NSArray::from_retained_slice(&args));
                config.setCreatesNewApplicationInstance(true);
                workspace.openApplicationAtURL_configuration_completionHandler(&app, &config, Some(&done));
            }
            _ => workspace.openURLs_withApplicationAtURL_configuration_completionHandler(
                &NSArray::from_retained_slice(&[target]),
                &app,
                &config,
                Some(&done),
            ),
        }
        Ok(())
    }

    fn icon(&self, browser: &InstalledBrowser) -> Option<Vec<u8>> {
        // Commands run on threads without a pool, where every image would leak.
        autoreleasepool(|_| {
            let path = NSString::from_str(browser.path.to_str()?);
            let image = NSWorkspace::sharedWorkspace().iconForFile(&path);
            // Render one small size; an icon holds up to 1024 px at 2x.
            let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(64.0, 64.0));
            let small = unsafe { image.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
            let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &small);
            let png = unsafe {
                rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
            }?;
            Some(png.to_vec())
        })
    }
}

fn own_bundle() -> Option<Retained<NSURL>> {
    let url = NSBundle::mainBundle().bundleURL();
    url_path(&url)?.extension().is_some_and(|e| e == "app").then_some(url)
}

fn default_handler() -> Option<(String, String)> {
    autoreleasepool(|_| {
        let app = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&https_probe())?;
        bundle_info(&url_path(&app)?)
    })
}

/// Identifies an app, attributing helpers nested in a bundle to the outer app.
fn describe(app: &NSRunningApplication) -> Option<AppRef> {
    let path = app.bundleURL().and_then(|u| url_path(&u));
    let outer = path
        .as_deref()
        .and_then(|p| p.ancestors().filter(|a| a.extension().is_some_and(|e| e == "app")).last());
    let (id, name) = outer.and_then(bundle_info).or_else(|| {
        let id = app.bundleIdentifier()?.to_string();
        let name = app.localizedName().map_or_else(|| id.clone(), |n| n.to_string());
        Some((id, name))
    })?;
    (!is_self(&id)).then(|| catalog::enrich(AppRef { name, macos: vec![id], windows: vec![] }))
}

fn parent_pid(pid: i32) -> Option<i32> {
    // The short variant also works for processes of other users, such as the
    // root-owned `login` between a terminal and its shell.
    let mut info: libc::proc_bsdshortinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdshortinfo>() as i32;
    let read =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDT_SHORTBSDINFO, 0, (&raw mut info).cast(), size) };
    (read == size).then_some(info.pbsi_ppid as i32)
}

/// Command line tools such as `open` are attributed to the terminal they run in.
fn app_of_process(mut pid: i32) -> Option<AppRef> {
    for _ in 0..16 {
        if pid <= 1 {
            return None;
        }
        let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid);
        if let Some(app) = app.and_then(|a| describe(&a)) {
            return Some(app);
        }
        pid = parent_pid(pid)?;
    }
    None
}

fn source_of(event: &NSAppleEventDescriptor) -> Option<SourceApp> {
    let sender = event
        .attributeDescriptorForKeyword(four_cc(b"spid"))
        .map(|d| d.int32Value())
        .and_then(app_of_process);
    if let Some(app) = sender {
        return Some(SourceApp { app, confidence: Confidence::Exact });
    }
    let front = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(SourceApp { app: describe(&front)?, confidence: Confidence::Inferred })
}

const fn four_cc(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}

type Callback = Box<dyn Fn(Url, Option<SourceApp>) + Send + Sync>;
static CALLBACK: OnceLock<Callback> = OnceLock::new();

define_class!(
    // SAFETY: NSObject has no subclassing requirements and there is no Drop impl.
    #[unsafe(super(NSObject))]
    #[name = "JinkURLHandler"]
    struct UrlHandler;

    impl UrlHandler {
        #[unsafe(method(installHandler:))]
        fn install_handler(&self, _: &NSNotification) {
            unsafe {
                NSAppleEventManager::sharedAppleEventManager()
                    .setEventHandler_andSelector_forEventClass_andEventID(
                        self,
                        sel!(handleEvent:withReply:),
                        four_cc(b"GURL"),
                        four_cc(b"GURL"),
                    );
            }
        }

        #[unsafe(method(handleEvent:withReply:))]
        fn handle_event(&self, event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            let link = event
                .paramDescriptorForKeyword(four_cc(b"----"))
                .and_then(|d| d.stringValue())
                .and_then(|s| parse_link(&s.to_string()));
            if let (Some(url), Some(callback)) = (link, CALLBACK.get()) {
                callback(url, source_of(event));
            }
        }
    }
);

/// Receives links together with their sender. Call before the event loop starts:
/// a link that launches the app is delivered before `didFinishLaunching`.
pub fn on_open_url(callback: impl Fn(Url, Option<SourceApp>) + Send + Sync + 'static) {
    if CALLBACK.set(Box::new(callback)).is_err() {
        return;
    }
    let handler: Retained<UrlHandler> = unsafe { msg_send![UrlHandler::alloc(), init] };
    // Before launching finishes, for the link that launched the app; and again
    // afterwards, because AppKit puts its own handler back in between.
    for name in
        unsafe { [NSApplicationWillFinishLaunchingNotification, NSApplicationDidFinishLaunchingNotification] }
    {
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &handler,
                sel!(installHandler:),
                Some(name),
                None::<&AnyObject>,
            );
        }
    }
    // Neither the notification center nor the event manager retains it.
    std::mem::forget(handler);
}
