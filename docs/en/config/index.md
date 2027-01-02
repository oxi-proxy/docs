# Configuration Overview

ClashRS uses a single YAML configuration file (default `config.yaml` inside the working directory `-d`). Before deserialization, ClashRS expands standard YAML anchors and merge keys (`<<: *anchor`).

YAML syntax and deserialization errors report the exact line and column with a caret (`^`) and 2 surrounding context lines (including `<<: *anchor` merge-key sites).

By default, unknown YAML keys are silently ignored so profiles authored for Mihomo or Clash can load without modification. Pass `--strict-config` on the CLI to reject unknown keys at any nesting depth.

## Top-Level Sections

| Section | Description | Reference |
| --- | --- | --- |
| General & Controller | Ports, binding, mode, logging, IPv6, GeoData, `hosts`, `profile`, `experimental`, controller/UI | This page |
| `dns` | Built-in DNS resolver, Fake-IP, fallback filters, local DNS listeners | [DNS](dns.md) |
| `tun` | Cross-platform TUN transparent proxy | [TUN](tun.md) |
| `listeners` / `tunnels` / `inbound-providers` | Multi-protocol inbound listeners & fixed port forwarding | [Inbounds](inbounds/index.md) |
| `proxies` | Outbound proxy definitions | [Outbounds](outbounds/index.md) |
| `plugins` | WebAssembly outbound protocol plugins (`map[name -> { path }]`; requires the `plugin` feature) | [Plugin Outbound](outbounds/plugin.md) |
| `proxy-groups` | Selection, URL-test, fallback, load-balance, relay, and smart groups | [Proxy Groups](proxy-groups.md) |
| `rules` | Traffic routing rules | [Routing Rules](rules.md) |
| `proxy-providers` / `rule-providers` | Remote, file, and inline providers | [Providers](providers.md) |

## General Options

### Inbound Shorthand & Network

