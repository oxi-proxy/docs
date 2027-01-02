# GUI Clients & Web Dashboard

You can use ClashRS through desktop, Android, and iOS apps, or manage it in a browser with the built-in or a third-party Web Dashboard. Developers embedding ClashRS into their own apps can refer to [Embedding & Mobile Integration](../development/ffi-integration.md).

## Desktop Clients

### Clash Macaron { #clash-macaron }

[Clash Macaron](https://github.com/nix18/clash-macaron) is an open-source (GPL-3.0) desktop client for Windows, macOS, and Linux with built-in ClashRS support.

- **Core Updates & Switching**: Switch in Settings between official [`oxi-proxy/clash-rs`](https://github.com/oxi-proxy/clash-rs) releases and [`nix18/clash-rs`](https://github.com/nix18/clash-rs), with verified downloads and automatic compatibility mode setup.
- **Desktop Features**: Includes a system tray, floating traffic capsule, desktop widgets, visual settings for TUN private-network and intranet DNS policies, and compatibility with Mihomo / Clash Party profiles.

### Clash Nyanpasu

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) supports ClashRS directly as a selectable core on Windows, macOS, and Linux.

### Clash Verge Rev (Compatible Fork) { #clash-verge-rev }

Upstream Clash Verge Rev does not natively support ClashRS yet. To use ClashRS with Clash Verge Rev, install the compatible fork: [`Itsusinn/clash-verge-rev`](https://github.com/Itsusinn/clash-verge-rev/releases).

When using this fork:

1. Select **ClashRS** in the core settings.
2. ClashRS restricts file access to its working directory by default (see [Safe Paths](../guides/security.md#safe-paths)). Keep your config files and referenced GeoData, subscription/rule files, and certificates inside the working directory, or allow extra directories with `SAFE_PATHS`.
3. When enabling **TUN** on Windows, every stack choice (`system`, `gvisor`, `mixed`) uses the same built-in ClashRS virtual network stack. Official Windows builds already bundle the Wintun driver component, so you normally do not need to place `wintun.dll` manually.

### clash-rs-desktop (Proof of Concept)

[clash-rs-desktop](https://github.com/oxi-proxy/clash-rs-desktop) (ChocLite for Desktop) is a ClashRS desktop client for Windows and Linux. It is currently in the **proof-of-concept (PoC)** stage and supports system proxy mode as well as TUN enhanced mode.

### Wings { #wings }

[Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`) is an open-source (AGPL-3.0) desktop and [Android](#wings-android) client with ClashRS built in, supporting Windows, macOS, and Linux.

- **Installers**: Official installers are available for Windows (MSI), macOS Apple Silicon (DMG), and Linux (DEB), alongside smaller experimental standalone builds.
- **Proxy & TUN Mode**: Supports both standard proxy mode and TUN mode; closing or reopening the window keeps an active TUN connection running in the background.
- **Everyday Use**: Adapts cleanly to different window sizes, shows real-time speed, traffic trends, and active connections, and supports proxy-group switching, latency tests, English / Simplified Chinese UI, interface scaling, and Material You / Catppuccin themes.

## Android Clients

### Wings { #wings-android }

[Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`) supports Android 7.0+ phones and tablets (alongside [Windows, macOS, and Linux](#wings)). Download architecture-specific or universal APKs (most phones use `arm64-v8a`) from [GitHub Releases](https://github.com/rust-proxy/Wings/releases).

- **VPN & Root Transparent Proxy**: Works out of the box in Android VPN mode (no root required). Rooted devices can also use the KernelSU module (`wings-tproxy.zip`) for native transparent proxying (TPROXY) with a built-in diagnostics page.
- **Mobile Features**: Includes built-in LocalSend for sharing configs over the same Wi-Fi network, adaptive portrait and landscape layouts, live traffic and connection monitoring, and Material You / Catppuccin themes.

## iOS Clients

### ChocLite { #choclite }

[ChocLite](https://apps.apple.com/app/id6467517938) is the official iOS and iPadOS client built on ClashRS (also available via [TestFlight Beta](https://testflight.apple.com/join/cLy4Ub5C)).

## Built-in & External Web Dashboard

Once `external-controller` is enabled, you can open a web management interface at `/ui/` in your browser.

### Using the Embedded Dashboard

Official release builds already include the built-in dashboard, so no extra files are needed. Add `external-controller` to your configuration:

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
```

Then open `http://127.0.0.1:9090/ui/` in your browser.

What you can do in the built-in dashboard:

- **Bilingual UI**: Switch between English and Simplified Chinese (`zh-CN`).
- **Settings**: Check the current core version, update GeoData, upgrade the core in place, and manage authorized MCP assistants.
- **DNS**: Clear the DNS cache or Fake-IP pool with one click.
- **Proxies**: Browse unified proxy cards with protocol badges, click any node to test latency, view 5-probe latency history bars, spot unreachable nodes marked **Down**, and see the active node's latency right on each group header.
- **Connections**: Click column headers to sort active connections (hovering pauses row reordering while you read).
- **AI Assistant**: Chat with Claude or any OpenAI-compatible model and let it inspect or adjust ClashRS through MCP. See [MCP & AI Assistant](../guides/mcp.md#ai-assistant-in-the-dashboard).

### Using an External Dashboard (`external-ui`) { #external-ui }

To use a third-party web panel such as Metacubexd or Yacd, set `external-ui` and optionally `external-ui-url`:

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
external-ui: ui
external-ui-url: "https://github.com/MetaCubeX/metacubexd/archive/refs/heads/gh-pages.zip"
```

- `external-ui` is resolved relative to the working directory (`-d`) and follows [Safe Paths](../guides/security.md#safe-paths) rules.
- If the folder does not exist or is empty and `external-ui-url` is set, ClashRS downloads and extracts the `.zip` or `.tgz` archive automatically (unpacking a single top-level wrapper folder when present).
- You can append optional fragments to `external-ui-url`:
    - `#force=true` — re-download even if the folder already has files.
    - `#_clash_outbound=<name>` — download the archive through a named outbound proxy.
- If the folder is missing or empty, or if the download fails, ClashRS falls back to the built-in dashboard (when available in your build).

!!! warning "Accessing the Dashboard from Other Devices"
    If you bind `external-controller` to a non-localhost address so other devices can reach it, you must set both `secret` and allowed CORS origins. See [External Controller Exposure](../guides/security.md#external-controller-security) and [REST API & Controller](../reference/api.md) for the exact rules.
