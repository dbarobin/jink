# Developing Jink

[简体中文](CONTRIBUTING_cn.md)

You need Node.js 22+, [rustup](https://rustup.rs), which installs the Rust version in `rust-toolchain.toml` by itself, and [Tauri's prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
npm run dev                       # the UI only, in a browser, with a mock backend
npx tauri dev                     # the app
cargo test --workspace            # routing engine and platform tests
npx tauri build --bundles app     # a macOS bundle, needed to receive links
```

Before you open a pull request, run what CI runs:

```sh
npm run build && npm run test:scripts
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

On macOS, `tauri dev` cannot receive links because the system only sends them to an `.app`. To test without changing your default browser:

```sh
open --env JINK_TRACE=1 --stderr trace.log -a "$PWD/target/release/bundle/macos/Jink.app" https://github.com
```

## Architecture

| Path | Contents |
|---|---|
| `crates/jink-core` | Routing engine, configuration model and storage; no OS calls |
| `crates/jink-platform` | macOS and Windows integration |
| `src-tauri` | Tray, window and commands |
| `src` | React UI |

```text
macOS:    click → Apple Event → resident app (started if needed) → in-memory router → browser
Windows:  click → jink.exe "<url>" → read configuration → route → browser → exit
```

- If the chosen browser is missing, Jink uses the fallback, then any installed browser.
- On Windows every click is routed by its own short-lived process, without the resident app.
- Configuration is JSON, written atomically with one backup.

## Releasing

```sh
npm run version:set 0.2.0 && cargo check
git commit -am "Release 0.2.0" && git tag v0.2.0
git push origin main v0.2.0
```

Pushing a `v*` tag builds the macOS and Windows installers, creates a GitHub Release with `SHA256SUMS.txt`, and commits the new version and checksums to `Casks/jink.rb`. To redo the last step by hand, run `scripts/update-cask.sh 0.2.0`.

### Downloads on the website (Cloudflare R2)

The workflow then copies the installers to the R2 bucket `jink-downloads`, which [2040.ai/jink](https://2040.ai/jink) serves, and deletes older versions from it. This needs the repository secrets `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY`, from a token with "Object Read & Write" for that bucket. Without them the step is skipped and the website links to GitHub.

To do it by hand, copy `.env.r2.example` to `.env.r2`, fill it in, and run:

```sh
npm run upload:r2 -- --dry-run    # shows what would change
npm run upload:r2
```

### Apple signing

For Apple signing and notarization, set these repository secrets: `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`.