| Key | Alias | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `port` | `http_port` | [`Port`](types.md#port) | `None` | HTTP proxy port (mapped to listener `HTTP-IN`). |
| `socks-port` | — | [`Port`](types.md#port) | `None` | SOCKS5 proxy port with UDP enabled (mapped to `SOCKS-IN`). |
| `mixed-port` | — | [`Port`](types.md#port) | `None` | Combined HTTP + SOCKS5 port with UDP enabled (mapped to `MIXED-IN`). |
| `redir-port` | — | [`Port`](types.md#port) | `None` | Linux TCP Redirect port (`redir` feature; mapped to `REDIR-IN`). |
| `tproxy-port` | — | [`Port`](types.md#port) | `None` | Linux/Android TProxy port (`tproxy` feature; mapped to `TPROXY-IN`). |
| `authentication` | — | `list[string]` | `[]` | Credentials for `http`, `socks`, and `mixed` inbounds in `"username:password"` format (split on the first `:`; missing `:` yields an empty password). |
| `allow-lan` | — | `bool` | `false` | Allow non-local connections on all inbounds (`tunnels` shorthands derive it from listen IP). See [Inbounds](inbounds/index.md#allow-lan-rules) & [Security](../guides/security.md#inbound-allow-lan). |
| `disable-keep-alive` | — | `bool` | `false` (desktop/server), **`true`** (Android & iOS) | Disable TCP `SO_KEEPALIVE`. When `false`, applies keep-alive probes (set `false` on mobile to opt in; see note below). |
| `bind-address` | — | [`BindAddress`](types.md#bindaddress) | `0.0.0.0` (`::` when left default and `ipv6: true`) | Bind IP for top-level shorthand ports. Accepts `*`, `localhost`, `::`, `[::]`, or any IP literal. |
| `mode` | — | `rule` \| `global` \| `direct` | `rule` | Routing mode (also accepts capitalized `Rule`, `Global`, `Direct`). |
| `log-level` | — | `trace` \| `debug` \| `info` \| `warning` (`warn`) \| `error` \| `silent` (`off`) | `info` | Runtime log verbosity. Overridden if `RUST_LOG` is set. |
| `unified-delay` | — | `bool` | `false` | Measure latency on an already established HTTP connection to exclude handshake overhead. |
| `ipv6` | — | `bool` | `false` | Global IPv6 switch. Upgrades default `bind-address` to `::`, gates DNS IPv6 (`config.ipv6 && dns.ipv6`), and enables default IPv6 `gateway-v6` in Mihomo TUN mode. |
| `interface` | `interface-name` | `string` | `None` | Default physical outbound interface name or IP address (used when TUN is enabled). |
| `routing-mark` | — | [`SocketMark`](types.md#socketmark) | `None` | Outbound socket `SO_MARK` on Linux (and Android with `tproxy` feature). Inherited by `tun.so-mark` (when unset) and DNS clients. |

!!! note "TCP Keep-Alive Probe Defaults"
    When `disable-keep-alive` is `false`, ClashRS applies TCP `SO_KEEPALIVE` probes with:

    - **Inbound sockets**: idle `10s`, interval `1s`, `3` retries
    - **Outbound sockets**: idle `30s`, interval `10s`, `6` retries

    The retry count parameter is omitted on Windows.

### External Controller & Dashboard

| Key | Alias | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `external-controller` | — | `string` | `None` | REST API TCP listen address (`:9090` expands to `127.0.0.1:9090`); non-loopback bindings require `secret` and CORS ([Security](../guides/security.md#external-controller-security), [API](../reference/api.md)). |
| `external-controller-ipc` | `external-controller-unix` (Unix), `external-controller-pipe` (Windows) | `string` | `None` | Unix Domain Socket path or Windows Named Pipe (`\\.\pipe\clash-rs`). Can run alongside TCP. Overridden by `--controller-ipc`. |
| `external-ui` | — | `string` | `None` | Local directory (relative to `-d`) served at `/ui/`. Falls back to the embedded dashboard if empty/missing. |
| `external-ui-url` | — | `string` | `None` | Archive URL (`.zip`/`.tgz`) downloaded into an empty `external-ui` directory; supports `#force=true` and `#_clash_outbound=<name>`. See [External Dashboard](../quick-start/gui.md#external-ui). |
| `secret` | — | `string` | `None` | Bearer token for TCP API authentication (`Authorization: Bearer <secret>` or `?token=<secret>` for WebSockets). Not applied to IPC. |
| `external-controller-cors` | — | object | `None` | CORS policy: `allow-origins` (`list[string]`) and `allow-private-network` (`bool`, default `true`). Explicit `allow-origins: []` overrides `cors-allow-origins`. |
| `cors-allow-origins` | — | `list[string]` | `None` | Legacy fallback for `external-controller-cors.allow-origins`; only used when `external-controller-cors.allow-origins` is omitted (`None`). |
| `mcp` | — | object | `{ enable: true }` | `enable: bool` (default `true`) serves MCP for AI agents and the dashboard assistant on the controller. See [MCP & AI Assistant](../guides/mcp.md). |

```yaml
external-controller: 0.0.0.0:9090
secret: "strong-random-secret"
external-controller-cors:
  allow-origins:
    - "https://metacubex.github.io"
    - "http://127.0.0.1:9090"
  allow-private-network: true
```

### GeoData & Static Hosts

GeoData files are resolved relative to `-d` (subject to [Safe Paths](../guides/security.md#safe-paths)) and are **only loaded/downloaded when their path is configured** (or automatically defaulted in `--compatibility` mode).

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `mmdb` | `string` | `None` (`Country.mmdb` in `--compatibility`) | Country GeoIP MMDB path (MaxMind `geoip2::Country` or Mihomo `geoip.metadb`). Required by `GEOIP` rules and `dns.fallback-filter.geoip`. |
| `mmdb-download-url` | `string` | `https://github.com/Loyalsoldier/geoip/releases/latest/download/Country.mmdb` | Download URL used when `mmdb` is missing or refreshed via `POST /configs/geo`. |
| `asn-mmdb` | `string` | `None` | ASN MMDB database path. Required by `IP-ASN` routing rules (when unset, ClashRS logs a warning and `IP-ASN` rules never match). |
| `asn-mmdb-download-url` | `string` | `https://git.io/GeoLite2-ASN.mmdb` | Download URL for `asn-mmdb`. |
| `geosite` | `string` | `None` (`geosite.dat` in `--compatibility`) | GeoSite database path. Required by `GEOSITE` rules. |
| `geosite-download-url` | `string` or `list[string]` | Loyalsoldier `v2ray-rules-dat` (Fastly jsDelivr -> GitHub Releases) | Single URL or ordered mirror list (non-empty). The default mirror list tries Fastly jsDelivr first (20s timeout) and falls back to GitHub Releases. |
| `hosts` | `map[domain -> IP \| list[IP] \| domain]` | `{}` | Static mappings used when `dns.use-hosts: true`. A name maps to one IP, a list of IPs ([`OneOrMany`](types.md#oneormany)), or another domain. `localhost -> 127.0.0.1` is built in. |

- **`mmdb` format details**: Mihomo `geoip.metadb` service tags (such as `TELEGRAM`) are supported; empty country strings are treated as not found.
- **`hosts` entries**: Lists support dual-stack values (for example `[192.0.2.1, 2001:db8::1]`); invalid entries are skipped with a warning.

### `profile`

Controls persistent local caches stored inside `-d`:

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `store-selected` | `bool` | `true` | Persist `select` proxy group choices to `cache.db` (`clash-rs-cache.db` in `--compatibility` mode). |
| `store-fake-ip` | `bool` | `false` | Persist Fake-IP mappings to disk. When `false`, uses an in-memory store sized to the lease count of each fake-IP pool, capped at **`262,144` (`1 << 18`) per address family**. |
| `store-smart-stats` | `bool` | `true` | Persist `smart` proxy group scoring stats every 30s (`false` is strictly honored: neither loads nor writes). |

The profile cache flushes immediately before configuration reloads and on graceful shutdown without clobbering disabled sections.

```yaml
profile:
  store-selected: true
  store-fake-ip: false
  store-smart-stats: true
```

### `experimental`

Optional buffer and runtime tuning knobs:

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `tcp-buffer-size` | `usize` (bytes) | `65536` (64 KiB) | Bidirectional TCP relay copy buffer size. |
| `tun-tcp-buffer-size` | `usize` (bytes) | `262144` (256 KiB); `65536` (64 KiB) on iOS | Size of each TUN TCP buffer, from 16 KiB to the default. Smaller buffers can save memory but may lower throughput. In versions after v0.14.1. |
| `anytls-duplex-buffer-size` | `usize` (bytes) | `262144` (256 KiB) | Internal duplex pipe buffer size for AnyTLS. |
| `anytls-relay-buffer-size` | `usize` (bytes) | `32768` (32 KiB) | Read buffer size for AnyTLS relay loops. |
| `closed-flows-cap` | `usize` | `50` | Ring-buffer capacity for closed flow records returned by `/flows`. |
| `connection-diagnostics-retention-secs` | `u64` (seconds) | `300` | How long detailed connection diagnostics stay available. |
| `ignore-resolve-fail` | `bool` | `false` | Accepted for config compatibility (currently unused at runtime). |

## Unsupported Mihomo / Clash Top-Level Keys

The following keys from other Clash forks are **not** defined in ClashRS (silently ignored normally; rejected under `--strict-config`):

- `geodata-mode`, `geodata-loader`, `geox-url`
- `fwmark` (use `routing-mark` instead)
- `skip-auth-prefixes`, `lan-allowed-ips`, `lan-disallowed-ips`
- `sniffer`, `ntp`, `sub-rules`, `script`, `find-process-mode`, `global-client-fingerprint`, `ebpf`
