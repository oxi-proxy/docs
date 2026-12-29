# 图形客户端与 Web 面板

ClashRS 既可以通过桌面端、Android 与 iOS 客户端使用，也可以在浏览器中打开内置或第三方 Web 面板进行管理。如果你需要将 ClashRS 嵌入自研应用，请参阅 [FFI 与移动端集成](../development/ffi-integration.md)。

## 桌面端客户端

### Clash Macaron { #clash-macaron }

[Clash Macaron](https://github.com/nix18/clash-macaron) 是一款开源（GPL-3.0）桌面客户端，支持 Windows、macOS 与 Linux，内置 ClashRS 支持。

- **内核更新与切换**：可在设置中切换官方 [`oxi-proxy/clash-rs`](https://github.com/oxi-proxy/clash-rs) 与 [`nix18/clash-rs`](https://github.com/nix18/clash-rs) 发布源，更新时自动校验文件完整性，并自动开启兼容模式。
- **桌面体验**：提供系统托盘、悬浮流量窗口、桌面小组件，可在界面中直接设置 TUN 局域网与内网 DNS 策略，并兼容 Mihomo / Clash Party 配置文件。

### Clash Nyanpasu

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) 在 Windows、macOS 与 Linux 上均原生支持切换使用 ClashRS 内核。

### Clash Verge Rev（兼容适配分支） { #clash-verge-rev }

上游 Clash Verge Rev 尚未原生支持 ClashRS。如需在 Clash Verge Rev 中使用 ClashRS，请下载包含兼容补丁的适配分支：[`Itsusinn/clash-verge-rev`](https://github.com/Itsusinn/clash-verge-rev/releases)。

使用该适配分支时请注意：

1. 在内核设置中选择 **ClashRS** 内核。
2. ClashRS 默认仅允许读取工作目录内的文件（见 [安全路径约束](../guides/security.md#safe-paths)）。请将配置文件及引用的 GeoData、订阅/规则文件和证书放在工作目录内，或通过 `SAFE_PATHS` 允许额外目录。
3. 在 Windows 上开启 **TUN** 时，界面中的各协议栈选项（`system`、`gvisor`、`mixed`）效果相同，均使用 ClashRS 内置的虚拟网卡协议栈。官方 Windows 发布版已自带 Wintun 驱动组件，通常无需手动放置 `wintun.dll`。

### clash-rs-desktop（概念验证）

[clash-rs-desktop](https://github.com/oxi-proxy/clash-rs-desktop)（ChocLite 桌面版）是面向 Windows 与 Linux 的 ClashRS 桌面客户端，目前处于**概念验证（PoC）阶段**，支持系统代理模式与 TUN 增强模式。

### Wings { #wings }

[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`）是一款开源（AGPL-3.0）的桌面与 [Android](#wings-android) 客户端，内置 ClashRS 内核，支持 Windows、macOS 与 Linux。

- **安装方式**：提供 Windows（MSI）、macOS Apple Silicon（DMG）与 Linux（DEB）正式安装包，另提供体积更小的实验性轻量独立版。
- **代理与 TUN 模式**：支持普通代理与 TUN 模式，关闭或重新打开窗口时，已开启的 TUN 连接仍会在后台保持运行。
- **日常使用**：界面自适应不同窗口大小，支持查看实时网速、流量趋势与活跃连接，支持代理组切换与测速、中英双语、界面缩放以及 Material You / Catppuccin 主题。

## Android 客户端

### Wings { #wings-android }

[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`）支持 Android 7.0 及以上手机与平板（同时支持 [Windows、macOS 与 Linux](#wings)），可在 [GitHub Releases](https://github.com/rust-proxy/Wings/releases) 下载对应架构安装包或通用 APK（多数手机推荐 `arm64-v8a`）。

- **VPN 与 Root 透明代理**：默认支持 Android 系统 VPN 模式（无需 root）；已获取 root 权限的设备也可安装 KernelSU 模块（`wings-tproxy.zip`）启用原生透明代理（TPROXY），并在模块页面中查看诊断信息。
- **移动特性**：内置 LocalSend，连上同一 Wi-Fi 即可在设备间快捷互传配置；界面自适应手机与平板横竖屏，支持实时流量与连接监控及 Material You / Catppuccin 主题。

## iOS 客户端

### ChocLite { #choclite }

[ChocLite](https://apps.apple.com/app/id6467517938) 是基于 ClashRS 构建的官方 iOS 与 iPadOS 客户端（亦提供 [TestFlight 测试版](https://testflight.apple.com/join/cLy4Ub5C)）。

## 内置与外置 Web 面板

开启 `external-controller` 后，即可在浏览器中通过 `/ui/` 访问 Web 管理面板。

### 使用内置面板

官方默认发布版已自带 Web 面板，无需额外下载前端文件。只需在配置中开启 `external-controller`：

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
```

启动后在浏览器打开 `http://127.0.0.1:9090/ui/` 即可使用。

内置面板常用功能：

- **双语界面**：支持在英文与简体中文（`zh-CN`）之间切换。
- **设置**：查看当前内核版本，支持一键更新 GeoData、在线升级内核，以及管理已授权的 MCP 助手。
- **DNS**：一键清空 DNS 缓存与 Fake-IP 池。
- **代理**：统一风格的节点卡片，带协议标识、点击测速、最近 5 次测速趋势条和失败置灰（**Down**）提示，代理组标题会同步显示当前选中节点的延迟。
- **连接**：点击表头即可排序，鼠标悬停时暂停刷新排序，方便查看。
- **AI 助手**：接入 Claude 或任意 OpenAI 兼容模型，通过 MCP 查看或操作 ClashRS。详见 [MCP 与 AI 助手](../guides/mcp.md#ai-assistant-in-the-dashboard)。

### 使用外置面板（`external-ui`） { #external-ui }

如需使用 Metacubexd、Yacd 等第三方前端面板，可配置 `external-ui` 与可选的 `external-ui-url`：

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
external-ui: ui
external-ui-url: "https://github.com/MetaCubeX/metacubexd/archive/refs/heads/gh-pages.zip"
```

- `external-ui` 相对于工作目录（`-d`）解析，并遵守 [安全路径](../guides/security.md#safe-paths) 规则。
- 若目录不存在或为空且填写了 `external-ui-url`，ClashRS 会自动下载并解压 `.zip` 或 `.tgz` 压缩包（常见单层顶层目录会自动展开到目标目录）。
- 可在 `external-ui-url` 末尾附加以下参数：
    - `#force=true`：即使目录已有文件，也强制重新下载。
    - `#_clash_outbound=<name>`：通过指定的出站代理下载面板压缩包。
- 若目录缺失、为空或下载失败，会自动回退到内置面板（前提是当前版本包含内置面板）。

!!! warning "从其他设备访问控制面板"
    如果将 `external-controller` 绑定到非本机地址以供其他设备访问，必须同时配置 `secret` 与允许访问的来源（CORS）。具体要求请参阅 [外部控制器暴露边界](../guides/security.md#external-controller-security) 与 [REST API 与外部控制](../reference/api.md)。
