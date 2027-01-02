<div align="center">

<img src="assets/logo/jink.svg" width="112" alt="">

# Jink

**Every link knows its way.**

[Website](https://2040.ai/jink) · [Download](#install) · [Sponsor](https://github.com/sponsors/dbarobin) · [Donate](https://ko-fi.com/robinwen) · [简体中文](README_cn.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/rules-en-dark.png">
  <img src="assets/screenshots/rules-en-light.png" width="820" alt="Jink's window: a GitHub link clicked in Slack follows the rule “Work repos” to the Work profile in Chrome">
</picture>

</div>

Your work account is signed in to Chrome, your own to Safari, and that one internal tool only runs in Edge. The system still sends every link you click to a single browser.

Jink becomes your default browser and passes each link on to the right one. You decide with rules, by website, address or the app you clicked in. It is free, open source, and runs on macOS and Windows.

## What you can do with it

| You want | The rule |
|---|---|
| Work repositories in your work profile | Domain `*.github.com` → Chrome, profile *Work* |
| Links from Slack kept apart from your own browsing | Clicked in app *Slack* → Edge |
| Video calls in the browser where the camera works | URL contains `zoom.us/j/` → Chrome |
| Only pull requests, only from Slack | URL contains `/pull/` **and** clicked in *Slack* → Arc |
| Everything else as before | Nothing to do: it goes to your fallback browser |

Rules run from top to bottom and the first match wins. Drag them to change the order. To see what a link would do, paste it at the top of the window and its route lights up.

Jink also has:

- **Profiles** for Chrome, Edge, Brave, Vivaldi, Chromium and Firefox
- **A small footprint**: it waits in the menu bar or system tray, and closing the window frees the memory it used
- **Privacy**: no account, no tracking, and the app makes no network requests. Your links stay on your computer
- **Backups** of your rules in one file, light and dark appearance, English and 简体中文

## Install

| System | Download from the [latest release](https://github.com/dbarobin/jink/releases/latest) |
|---|---|
| macOS 12 or later, Apple silicon | `Jink_x.y.z_aarch64.dmg` |
| macOS 12 or later, Intel | `Jink_x.y.z_x64.dmg` |
| Windows 10 or 11, 64-bit | `Jink_x.y.z_x64-setup.exe` |

Or with Homebrew on macOS:

```sh
brew tap dbarobin/jink https://github.com/dbarobin/jink
brew install --cask dbarobin/jink/jink
```

### First launch

1. **Open Jink.** The installers are not yet signed with a paid developer certificate, so your system may stop you once:
   - macOS: open System Settings → Privacy & Security and choose **Open Anyway**.
   - Windows: choose **More info**, then **Run anyway**.
2. **Choose "Set as default"** and confirm in the system's own dialog. The browser you used until now becomes the fallback, so nothing changes yet.
3. **Add your first rule.**

## How rules match

| Condition | Example | Matches |
|---|---|---|
| Domain | `github.com` | That domain only, not `gist.github.com` |
| Domain with subdomains | `*.github.com` | `github.com`, `gist.github.com` and so on, but not `notgithub.com` |
| URL contains | `/pull/` | Any address with that text; upper and lower case are the same |
| URL matches regex | `^https://.*/issues/\d+` | [Rust regex syntax](https://docs.rs/regex/latest/regex/#syntax), without look-around |
| Clicked in app | Slack | Links from that app |

A rule can ask for all of its conditions or any of them. If its browser is no longer installed, the link opens in the fallback browser instead.

## Good to know

- **Source app.** The system tells Jink where a link was clicked. Some apps pass links through a system process, and then Jink may have to guess from the front window or may not know. A "clicked in" condition does not match an unknown app.
- **Profile names.** Recent macOS versions keep the profile names of some browsers private. Jink then shows folder names such as `Profile 1`; open `chrome://version` in a profile to see its folder.
- **Safari, Arc and Opera** offer no way to open a link in a chosen profile.
- **Windows `.msi`.** The release has one too, but removing it leaves Jink's browser entry in the registry. The `setup.exe` cleans up after itself.

## Contributing

Found a bug or missing an app or browser? [Open an issue](https://github.com/dbarobin/jink/issues). To build Jink yourself, see [CONTRIBUTING.md](CONTRIBUTING.md). It is written in Rust with Tauri, and React for the window.

## Support

If Jink saves you some copying and pasting, you can [sponsor me on GitHub](https://github.com/sponsors/dbarobin) or [buy me a coffee on Ko-fi](https://ko-fi.com/robinwen).

## License

[MIT](LICENSE)
