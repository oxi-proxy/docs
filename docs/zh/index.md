---
hide:
  - toc
  - navigation
---

# 欢迎使用 ClashRS 用户文档

**ClashRS** 是一款使用 Rust 编写的高性能、基于规则的网络代理核心。它支持多协议入站与出站代理、内置防污染 DNS、跨平台 TUN 虚拟网卡与透明代理、动态远程节点/规则加载，以及完整的外部控制 API。

!!! info "文档版本基线"
    本文档适用于 **ClashRS v0.12.2**（`oxi-proxy/clash-rs`），涵盖 Mihomo 兼容模式、默认安全路径限制、MCP 与 AI 助手支持、多协议监听器及当前支持的全部入站与出站协议。

## 核心特性

- **灵活的流量路由**：支持 19 类路由规则（域名、正则、GeoIP、GeoSite、`IP-ASN`、CIDR、端口范围、进程名/路径、入站类型/用户、`AND`/`OR`/`NOT` 逻辑组合及 `yaml`/`text`/`mrs` 规则集），支持 `no-resolve` 与按规则绑定出站网卡 `interface=<iface>`。
- **内置防污染 DNS**：支持 UDP、TCP、DoT、DoH 及 DHCP 上游，本地可同时监听 UDP/TCP/DoT/DoH/DoH3；支持 Fake-IP、`fallback-filter`、域名分流策略（`nameserver-policy`）、EDNS Client Subnet 与 `respect-rules`。
- **丰富的入站模式**：支持 HTTP、SOCKS5、Mixed、Shadowsocks（含 SS2022 多用户）、AnyTLS、Hysteria2、Tunnel 固定端口转发、Linux/Android TProxy、Linux Redir 及跨平台 TUN。
- **16 种内置出站协议 + WebAssembly 插件**：支持 Direct、Reject、Shadowsocks / SS2022（含 obfs / v2ray-plugin / ShadowTLS）、SOCKS5、AnyTLS、Trojan、VMess、VLESS（含 REALITY 与 XTLS Vision）、WireGuard、TUIC v5、Hysteria2、Naive（Cronet）、ShadowQUIC、SSH、Tailscale、Tor，以及自定义 `plugin` 出站（WebAssembly 组件）。
- **多策略代理组与热重载提供者**：支持 `select`、`url-test`（含熔断器、自适应容差与手动锁定）、`fallback`、`load-balance`、`relay` 与 `smart` 智能选路组，支持 HTTP/File/Inline 提供者与本地文件自动热更新。
- **外部控制与平滑迁移**：支持 TCP、Unix Domain Socket 与 Windows Named Pipe 控制接口、内置 Web 面板、MCP 与 AI 助手、原地二进制升级（`POST /upgrade`）、跨站 / DNS 重绑定防护，以及 Mihomo 兼容模式（`--compatibility`）。

## 平台支持

| 平台 | 运行支持 | 说明 |
| --- | --- | --- |
| **Linux** | 完整支持（CLI、GUI、TUN、TProxy、Redir） | 支持策略路由（`route-table`）与 `SO_MARK` 防环 |
| **Windows** | 完整支持（CLI、GUI、Wintun TUN） | TUN 需管理员权限；Windows MSVC（`x86`、`x64`、`ARM64`）TUN 构建自动内嵌 Wintun（其他 Windows 目标加载 `wintun.dll`），并支持 WFP `strict-route` |
| **macOS** | 完整支持（CLI、GUI、`utun` TUN） | 支持 `utun*` 设备及 Apple XCFramework 构建 |
| **FreeBSD** | CLI、TUN | 通过 `setfib` 多路由表（FIB）实现防环 |
| **Android** | FFI / TUN（`fd://`） / TProxy | 官方跨平台客户端：[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`，同时支持 Windows、macOS 与 Linux） |
| **iOS / iPadOS / tvOS** | FFI / TUN（`fd://`） | 官方客户端：[ChocLite](https://apps.apple.com/app/id6467517938) |
| **OpenHarmony** | FFI / TUN（`fd://`） | 使用宿主 VPN `fd://` TUN 及 `VpnConnection.protectProcessNet()` 防环 |

## 文档导览

- **初次上手？** 请阅读 [快速开始](quick-start/index.md) 或 [图形客户端与面板](quick-start/gui.md)。
- **编写配置文件？** 请查阅 [基础配置](config/index.md)、[通用类型与传输层](config/types.md)、[DNS 解析与服务](config/dns.md)、[TUN 虚拟网卡](config/tun.md)、[入站监听](config/inbounds/index.md)、[出站代理](config/outbounds/index.md)、[代理组](config/proxy-groups.md)、[路由规则](config/rules.md)、[提供者（Providers）](config/providers.md) 与 [完整配置示例](config/full.md)。
- **查询命令行参数、构建特性或控制接口？** 请查阅 [参考](reference/index.md)，涵盖 [命令行、环境变量与构建特性](reference/cli.md) 与 [REST API 与外部控制](reference/api.md)。
- **准备部署、安全加固或迁移？** 请参阅 [指南](guides/index.md)，涵盖 [用 Tailscale 访问家里内网](guides/home-network.md)、[Mihomo 兼容与迁移](guides/compatibility.md)、[安全模型与安全路径](guides/security.md)、[透明代理与网关部署](guides/transparent-proxy.md)、[服务端与多用户部署](guides/server-deployment.md) 与 [MCP 与 AI 助手](guides/mcp.md)。
- **扩展或嵌入 ClashRS？** 阅读 [WebAssembly 插件开发](development/wasm-plugins.md) 编写自定义出站协议，或查阅 [FFI 与移动端集成](development/ffi-integration.md) 将内核嵌入原生与移动应用。
- **参与 ClashRS 内核开发？** 请阅读 [开发指南](development/index.md)，涵盖工作区架构、[取消安全性](development/cancellation-safety.md)、[优雅关闭](development/graceful-shutdown.md)、[结构化并发](development/structured-concurrency.md) 与 [错误处理](development/error-handling.md)。

## 相关链接

- 源码仓库：[oxi-proxy/clash-rs](https://github.com/oxi-proxy/clash-rs)
- 版本发布：[GitHub Releases](https://github.com/oxi-proxy/clash-rs/releases)
- 容器镜像：[ghcr.io/oxi-proxy/clash-rs](https://github.com/oxi-proxy/clash-rs/pkgs/container/clash-rs)
- 交流社区：[Telegram 用户群](https://t.me/thisisnotclash)
