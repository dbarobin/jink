# 参与开发 Jink

[English](CONTRIBUTING.md)

需要 Node.js 22+、[rustup](https://rustup.rs/zh-CN/)（会自动安装 `rust-toolchain.toml` 指定的 Rust 版本）和 [Tauri 的系统依赖](https://v2.tauri.app/start/prerequisites/)。

```sh
npm install
npm run dev                       # 只在浏览器里运行界面，使用模拟后端
npx tauri dev                     # 运行应用
cargo test --workspace            # 路由引擎与平台层测试
npx tauri build --bundles app     # macOS 应用包，接收链接需要它
```

提交 PR 前，请先运行 CI 会执行的检查：

```sh
npm run build && npm run test:scripts
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

macOS 只把链接交给 `.app`，因此 `tauri dev` 收不到链接。不改默认浏览器也能测试：

```sh
open --env JINK_TRACE=1 --stderr trace.log -a "$PWD/target/release/bundle/macos/Jink.app" https://github.com
```

## 架构

| 路径 | 内容 |
|---|---|
| `crates/jink-core` | 路由引擎、配置模型与存储，无系统依赖 |
| `crates/jink-platform` | macOS 与 Windows 系统集成 |
| `src-tauri` | 托盘、窗口与命令 |
| `src` | React 界面 |

```text
macOS：   点击 → Apple Event → 常驻应用（未运行则由系统拉起）→ 内存中的路由器 → 浏览器
Windows： 点击 → jink.exe "<url>" → 读取配置 → 路由 → 浏览器 → 退出
```

- 目标浏览器不可用时，依次改用兜底浏览器、任一已安装的浏览器。
- Windows 上每次点击都由独立进程完成分流，不依赖常驻程序。
- 配置以 JSON 原子写入，并保留一份备份。

## 发布

```sh
npm run version:set 0.2.0 && cargo check
git commit -am "Release 0.2.0" && git tag v0.2.0
git push origin main v0.2.0
```

推送 `v*` tag 后会自动构建 macOS 与 Windows 安装包，创建附带 `SHA256SUMS.txt` 的 GitHub Release，并把新版本号和校验和提交到 `Casks/jink.rb`。需要手动重做最后一步时，运行 `scripts/update-cask.sh 0.2.0`。

### 官网下载（Cloudflare R2）

随后工作流会把安装包复制到 R2 存储桶 `jink-downloads`，由 [2040.ai/jink](https://2040.ai/jink/zh) 提供下载，并删除桶内的旧版本。这需要仓库 Secrets `R2_ACCOUNT_ID`、`R2_ACCESS_KEY_ID` 和 `R2_SECRET_ACCESS_KEY`，令牌权限选 Object Read & Write，并只授权该存储桶。未设置时跳过此步，官网改为跳转到 GitHub。

手动上传时，把 `.env.r2.example` 复制为 `.env.r2` 并填写，然后运行：

```sh
npm run upload:r2 -- --dry-run    # 预览将发生的变化
npm run upload:r2
```

### Apple 签名

如需 Apple 签名与公证，请设置以下仓库 Secrets：`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`。
