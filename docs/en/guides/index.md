# Guides

This section provides scenario-oriented guides for reaching your home network, migrating to ClashRS, hardening deployments, setting up transparent proxying or multi-user servers, and integrating AI assistants.

## Guides Overview

| Guide | What It Covers |
| --- | --- |
| [Reach Your Home Network with Tailscale](home-network.md) | A sample configuration with every setting explained; variants for single devices, subnet routers, home DNS, several sites, and existing proxies |
| [Mihomo Compatibility & Migration](compatibility.md) | `--compatibility` / `CLASH_RS_COMPATIBILITY_MODE`, GeoData defaults, isolated `clash-rs-cache.db`, IPC aliases, and the Mihomo migration checklist |
| [Security Model & Safe Paths](security.md) | `SafePaths` filesystem confinement (`SAFE_PATHS`, symlink rules), external controller exposure & CORS/Host guards, inbound `allow-lan` isolation, and MCP OAuth 2.1 boundaries |
| [Transparent Proxy & Gateway](transparent-proxy.md) | Choosing between TUN, TProxy, and Redir; Linux workstation and LAN gateway blueprints with `routing-mark`, built-in `dns`, `systemd`, and verification checks |
| [Server & Multi-User Deployment](server-deployment.md) | Running multi-user `shadowsocks` (SS2022 EIH), `anytls`, and `hysteria2` servers with TLS certificates, `inbound-providers` hot reload, `IN-USER` routing, and `/user-stats` accounting |
| [MCP & AI Assistant](mcp.md) | Built-in Model Context Protocol (`/mcp`) server, loopback-only OAuth 2.1 scopes, diagnostic & control tools, and the embedded dashboard AI Assistant |
| [Frequently Asked Questions](faq.md) | What full cone UDP is, which protocols support it, and why a test may still show another NAT type |

## Related Documentation

- **[Configuration Reference](../config/index.md)**: Full schema for general options, DNS, TUN, inbounds, outbounds, proxy groups, routing rules, and providers.
- **[Reference](../reference/index.md)**: CLI flags, runtime environment variables, Cargo feature bundles, and REST / WebSocket API endpoints.
