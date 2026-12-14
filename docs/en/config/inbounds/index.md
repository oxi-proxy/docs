# Inbounds Overview

Inbounds accept local or remote client traffic and hand connections to the ClashRS routing dispatcher. You can configure them via:

1. **Top-level port shorthands** (`port`, `socks-port`, `mixed-port`, `redir-port`, `tproxy-port`)
2. **Named `listeners`** for full multi-protocol, multi-port control
3. **Top-level `tunnels`** for fixed-target TCP/UDP forwarding
4. **`inbound-providers`** for dynamic file or HTTP listener lists
5. **[`tun`](../tun.md)** for L3 transparent proxying

## Top-Level Port Shorthands

Each top-level port field (type [`Port`](../types.md#port)) is converted into a named listener that inherits top-level `bind-address`, `allow-lan`, and `routing-mark`:

| Top-Level Key | Alias | Generated Listener Name | Inbound Type | Implicit Defaults | Required Feature |
| --- | --- | --- | --- | --- | --- |
| `port` | `http_port` | `HTTP-IN` | `http` | — | Built-in |
| `socks-port` | — | `SOCKS-IN` | `socks` | `udp: true` | Built-in |
| `mixed-port` | — | `MIXED-IN` | `mixed` | `udp: true` | Built-in |
| `redir-port` | — | `REDIR-IN` | `redir` | — | `redir` (`standard`) |
| `tproxy-port` | — | `TPROXY-IN` | `tproxy` | `udp: true`, `dns-hijack: true` | `tproxy` (`standard`) |

If `bind-address` is left at its default (`0.0.0.0`) and top-level `ipv6: true`, shorthand listeners automatically upgrade to dual-stack `::`.

## Supported `listeners` Types

| Type | Transport | Platform / Feature | Reference |
| --- | --- | --- | --- |
| `http` | TCP | All / built-in | [HTTP & Mixed](http.md) |
| `mixed` | TCP + SOCKS5 UDP | All / built-in | [HTTP & Mixed](http.md) |
| `socks` | TCP + UDP (`UDP_ASSOCIATE`) | All / built-in | [SOCKS5](socks.md) |
| `tproxy` (or `t-proxy`) | TCP + UDP | Linux, Android / `tproxy` | [Transparent Proxy](transparent.md) |
| `redir` | TCP | Linux / `redir` | [Transparent Proxy](transparent.md) |
| `tunnel` | TCP / UDP | All / built-in | [Tunnel](tunnel.md) |
| `shadowsocks` | TCP + UDP | All / `shadowsocks` | [Proxy Protocols](protocols.md) |
| `anytls` | TCP + UoT v2 | All / built-in | [Proxy Protocols](protocols.md) |
| `hysteria2` | QUIC (UDP) | All / built-in | [Proxy Protocols](protocols.md) |

## Common `listeners` Fields

Every entry in `listeners` shares these base fields:

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name` | `string` | Yes | — | Listener name. |
| `type` | `string` | Yes | — | Inbound type from the table above. |
| `listen` | [`BindAddress`](../types.md#bindaddress) | Yes | — | Listen IP (`*`, `localhost`, `::`, `[::]`, or IP literal). |
| `port` | `u16` | Yes | — | Listen port (integer). |
| `allow-lan` | `bool` | No | Unset (follows top-level `allow-lan`) | Allow connections from non-local addresses (`Option<bool>`). Enforced uniformly on every inbound type; see [below](#allow-lan-rules). |
| `fw-mark` | [`SocketMark`](../types.md#socketmark) | No | `None` | Linux/Android `SO_MARK` propagated to `Session.so_mark`. |

```yaml
listeners:
  - name: local-mixed
    type: mixed
    listen: 127.0.0.1
    port: 7890
    allow-lan: false
```

### `allow-lan` Enforcement & Scoping { #allow-lan-rules }

- **Uniform enforcement**: Checked on every inbound type (`http`, `socks`, `mixed`, `redir`, `tproxy`, `tunnel`, `shadowsocks`, `anytls`, and `hysteria2`).
- **Host-local boundary (`false`)**: Permits connections only from loopback or any local interface address of the host (local interface addresses are cached for 5 seconds; IPv6 link-local addresses are matched with `scope_id`).
- **Live inheritance vs. explicit pinning**: Omitting `allow-lan` on a listener inherits the top-level `allow-lan` value dynamically—updating top-level `allow-lan` via `PATCH /configs` takes effect **live without restarting listeners** for every listener that omitted it, while listeners with an explicit `allow-lan: true` or `allow-lan: false` remain fixed.
- **`tunnels` shorthand exception**: Top-level `tunnels` shorthand entries set `allow-lan` explicitly from their listen address (`true` for non-loopback, `false` for loopback) and ignore top-level `allow-lan`.
- **LAN gateway `tproxy`**: When `tproxy` acts as a LAN gateway, `allow-lan: true` is required—prefer setting it per-listener on `tproxy` so top-level port shorthands stay host-local. See [Inbound `allow-lan` Isolation](../../guides/security.md#inbound-allow-lan).

### Deduplication & Authentication

- **Precedence**: `listeners` entries are registered first, followed by `tunnels`, and finally top-level port shorthands. An explicit `listeners[]` entry with the same `name`, `type`, `listen`, and `port` as a top-level port shorthand takes precedence even when it sets its own `allow-lan`. Identical entries are deduplicated with a warning (note that `name` is part of equality, so listeners with different names on the same port will conflict at bind time). Duplicate listeners loaded from `inbound-providers` are ignored rather than overwriting active listeners.
- **Global `authentication`**: Top-level `authentication: ["user:pass"]` applies to `http`, `socks`, and `mixed` listeners (both shorthand and `listeners[]`). Protocol inbounds (`shadowsocks`, `anytls`, `hysteria2`) use their own `password` / `users` credentials instead.
- **Hot user updates**: For `shadowsocks`, `anytls`, and `hysteria2`, updating `users` via `inbound-providers` reloads credentials in place without restarting the listening socket. See [Providers](../providers.md#inbound-providers).
