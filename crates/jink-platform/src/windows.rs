use crate::*;
use jink_core::catalog::{self, Profiles};
use jink_core::{Confidence, SourceApp};
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Shell::{
    AssocQueryStringW, SHChangeNotify, ShellExecuteW, ASSOCF_IS_PROTOCOL, ASSOCSTR_PROGID,
    SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
    MessageBoxW, MB_ICONERROR, SW_SHOWNORMAL,
};
use winreg::enums::*;
use winreg::{RegKey, HKEY};

pub struct Native;

const PROG_ID: &str = "JinkURL";
const CLIENT: &str = r"Software\Clients\StartMenuInternet\Jink";
const REGISTERED: &str = r"Software\RegisteredApplications";

fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn exe_name(path: &Path) -> Option<String> {
    path.file_name().map(|n| n.to_string_lossy().into_owned())
}

/// Extracts the executable from a registry command such as `"C:\a b\x.exe" -- "%1"`.
fn command_exe(command: &str) -> Option<PathBuf> {
    let command = command.trim();
    let exe = match command.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?,
        None => {
            let end = command.to_ascii_lowercase().find(".exe")? + 4;
            &command[..end]
        }
    };
    (!exe.is_empty()).then(|| PathBuf::from(exe))
}

struct Client {
    name: String,
    exe: PathBuf,
    prog_id: Option<String>,
}

/// Browsers registered under one `StartMenuInternet` root.
fn clients(root: HKEY, view: u32) -> Vec<Client> {
    let path = r"Software\Clients\StartMenuInternet";
    let Ok(key) = RegKey::predef(root).open_subkey_with_flags(path, KEY_READ | view) else {
        return Vec::new();
    };
    key.enum_keys()
        .flatten()
        .filter_map(|id| {
            let client = key.open_subkey(&id).ok()?;
            let command: String = client.open_subkey(r"shell\open\command").ok()?.get_value("").ok()?;
            let exe = command_exe(&command)?;
            let name = client.get_value::<String, _>("").ok().filter(|n| !n.is_empty()).unwrap_or(id);
            let prog_id =
                client.open_subkey(r"Capabilities\URLAssociations").and_then(|k| k.get_value("https")).ok();
            Some(Client { name, exe, prog_id })
        })
        .collect()
}

fn all_clients() -> Vec<Client> {
    let mut all = clients(HKEY_CURRENT_USER, 0);
    all.extend(clients(HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY));
    all.extend(clients(HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY));
    all
}

fn is_self(exe: &Path) -> bool {
    let own = std::env::current_exe().ok();
    exe_name(exe).is_some_and(|n| n.eq_ignore_ascii_case("jink.exe")) || own.is_some_and(|own| own == exe)
}

fn installed(name: &str, exe: PathBuf) -> Option<InstalledBrowser> {
    let file = exe_name(&exe)?;
    // Internet Explorer is still registered but only redirects to Edge.
    if is_self(&exe) || file.eq_ignore_ascii_case("iexplore.exe") {
        return None;
    }
    let known = catalog::browser_by_exe(&file);
    let (profiles, profile_names_hidden) = known.map(profiles::list).unwrap_or_default();
    Some(InstalledBrowser {
        browser: known.map_or_else(
            || BrowserRef::Custom { app: AppRef { name: name.into(), macos: vec![], windows: vec![file] } },
            |k| k.reference(),
        ),
        name: known.map_or(name, |k| k.name).to_string(),
        path: exe,
        profiles,
        profile_names_hidden,
    })
}

/// Store apps such as Arc are not in `StartMenuInternet`, but may provide an
/// execution alias, a reparse point that `CreateProcess` understands.
fn aliases() -> Vec<InstalledBrowser> {
    let Some(dir) = dirs::data_local_dir().map(|d| d.join(r"Microsoft\WindowsApps")) else {
        return Vec::new();
    };
    catalog::BROWSERS
        .iter()
        .flat_map(|known| known.windows.iter().map(move |exe| (known, *exe)))
        .filter_map(|(known, exe)| {
            let path = dir.join(exe);
            std::fs::symlink_metadata(&path).ok()?;
            installed(known.name, path)
        })
        .collect()
}

fn default_prog_id() -> Option<String> {
    let mut buffer = [0u16; 512];
    let mut length = buffer.len() as u32;
    let scheme = wide("https");
    let result = unsafe {
        AssocQueryStringW(
            ASSOCF_IS_PROTOCOL,
            ASSOCSTR_PROGID,
            scheme.as_ptr(),
            null(),
            buffer.as_mut_ptr(),
            &mut length,
        )
    };
    if result != 0 {
        return None;
    }
    let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..end]))
}

