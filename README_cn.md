<div align="center">

<img src="assets/logo/jink.svg" width="112" alt="">

# Jink

**每个链接，都认得路。**

[官网](https://2040.ai/jink/zh) · [下载](#安装) · [赞助](https://github.com/sponsors/dbarobin) · [捐赠](https://ko-fi.com/robinwen) · [English](README.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/rules-zh-dark.png">
  <img src="assets/screenshots/rules-zh-light.png" width="820" alt="Jink 主窗口：在 Slack 中点击的 GitHub 链接命中「工作仓库」规则，前往 Chrome 的工作 Profile">
</picture>

</div>

工作账号登录在 Chrome，私人账号在 Safari，还有个内部系统只能用 Edge 打开。可你点击的每个链接，系统都只会丢给同一个浏览器。

把 Jink 设为默认浏览器，它就会把每个链接转交给对的那一个。规则由你定：按网站、按地址，或按链接来自哪个应用。Jink 免费开源，支持 macOS 和 Windows。

## 能用来做什么

| 你想要 | 规则这样写 |
|---|---|
| 工作仓库在工作 Profile 里打开 | 域名 `*.github.com` → Chrome，Profile「工作」 |
| 飞书里的链接和私人浏览分开 | 来源应用「飞书」→ Edge |
| 视频会议用摄像头正常的那个浏览器 | URL 包含 `zoom.us/j/` → Chrome |
| 只处理从 Slack 点开的 PR | URL 包含 `/pull/` **且** 来源应用 Slack → Arc |
| 其他链接照旧 | 不用设置，自动去兜底浏览器 |

规则自上而下执行，首条命中生效，拖拽即可调整顺序。想知道某个链接会去哪，把它粘贴到窗口顶部，对应的路线就会亮起来。

此外还有：

- **浏览器 Profile**：支持 Chrome、Edge、Brave、Vivaldi、Chromium 和 Firefox
- **轻量**：平时待在菜单栏或系统托盘，关闭窗口就释放界面占用的内存
- **隐私**：没有账号，没有追踪，应用本身不发起任何网络请求，你的链接只留在自己的电脑上
- **备份**：全部规则可导出为一个文件；支持明亮与黑暗外观、简体中文与 English

## 安装

| 系统 | 从[最新版本](https://github.com/dbarobin/jink/releases/latest)下载 |
|---|---|
| macOS 12 及以上，Apple 芯片 | `Jink_x.y.z_aarch64.dmg` |
| macOS 12 及以上，Intel | `Jink_x.y.z_x64.dmg` |
| Windows 10 / 11，64 位 | `Jink_x.y.z_x64-setup.exe` |

macOS 也可以用 Homebrew 安装：

```sh
brew tap dbarobin/jink https://github.com/dbarobin/jink
brew install --cask dbarobin/jink/jink
```

### 首次使用

1. **打开 Jink。** 安装包还没有使用付费的开发者证书签名，系统可能会拦截一次：
   - macOS：打开「系统设置 → 隐私与安全性」，点击**仍要打开**。
   - Windows：点击**更多信息**，再点击**仍要运行**。
2. **点击「设为默认」**，并在系统弹窗中确认。你原来用的浏览器会成为兜底浏览器，所以此时一切照旧。
3. **添加第一条规则。**

## 匹配方式

| 条件 | 示例 | 匹配范围 |
|---|---|---|
| 域名 | `github.com` | 只匹配该域名，不含 `gist.github.com` |
| 域名及子域名 | `*.github.com` | `github.com`、`gist.github.com` 等，不含 `notgithub.com` |
| URL 包含 | `/pull/` | 地址中含有这段文字，不区分大小写 |
| URL 匹配正则 | `^https://.*/issues/\d+` | [Rust regex 语法](https://docs.rs/regex/latest/regex/#syntax)，不支持环视 |
| 来源应用 | Slack | 从该应用点开的链接 |

一条规则可以要求满足全部条件，也可以只满足任一条件。如果规则指定的浏览器已被卸载，链接会改用兜底浏览器打开。

## 使用须知

- **来源应用**：链接来自哪里由系统告诉 Jink。有些应用会经系统进程中转，这时只能根据前台窗口推测，或者无法识别。来源未知时，「来源应用」条件不会命中。
- **Profile 名称**：新版 macOS 不允许读取部分浏览器的 Profile 名称，此时会显示 `Profile 1` 这样的文件夹名。在对应 Profile 中打开 `chrome://version` 可以查到它的文件夹。
- **Safari、Arc 和 Opera** 没有提供从外部指定 Profile 的方法。
- **Windows `.msi`**：发布页也提供，但卸载后注册表里会留下 Jink 的浏览器注册项；`setup.exe` 会自动清理。

## 参与贡献

遇到问题，或缺少你用的应用、浏览器？欢迎[提交 issue](https://github.com/dbarobin/jink/issues)。想自己构建，请看 [CONTRIBUTING_cn.md](CONTRIBUTING_cn.md)。Jink 使用 Rust 和 Tauri 编写，界面为 React。

## 支持

如果 Jink 帮你省去了复制粘贴链接的麻烦，欢迎[在 GitHub 上赞助我](https://github.com/sponsors/dbarobin)，或[在 Ko-fi 请我喝杯咖啡](https://ko-fi.com/robinwen)。

## 许可证

[MIT](LICENSE)
