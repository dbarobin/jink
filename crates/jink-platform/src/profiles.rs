//! Discovers browser profiles from the browsers' own files (read-only).

use crate::Profile;
use jink_core::catalog::{KnownBrowser, Profiles};
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use url::Url;

/// The profiles, and whether their names had to be left out.
pub fn list(browser: &KnownBrowser) -> (Vec<Profile>, bool) {
    match browser.profiles {
        Profiles::Unsupported => Default::default(),
        Profiles::Chromium { macos, windows } => {
            data_dir(macos, windows, false).map(|d| chromium(&d)).unwrap_or_default()
        }
        Profiles::Firefox { macos, windows } => {
            (data_dir(macos, windows, true).map(|d| firefox(&d)).unwrap_or_default(), false)
        }
    }
}

fn data_dir(macos: &str, windows: &str, roaming: bool) -> Option<PathBuf> {
    if cfg!(windows) {
        let base = if roaming { dirs::config_dir() } else { dirs::data_local_dir() };
        base.map(|d| d.join(windows))
    } else {
        dirs::config_dir().map(|d| d.join(macos))
    }
}

/// Command line arguments that open `url` in `profile`.
pub fn args(kind: Profiles, profile: &str, url: &Url) -> Vec<OsString> {
    let url = OsString::from(url.as_str());
    match kind {
        Profiles::Chromium { .. } => vec![format!("--profile-directory={profile}").into(), url],
        Profiles::Firefox { .. } => vec!["-P".into(), profile.into(), url],
        Profiles::Unsupported => vec![url],
    }
}

fn chromium(dir: &Path) -> (Vec<Profile>, bool) {
    match fs::read(dir.join("Local State")) {
        Ok(state) => (chromium_named(dir, &state), false),
        // macOS keeps other apps from reading browser data. Which profile folders
        // exist is still visible, and enough to choose one.
        Err(e) if e.kind() == ErrorKind::PermissionDenied => (chromium_folders(dir), true),
        Err(_) => Default::default(),
    }
}

fn chromium_folders(dir: &Path) -> Vec<Profile> {
    std::iter::once("Default".to_string())
        .chain((1..=50).map(|n| format!("Profile {n}")))
        .filter(|id| dir.join(id).is_dir())
        .map(|id| Profile { name: id.clone(), id })
        .collect()
}

fn chromium_named(dir: &Path, state: &[u8]) -> Vec<Profile> {
    let Ok(state) = serde_json::from_slice::<serde_json::Value>(state) else { return Vec::new() };
    let Some(cache) = state["profile"]["info_cache"].as_object() else { return Vec::new() };
    let mut profiles: Vec<Profile> = cache
        .iter()
        .filter(|(id, _)| dir.join(id).is_dir())
        .map(|(id, info)| Profile {
            id: id.clone(),
            name: info["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(id).to_string(),
        })
        .collect();
    // "Default" first, then "Profile 2" before "Profile 10".
    profiles.sort_by_key(|p| (p.id != "Default", p.id.len(), p.id.clone()));
    profiles
}

fn firefox(dir: &Path) -> Vec<Profile> {
    let text = fs::read_to_string(dir.join("profiles.ini")).unwrap_or_default();
    let mut in_profile = false;
    let mut profiles = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_profile = line.starts_with("[Profile");
        } else if let Some(name) = line.strip_prefix("Name=").filter(|_| in_profile) {
            profiles.push(Profile { id: name.to_string(), name: name.to_string() });
        }
    }
    profiles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chromium_profiles_that_exist() {
        let dir = tempfile::tempdir().unwrap();
        for d in ["Default", "Profile 2", "Profile 10"] {
            fs::create_dir(dir.path().join(d)).unwrap();
        }
        let state = r#"{"profile":{"info_cache":{"Profile 10":{"name":"C"},"Default":{"name":"Me"},
            "Profile 2":{"name":""},"Profile 9":{"name":"deleted"}}}}"#;
        fs::write(dir.path().join("Local State"), state).unwrap();
        let (profiles, hidden) = chromium(dir.path());
        assert!(!hidden);
        let names: Vec<_> = profiles.into_iter().map(|p| (p.id, p.name)).collect();
        let expected = [("Default", "Me"), ("Profile 2", "Profile 2"), ("Profile 10", "C")];
        assert_eq!(names, expected.map(|(a, b)| (a.to_string(), b.to_string())));
    }

    #[cfg(unix)]
    #[test]
    fn falls_back_to_folders_when_names_are_protected() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("Default")).unwrap();
        fs::create_dir(dir.path().join("Profile 3")).unwrap();
        let state = dir.path().join("Local State");
        fs::write(&state, "{}").unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o000)).unwrap();
        let (profiles, hidden) = chromium(dir.path());
        assert!(hidden);
        assert_eq!(profiles.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["Default", "Profile 3"]);
    }

    #[test]
    fn reads_firefox_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let ini = "[Install1]\nDefault=x\n\n[Profile1]\r\nName=work\nPath=a\n[Profile0]\nName=default-release\n[General]\nName=no\n";
        fs::write(dir.path().join("profiles.ini"), ini).unwrap();
        let ids: Vec<_> = firefox(dir.path()).into_iter().map(|p| p.id).collect();
        assert_eq!(ids, ["work", "default-release"]);
        assert!(firefox(Path::new("/nonexistent")).is_empty());
    }

    #[test]
    fn profile_and_url_stay_separate_arguments() {
        let url = Url::parse("https://a.com/?q=--incognito&b=\"x y\"").unwrap();
        let kind = Profiles::Chromium { macos: "", windows: "" };
        let args = args(kind, "Profile 1", &url);
        assert_eq!(args.len(), 2);
        assert_eq!(args[0], "--profile-directory=Profile 1");
        assert!(args[1].to_str().unwrap().starts_with("https://a.com/"));
    }
}