impl Platform for Native {
    fn list_browsers(&self) -> Vec<InstalledBrowser> {
        let registered =
            all_clients().into_iter().filter(|c| c.exe.is_file()).filter_map(|c| installed(&c.name, c.exe));
        let mut browsers: Vec<InstalledBrowser> = Vec::new();
        for candidate in registered.chain(aliases()) {
            if !browsers.iter().any(|b| b.browser.same_browser(&candidate.browser)) {
                browsers.push(candidate);
            }
        }
        browsers.sort_by_key(|b| b.name.to_lowercase());
        browsers
    }

    fn list_running_apps(&self) -> Vec<AppRef> {
        let mut pids: Vec<u32> = Vec::new();
        unsafe { EnumWindows(Some(collect_pid), &raw mut pids as LPARAM) };
        let mut apps: Vec<AppRef> = Vec::new();
        for app in pids.into_iter().filter_map(app_of_pid) {
            if !apps.iter().any(|a| a.same_app(&app)) {
                apps.push(app);
            }
        }
        apps
    }

    fn default_status(&self) -> DefaultStatus {
        match default_prog_id() {
            Some(id) if id.eq_ignore_ascii_case(PROG_ID) => DefaultStatus::Default,
            _ => DefaultStatus::NotDefault,
        }
    }

    fn current_default(&self, browsers: &[InstalledBrowser]) -> Option<BrowserRef> {
        let current = default_prog_id()?;
        let client = all_clients()
            .into_iter()
            .find(|c| c.prog_id.as_deref().is_some_and(|p| p.eq_ignore_ascii_case(&current)))?;
        browsers.iter().find(|b| b.path == client.exe).map(|b| b.browser.clone())
    }

    fn request_default(&self) -> Result<RequestOutcome> {
        register().map_err(|e| PlatformError::System(e.to_string()))?;
        let verb = wide("open");
        let page = wide("ms-settings:defaultapps?registeredAppUser=Jink");
        let result =
            unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), page.as_ptr(), null(), null(), SW_SHOWNORMAL) };
        // ShellExecute reports success as a value above 32.
        if result as isize <= 32 {
            return Err(PlatformError::System("could not open Settings".into()));
        }
        Ok(RequestOutcome::SettingsOpened)
    }

    fn open(&self, url: &Url, browser: &InstalledBrowser, profile: Option<&str>) -> Result<()> {
        let kind = match &browser.browser {
            BrowserRef::Known { id } => catalog::browser_by_id(id).map(|k| k.profiles),
            BrowserRef::Custom { .. } => None,
        };
        let args = match (profile, kind) {
            (Some(profile), Some(kind)) => profiles::args(kind, profile, url),
            _ => profiles::args(Profiles::Unsupported, "", url),
        };
        // No shell involved: the URL is always exactly one argument.
        Command::new(&browser.path)
            .args(args)
            .spawn()
            .map(drop)
            .map_err(|e| PlatformError::Launch(e.to_string()))
    }
}

/// Registers Jink as a browser for the current user; no elevation needed.
pub fn register() -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let exe = exe.to_string_lossy();
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let set = |path: &str, name: &str, value: &str| -> std::io::Result<()> {
        user.create_subkey(path)?.0.set_value(name, &value)
    };
    let icon = format!("{exe},0");
    let open = format!("\"{exe}\" \"%1\"");
    let class = format!(r"Software\Classes\{PROG_ID}");
    set(&class, "", "Jink Link")?;
    set(&class, "URL Protocol", "")?;
    set(&format!(r"{class}\DefaultIcon"), "", &icon)?;
    set(&format!(r"{class}\shell\open\command"), "", &open)?;

    set(CLIENT, "", "Jink")?;
    set(&format!(r"{CLIENT}\DefaultIcon"), "", &icon)?;
    set(&format!(r"{CLIENT}\shell\open\command"), "", &format!("\"{exe}\""))?;
    let capabilities = format!(r"{CLIENT}\Capabilities");
    set(&capabilities, "ApplicationName", "Jink")?;
    set(&capabilities, "ApplicationDescription", "Routes links to the right browser")?;
    set(&capabilities, "ApplicationIcon", &icon)?;
    set(&format!(r"{capabilities}\StartMenu"), "StartMenuInternet", "Jink")?;
    for scheme in ["http", "https"] {
        set(&format!(r"{capabilities}\URLAssociations"), scheme, PROG_ID)?;
    }
    for extension in [".htm", ".html"] {
        set(&format!(r"{capabilities}\FileAssociations"), extension, PROG_ID)?;
    }
    set(REGISTERED, "Jink", &capabilities)?;
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, null(), null()) };
    Ok(())
}

