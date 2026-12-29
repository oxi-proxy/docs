# GUI Clients & Web Dashboard

ClashRS can be driven by desktop GUI launchers, mobile apps built on [`clash-ffi`](../development/ffi-integration.md), or a browser-based Web Dashboard via its REST controller.

## Desktop Clients

### Clash Macaron { #clash-macaron }

[Clash Macaron](https://github.com/nix18/clash-macaron) is an open-source (GPL-3.0) pure-Rust desktop client for Windows, macOS, and Linux with built-in ClashRS support.

- Supports switching between official [`oxi-proxy/clash-rs`](https://github.com/oxi-proxy/clash-rs) releases and the tracking fork [`nix18/clash-rs`](https://github.com/nix18/clash-rs) in Settings, with SHA-256 verified core updates and automatic `--compatibility` runtime adaptation.
- Provides native system tray, floating traffic capsule, desktop widgets, visual TUN private-CIDR / intranet DNS policy configuration, and Mihomo / Clash Party profile compatibility.

### Clash Nyanpasu

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) supports ClashRS directly as a selectable proxy core on Windows, macOS, and Linux.

### Clash Verge Rev (Compatible Fork) { #clash-verge-rev }

Upstream Clash Verge Rev does not natively support ClashRS yet. To use ClashRS with Clash Verge Rev, download the fork that includes ClashRS compatibility patches: [`Itsusinn/clash-verge-rev`](https://github.com/Itsusinn/clash-verge-rev/releases).

When using this fork:

1. Select **ClashRS** as the core in core settings.
2. Keep configuration files and all referenced assets (GeoData, providers, certificates) inside the working directory (or list extra roots in `SAFE_PATHS`), because ClashRS enforces [Safe Paths](../guides/security.md#safe-paths) by default.
3. When enabling **TUN** on Windows, all stack choices (`system`, `gvisor`, `mixed`) use the same native ClashRS Rust network stack, and Windows MSVC builds embed Wintun automatically (other Windows builds load `wintun.dll`).

### clash-rs-desktop (Proof of Concept)

[clash-rs-desktop](https://github.com/oxi-proxy/clash-rs-desktop) (ChocLite for Desktop) is a desktop client for ClashRS targeting Windows and Linux. It is currently in the **proof-of-concept (PoC)** stage, supporting system proxy mode and a service-backed TUN enhanced mode.

### Wings { #wings }

[Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`) is an open-source (AGPL-3.0) Kotlin Multiplatform client with a bundled ClashRS core for Windows, macOS, and Linux (as well as [Android](#wings-android)).

- Provides official installers (Windows x64 MSI, macOS Apple Silicon DMG, Linux x64 DEB) and experimental JVM-free Kotlin/Native bundles.
- Supports regular proxy mode and service-backed TUN mode (`WingsTun` on Windows, `launchd` on macOS, `systemd` on Linux) that keeps sessions running across UI restarts.
- Includes adaptive window layouts, live speed and traffic trends, active connection inspection, proxy group selection and latency testing, bilingual UI (English / Simplified Chinese), UI scaling, and Material You / Catppuccin themes.

## Android Clients

### Wings { #wings-android }

[Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`) supports Android 7.0+ phones and tablets (alongside [Windows, macOS, and Linux](#wings)), distributing `arm64-v8a`, `armeabi-v7a`, `x86_64`, and universal APKs on [GitHub Releases](https://github.com/rust-proxy/Wings/releases).

- Supports Android VPN `fd://` TUN mode and a KernelSU module (`wings-tproxy.zip`) for native TPROXY with a diagnostics WebUI.
- Includes built-in LocalSend for over-Wi-Fi profile transfer, adaptive portrait/landscape layouts, live traffic and connection monitoring, and Material You / Catppuccin themes.

## iOS Clients

### ChocLite { #choclite }

[ChocLite](https://apps.apple.com/app/id6467517938) is the official iOS and iPadOS client built on ClashRS ([TestFlight Beta](https://testflight.apple.com/join/cLy4Ub5C)).

## Built-in & External Web Dashboard

ClashRS exposes a web UI at `/ui/` whenever `external-controller` is configured.

### Using the Embedded Dashboard

Default release builds compile with the `dashboard` feature enabled. Simply enable `external-controller`:

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
```

Then open `http://127.0.0.1:9090/ui/` in a browser.

Key capabilities of the embedded dashboard:

- **Bilingual UI**: Switch between English and Simplified Chinese (`zh-CN`).
- **Settings**: Displays the core version and short Git commit SHA, with **Update GeoData** (`POST /configs/geo`), **Core Upgrade** (`POST /upgrade`), and **MCP** authorized agent management.
- **DNS**: One-click **flush DNS cache** and **flush Fake-IP pool**.
- **Proxies**: Unified proxy cards with protocol badges, clickable per-proxy latency tests, 5-probe latency history bars, dimmed **Down** indicator on failed checks, and group header latency synced with the active member.
- **Connections**: Clickable sortable columns (hovering freezes row order).
- **AI Assistant**: Chats with Claude or any OpenAI-compatible model and acts on the core through MCP. See [MCP & AI Assistant](../guides/mcp.md#ai-assistant-in-the-dashboard).

### Using an External Dashboard (`external-ui`) { #external-ui }

To serve a custom dashboard (such as Yacd or Metacubexd), configure `external-ui` and optionally `external-ui-url`:

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
external-ui: ui
external-ui-url: "https://github.com/MetaCubeX/metacubexd/archive/refs/heads/gh-pages.zip"
```

- `external-ui` is resolved relative to the working directory (`-d`) and checked against `SafePaths`.
- If the directory does not exist or is empty and `external-ui-url` is set, ClashRS downloads and extracts the archive (`.zip` or `.tgz`). For `.tgz` archives, extraction automatically strips a single common top-level directory (such as `dist/` or `./dist/`, even when it has its own tar entry).
- URL fragment modifiers supported on `external-ui-url`:
  - `#force=true` — force re-download even if the directory is non-empty.
  - `#_clash_outbound=<name>` — download the archive through the named outbound proxy.
- If `external-ui` is missing or empty and no download succeeds, ClashRS falls back to the embedded dashboard (when compiled with `dashboard`).

!!! warning "Exposing the Controller Beyond Localhost"
    Non-loopback `external-controller` bindings require both `secret` and explicit CORS origins—see [External Controller Exposure](../guides/security.md#external-controller-security) and [REST API & Controller](../reference/api.md) for the full startup and origin rules.
