# 图形客户端与 Web 面板

ClashRS 既可以配合桌面图形客户端与基于 [`clash-ffi`](../development/ffi-integration.md) 的移动应用使用，也可以通过内置或外置 Web 面板在浏览器中进行可视化管理。

## 桌面端客户端

### Clash Macaron { #clash-macaron }

[Clash Macaron](https://github.com/nix18/clash-macaron) 是一款开源（GPL-3.0）的纯 Rust 桌面客户端，支持 Windows、macOS 与 Linux，并内置 ClashRS 内核支持。

- 支持在设置中切换官方 [`oxi-proxy/clash-rs`](https://github.com/oxi-proxy/clash-rs) 与追踪分支 [`nix18/clash-rs`](https://github.com/nix18/clash-rs) 发布源，提供 SHA-256 校验的内核更新及自动 `--compatibility` 运行时配置适配。
- 提供原生系统托盘、悬浮流量胶囊、桌面小组件、可视化 TUN 私网网段与内网 DNS 策略配置，并兼容现有 Mihomo / Clash Party 配置文件。

### Clash Nyanpasu

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) 在 Windows、macOS 与 Linux 上均直接支持切换使用 ClashRS 内核。

### Clash Verge Rev（兼容适配分支） { #clash-verge-rev }

上游 Clash Verge Rev 尚未原生支持 ClashRS 内核；如需在 Clash Verge Rev 中使用 ClashRS，请使用包含 ClashRS 兼容修改的分支版本：[`Itsusinn/clash-verge-rev`](https://github.com/Itsusinn/clash-verge-rev/releases)。

使用该适配分支时请注意：

1. 在内核设置中选择 **ClashRS** 内核。
2. 请将配置文件及所有引用的外部文件（GeoData、Provider、证书等）放在工作目录内（或通过 `SAFE_PATHS` 放行额外根目录），因为 ClashRS 默认启用 [安全路径约束](../guides/security.md#safe-paths)。
3. 在 Windows 上开启 **TUN** 时，无论界面中选择哪种协议栈选项（`system`、`gvisor`、`mixed`），ClashRS 均统一使用内置 Rust 网络协议栈；Windows MSVC 构建会自动内嵌 Wintun（其他 Windows 构建需提供 `wintun.dll`）。

### clash-rs-desktop（概念验证）

[clash-rs-desktop](https://github.com/oxi-proxy/clash-rs-desktop)（ChocLite 桌面版）是一个面向 Windows 与 Linux 的 ClashRS 桌面客户端，目前处于**概念验证（PoC）阶段**，支持系统代理模式与基于后台服务的 TUN 增强模式。

### Wings { #wings }

[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`）是一款开源（AGPL-3.0）的 Kotlin Multiplatform 客户端，内置 ClashRS 内核，支持 Windows、macOS 与 Linux（同时支持 [Android](#wings-android)）。

- 提供正式安装包（Windows x64 MSI、macOS Apple Silicon DMG、Linux x64 DEB）以及实验性免 JVM 的 Kotlin/Native 构建。
- 支持普通代理与基于后台服务的 TUN 模式（Windows `WingsTun`、macOS `launchd`、Linux `systemd`），关闭或重启界面时可保持 TUN 会话不中断。
- 提供自适应窗口布局、实时网速与流量趋势、活跃连接详情、代理组切换与测速、中英双语界面、界面缩放以及 Material You / Catppuccin 主题。

## Android 客户端

### Wings { #wings-android }

[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`）支持 Android 7.0 及以上手机与平板（同时支持 [Windows、macOS 与 Linux](#wings)），在 [GitHub Releases](https://github.com/rust-proxy/Wings/releases) 提供 `arm64-v8a`、`armeabi-v7a`、`x86_64` 分包与通用 APK。

- 支持 Android VPN `fd://` TUN 模式以及基于 KernelSU 模块（`wings-tproxy.zip`）的原生 TPROXY（含诊断 WebUI）。
- 内置 LocalSend 同 Wi-Fi 配置互传，提供自适应横竖屏布局、实时流量与连接监控以及 Material You / Catppuccin 主题。

## iOS 客户端

### ChocLite { #choclite }

[ChocLite](https://apps.apple.com/app/id6467517938) 是基于 ClashRS 构建的官方 iOS 与 iPadOS 客户端（[TestFlight 测试版](https://testflight.apple.com/join/cLy4Ub5C)）。

## 内置与外置 Web 面板

配置 `external-controller` 后，即可通过 `/ui/` 路径访问 Web 管理界面。

### 使用内置面板

默认发布版启用了 `dashboard` 编译特性，无需额外下载前端资源：

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
```

启动后在浏览器访问 `http://127.0.0.1:9090/ui/` 即可。

内置面板主要功能：

- **双语界面**：支持在英文与简体中文（`zh-CN`）之间切换。
- **设置**：展示内核版本与短 Git 提交 SHA，提供 **更新 GeoData**（`POST /configs/geo`）、**内核升级**（`POST /upgrade`）与 **MCP** 已授权智能体管理。
- **DNS**：支持一键**清空 DNS 缓存**与**清空 Fake-IP 池**。
- **代理**：统一风格的节点卡片，带协议徽章、可点击的单节点延迟测试、最近 5 次测速柱状历史、失败时置灰显示 **Down** 状态，以及代理组标题延迟与当前选中成员同步。
- **连接**：支持点击表头排序（鼠标悬停时冻结行顺序便于查看）。
- **AI 助手**：可接入 Claude 或任意 OpenAI 兼容模型，并通过 MCP 操作内核。详见 [MCP 与 AI 助手](../guides/mcp.md#ai-assistant-in-the-dashboard)。

### 使用外置面板（`external-ui`） { #external-ui }

如需使用第三方前端面板（如 Metacubexd、Yacd 等），可配置 `external-ui` 与可选的 `external-ui-url`：

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
external-ui: ui
external-ui-url: "https://github.com/MetaCubeX/metacubexd/archive/refs/heads/gh-pages.zip"
```

- `external-ui` 相对于工作目录（`-d`）解析，并受安全路径检查约束。
- 当目录不存在或为空且配置了 `external-ui-url` 时，ClashRS 会自动下载并解压（支持 `.zip` 与 `.tgz`）。解压 `.tgz` 压缩包时，会自动剥离单一顶层公共目录（如 `dist/` 或 `./dist/`，即使该目录本身拥有独立 tar 条目）。
- `external-ui-url` 支持以下 URL 片段参数：
  - `#force=true`：即使目录非空也强制重新下载。
  - `#_clash_outbound=<name>`：通过指定出站代理下载面板压缩包。
- 若目录缺失/为空且未下载成功，在启用 `dashboard` 特性时会自动回退到内置面板。

!!! warning "对外暴露控制端口的安全要求"
    将 `external-controller` 绑定到非回环地址时必须同时配置 `secret` 与显式 CORS 来源，完整启动校验与来源策略请参阅 [外部控制器暴露边界](../guides/security.md#external-controller-security) 与 [REST API 与外部控制](../reference/api.md)。