/// Removes everything [`register`] wrote. Called by the uninstaller.
pub fn unregister() {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let _ = user.delete_subkey_all(CLIENT);
    let _ = user.delete_subkey_all(format!(r"Software\Classes\{PROG_ID}"));
    if let Ok(key) = user.open_subkey_with_flags(REGISTERED, KEY_SET_VALUE) {
        let _ = key.delete_value("Jink");
    }
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, null(), null()) };
}

/// Shows an error when there is no window to show it in.
pub fn alert(message: &str) {
    let (text, title) = (wide(message), wide("Jink"));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}

struct Process(HANDLE);

impl Process {
    fn open(pid: u32) -> Option<Self> {
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        (!handle.is_null()).then_some(Self(handle))
    }

    fn path(&self) -> Option<PathBuf> {
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(self.0, 0, buffer.as_mut_ptr(), &mut length) };
        (ok != 0).then(|| OsString::from_wide(&buffer[..length as usize]).into())
    }

    fn created(&self) -> Option<u64> {
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let ok = unsafe { GetProcessTimes(self.0, &mut created, &mut exited, &mut kernel, &mut user) };
        (ok != 0).then_some((created.dwHighDateTime as u64) << 32 | created.dwLowDateTime as u64)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn parent_pid(pid: u32) -> Option<u32> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut parent = None;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            if entry.th32ProcessID == pid {
                parent = Some(entry.th32ParentProcessID);
                break;
            }
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        parent
    }
}

/// System processes that start programs on behalf of the app that was clicked.
fn is_broker(exe: &str) -> bool {
    [
        "explorer.exe",
        "runtimebroker.exe",
        "svchost.exe",
        "sihost.exe",
        "applicationframehost.exe",
        "openwith.exe",
    ]
    .iter()
    .any(|b| b.eq_ignore_ascii_case(exe))
}

fn app_from_exe(path: &Path) -> Option<AppRef> {
    let file = exe_name(path)?;
    if is_self(path) || is_broker(&file) {
        return None;
    }
    let name = path.file_stem()?.to_string_lossy().into_owned();
    Some(catalog::enrich(AppRef { name, macos: vec![], windows: vec![file] }))
}

fn app_of_pid(pid: u32) -> Option<AppRef> {
    app_from_exe(&Process::open(pid)?.path()?)
}

/// The app that started this process to open a link.
pub fn source_app() -> Option<SourceApp> {
    // Read the foreground window first: it changes as soon as a browser opens.
    let mut foreground = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut foreground) };

    let own = unsafe { GetCurrentProcessId() };
    let parent = parent_pid(own).and_then(|pid| {
        let parent = Process::open(pid)?;
        // A parent younger than its child is an unrelated process with a reused id.
        if parent.created()? > Process::open(own)?.created()? {
            return None;
        }
        app_from_exe(&parent.path()?)
    });
    if let Some(app) = parent {
        return Some(SourceApp { app, confidence: Confidence::Exact });
    }
    let app = app_of_pid(foreground)?;
    Some(SourceApp { app, confidence: Confidence::Inferred })
}

unsafe extern "system" fn collect_pid(window: HWND, pids: LPARAM) -> i32 {
    if IsWindowVisible(window) != 0 && GetWindowTextLengthW(window) > 0 {
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        (*(pids as *mut Vec<u32>)).push(pid);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_registry_commands() {
        let parse = |s: &str| command_exe(s).map(|p| p.to_string_lossy().into_owned());
        assert_eq!(parse(r#""C:\a b\x.exe" -- "%1""#).unwrap(), r"C:\a b\x.exe");
        assert_eq!(parse(r"C:\a b\x.EXE -x").unwrap(), r"C:\a b\x.EXE");
        assert_eq!(parse(""), None);
    }

    #[test]
    fn finds_browsers_and_parent_on_a_real_system() {
        let browsers = Native.list_browsers();
        assert!(!browsers.is_empty(), "Windows always ships Edge");
        assert!(parent_pid(unsafe { GetCurrentProcessId() }).is_some());
        let _ = source_app();
    }

    /// Touches HKCU, so it only runs on CI: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn registration_round_trip() {
        register().unwrap();
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let command: String = user
            .open_subkey(format!(r"Software\Classes\{PROG_ID}\shell\open\command"))
            .unwrap()
            .get_value("")
            .unwrap();
        assert!(command.ends_with(r#"" "%1""#));
        unregister();
        assert!(user.open_subkey(CLIENT).is_err());
    }
}
