# 指南

本节提供面向具体场景的实践指南，涵盖访问家里内网、从 Mihomo 平滑迁移、安全边界与路径加固、透明代理与网关部署、多用户服务端运维以及 MCP 与 AI 助手集成。

## 指南一览

| 指南 | 涵盖内容 |
| --- | --- |
| [用 Tailscale 访问家里内网](home-network.md) | 带逐项解释的样例配置；适配单台设备、子网路由器、内网 DNS、多个地点以及与现有代理共用等环境 |
| [Mihomo 兼容与迁移](compatibility.md) | `--compatibility` / `CLASH_RS_COMPATIBILITY_MODE`、GeoData 默认路径补全、独立 `clash-rs-cache.db`、单短横线 IPC 参数与 Mihomo 迁移差异速查 |
| [安全模型与安全路径](security.md) | `SafePaths` 文件系统约束（`SAFE_PATHS`、符号链接规则）、外部控制器暴露与 CORS/Host 防护、入站 `allow-lan` 隔离及 MCP OAuth 2.1 边界 |
| [透明代理与网关部署](transparent-proxy.md) | TUN / TProxy / Redir 选型对比；结合 `routing-mark`、内置 `dns` 与 `systemd` 的 Linux 工作站及局域网网关部署方案与验证清单 |
| [服务端与多用户部署](server-deployment.md) | 多用户 `shadowsocks`（SS2022 EIH）、`anytls`、`hysteria2` 服务端：TLS 证书、`inbound-providers` 热更新、`IN-USER` 与 `/user-stats` |
| [MCP 与 AI 助手](mcp.md) | 内置 Model Context Protocol（`/mcp`）服务、仅限本机的 OAuth 2.1 权限范围、诊断与控制工具及内置面板 AI 助手 |
| [常见问题](faq.md) | 什么是 UDP 全锥形、哪些协议支持、为什么测出来仍是别的 NAT 类型 |

## 相关文档

- **[配置参考](../config/index.md)**：基础设置、DNS、TUN、入站监听、出站代理、代理组、路由规则与提供者（Providers）的完整字段说明。
- **[技术参考](../reference/index.md)**：命令行参数、运行时环境变量、Cargo 构建特性组合与 REST / WebSocket API 接口参考。
