# Outbounds Overview

Outbound proxies are defined under top-level `proxies` (or loaded dynamically via [`proxy-providers`](../providers.md#proxy-providers)). Every proxy must have a globally unique `name`.

Two built-in proxies — **`DIRECT`** and **`REJECT`** — are registered automatically and cannot be shadowed by user-defined entries.

## Supported Outbound Protocols (16 Built-in Types + WebAssembly Plugins)

| `type` | Transports / Highlights | Default UDP | `connect-via` Support | Required Feature | Page |
| --- | --- | --- | --- | --- | --- |
| `direct` | Direct egress | Always `true` | TCP | Built-in | This page |
| `reject` | Drop connection | `false` | All | Built-in | This page |
| `ss` | Plain, `obfs`, `v2ray-plugin` (WS), `shadow-tls` v3 | `true` | TCP + UDP | `shadowsocks` (`standard`) | [Shadowsocks](shadowsocks.md) |
| `trojan` | TLS, WS, gRPC, mTLS | `false` | TCP + UDP | Built-in | [Trojan](trojan.md) |
| `vmess` | TCP, TLS, WS, H2, gRPC, XHTTP, mTLS | `true` | TCP + UDP | Built-in | [VMess](vmess.md) |
| `vless` | TCP, TLS, WS, H2, gRPC, XHTTP, REALITY, Vision, mTLS | `true` | TCP + UDP | Built-in | [VLESS](vless.md) |
| `tuic` | QUIC v5 (`bbr`/`bbr3`/`cubic`/`new_reno`), mTLS | Always `true` | Not supported | `tuic` (`standard`) | [TUIC](tuic.md) |
| `hysteria2` | QUIC, Brutal CC (`up`/`down`), port hopping, Salamander obfs, mTLS | Server-negotiated | Not in schema | Built-in | [Hysteria2](hysteria2.md) |
| `shadowquic` | QUIC / over-stream, JLS, brutal/bbr/bbr3 | Always `true` | Not supported | `shadowquic` (`standard`) | [ShadowQUIC](shadowquic.md) |
| `anytls` | TLS + UoT v2, mTLS | `false` | TCP + UDP | Built-in | [AnyTLS](anytls.md) |
| `naive` | HTTP/2 or QUIC (Cronet) + UoT v2 | `false` | Rejected (`InvalidConfig`) | `naive` (included in most official binaries) | [Naive](naive.md) |
| `socks5` | Plain TCP or TLS + UDP | `true` | TCP + UDP | Built-in | [SOCKS5](socks5.md) |
| `wireguard` | Userspace BoringTun (IPv4/IPv6) | `false` | UDP tunnel via connector (hop 0 only) | `wireguard` (`standard`) | [WireGuard](wireguard.md) |
| `ssh` | SSH tunnel (password, key, host-key, TOTP) | `false` | TCP | `ssh` (`standard`) | [SSH](ssh.md) |
| `tailscale` | Tailnet / Headscale mesh VPN | Always `true` | Not supported | `tailscale` (`standard`) | [Tailscale](tailscale.md) |
| `tor` | Tor onion routing | `false` | Not supported | `onion` (`plus` build) | [Tor](tor.md) |
| *`<plugin>`* | WebAssembly Component (`.wasm`) custom protocol | Plugin-reported (`true` before start) | TCP + UDP via host dialer | `plugin` (`plus` build) | [Plugins](plugin.md) |

!!! warning "Unsupported Outbound Types & Per-Proxy Fields"
    - **Unsupported types**: `http` outbound, `snell`, and `ssr` are **not** supported and fail YAML parsing.
    - **Absent per-proxy fields**: `smux`, `ip-version`, and standalone `shadow-tls-opts` do not exist (ShadowTLS is configured via `ss` `plugin: shadow-tls`). Per-proxy `interface-name` and `routing-mark` are only available on `tor`; use top-level `interface` / `routing-mark` or rule-level `interface=<iface>` for global/per-rule egress control.

## Common Outbound Options (`CommonConfigOptions`)

Shared by `ss`, `socks5`, `anytls`, `trojan`, `vmess`, `vless`, `wireguard`, `tuic`, `naive`, `ssh`, and `shadowquic`:

| Key | Alias | Type | Required | Description |
| --- | --- | --- | --- | --- |
| `name` | — | `string` | Yes | Unique proxy name. |
| `server` | — | `string` | Yes | Server hostname or IP. |
| `port` | — | `u16` | Yes | Server port (integer). |
| `connect-via` | `dialer-proxy` | `string` | No | Upstream proxy or proxy group name used to dial this proxy (supported protocols only; see [Chain dialing](#chain-dialing) below). |

### Chain Dialing (`connect-via` / `dialer-proxy`) { #chain-dialing }

- **Protocol support**: Applies only to protocols that support `connect-via` in the protocol table above. Protocols marked *Not supported*—including `tuic` (accepted in YAML but ignored at runtime), `shadowquic`, `hysteria2`, `tailscale`, and `tor`—dial directly. (`naive` rejects `connect-via` with `InvalidConfig`.)
- **Dynamic resolution order**: For supported protocols, the target name is resolved dynamically per connection in this order:
    1. Static proxies and proxy groups
    2. Sibling proxies in the same `proxy-provider`
    3. `GLOBAL` (all provider proxies)
- **Chaining & error handling**: Follows chained `dialer-proxy` hops with loop detection, and returns an error instead of silently falling back to `DIRECT` if the target proxy is missing or broken.

## Built-in `direct` and `reject`

While `DIRECT` and `REJECT` are always registered automatically, you may also define custom aliases:

```yaml
proxies:
  - name: my-direct
    type: direct
  - name: my-reject
    type: reject
```

## Client Certificates (mTLS)

`anytls`, `trojan`, `vmess`, `vless` (non-REALITY), `tuic`, and `hysteria2` support mutual TLS via `tls-cert` and `tls-key` (file path or inline PEM; both must be provided together). See [TLS Certificates](../types.md#tls-certificates).
