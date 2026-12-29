---
hide:
  - toc
  - navigation
---

# Welcome to ClashRS User Manual

**ClashRS** is a high-performance, rule-based network proxy core written in Rust. It lets you route TCP and UDP traffic flexibly across multiple proxy protocols, built-in anti-spoofing DNS, transparent proxying / TUN devices, and dynamic remote providers.

!!! info "Documentation Baseline"
    This manual reflects **ClashRS v0.12.2** (`oxi-proxy/clash-rs`), including Mihomo compatibility mode, default safe path enforcement, MCP & AI assistant support, multi-protocol listeners, and all currently supported inbound and outbound protocols.

## Key Features

- **Flexible Traffic Routing**: 19 rule types including domain, regex, GeoIP, GeoSite, `IP-ASN`, CIDR, port range, process name/path, inbound type/user, logical combinators (`AND`/`OR`/`NOT`), and rule sets (`yaml`, `text`, `mrs`).
- **Built-in Anti-Spoofing DNS**: Supports UDP, TCP, DoT, DoH, and DHCP upstreams, local UDP/TCP/DoT/DoH/DoH3 listeners, Fake-IP mode, fallback filtering, per-domain policies, EDNS Client Subnet, and rule-aware upstream routing.
- **Rich Inbound Modes**: HTTP, SOCKS5, Mixed, Shadowsocks (including SS2022 multi-user), AnyTLS, Hysteria2, Tunnel port forwarding, Linux/Android TProxy, Linux Redir, and cross-platform TUN.
- **16 Built-in Outbound Protocols + WebAssembly Plugins**: Direct, Reject, Shadowsocks / SS2022 (with obfs / v2ray-plugin / ShadowTLS), SOCKS5, AnyTLS, Trojan, VMess, VLESS (with REALITY & XTLS Vision), WireGuard, TUIC v5, Hysteria2, Naive (Cronet), ShadowQUIC, SSH, Tailscale, Tor, plus custom `plugin` outbounds (WebAssembly components).
- **Smart Proxy Groups & Providers**: `select`, `url-test` (with circuit breaker, adaptive tolerance, and manual lock), `fallback`, `load-balance`, `relay`, and `smart` scoring groups, plus HTTP/File/Inline providers with hot reload.
- **Controller & Drop-in Compatibility**: REST + WebSocket controller over TCP, Unix Domain Socket, or Windows Named Pipe, embedded Web Dashboard, MCP & AI assistant, in-place binary upgrade (`POST /upgrade`), cross-site / DNS-rebinding protection, and Mihomo compatibility mode (`--compatibility`).

## Supported Platforms

| Platform | Runtime Support | Notes |
| --- | --- | --- |
| **Linux** | Full (CLI, GUI, TUN, TProxy, Redir) | Policy routing (`route-table`) and `SO_MARK` anti-loop |
| **Windows** | Full (CLI, GUI, Wintun TUN) | Run TUN as Administrator; Wintun is embedded automatically in Windows MSVC (`x86`, `x64`, `ARM64`) TUN builds (other Windows targets load `wintun.dll`), plus WFP `strict-route` |
| **macOS** | Full (CLI, GUI, `utun` TUN) | Supports `utun*` devices and XCFramework builds |
| **FreeBSD** | CLI, TUN | Multi-FIB routing via `setfib` |
| **Android** | FFI / TUN (`fd://`) / TProxy | Official cross-platform client: [Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`; also supports Windows, macOS, and Linux) |
| **iOS / iPadOS / tvOS** | FFI / TUN (`fd://`) | Official client: [ChocLite](https://apps.apple.com/app/id6467517938) |
| **OpenHarmony** | FFI / TUN (`fd://`) | Uses host VPN `fd://` TUN and `VpnConnection.protectProcessNet()` for loop avoidance |

## Quick Navigation

- **New to ClashRS?** Start with [Quick Start](quick-start/index.md) or [GUI & Clients](quick-start/gui.md).
- **Writing a config file?** Read [General Configuration](config/index.md), [Common Types & Transports](config/types.md), [DNS](config/dns.md), [TUN](config/tun.md), [Inbounds](config/inbounds/index.md), [Outbounds](config/outbounds/index.md), [Proxy Groups](config/proxy-groups.md), [Routing Rules](config/rules.md), [Providers](config/providers.md), and [Full Example](config/full.md).
- **Looking up CLI flags, build features, or API endpoints?** Check [Reference](reference/index.md), covering [CLI, Environment & Build Features](reference/cli.md) and [REST API & Controller](reference/api.md).
- **Deploying or migrating ClashRS?** Browse [Guides](guides/index.md), covering [Home Network with Tailscale](guides/home-network.md), [Mihomo Compatibility & Migration](guides/compatibility.md), [Security Model & Safe Paths](guides/security.md), [Transparent Proxy & Gateway](guides/transparent-proxy.md), [Server & Multi-User Deployment](guides/server-deployment.md), and [MCP & AI Assistant](guides/mcp.md).
- **Extending or embedding ClashRS?** Build custom outbound protocols with [WebAssembly Plugin Development](development/wasm-plugins.md) or embed the core in native/mobile apps via [FFI & Mobile Integration](development/ffi-integration.md).
- **Contributing to ClashRS?** Read the [Developer Guide](development/index.md) covering workspace architecture, [Cancellation Safety](development/cancellation-safety.md), [Graceful Shutdown](development/graceful-shutdown.md), [Structured Concurrency](development/structured-concurrency.md), and [Error Handling](development/error-handling.md).

## Links

- Source Repository: [oxi-proxy/clash-rs](https://github.com/oxi-proxy/clash-rs)
- Releases: [GitHub Releases](https://github.com/oxi-proxy/clash-rs/releases)
- Container Images: [ghcr.io/oxi-proxy/clash-rs](https://github.com/oxi-proxy/clash-rs/pkgs/container/clash-rs)
- Community: [Telegram User Group](https://t.me/thisisnotclash)
