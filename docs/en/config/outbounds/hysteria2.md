# Hysteria2 Outbound (`type: hysteria2`)

- **Feature**: Built-in (all platforms).
- **UDP**: Negotiated from the server's `Hysteria-UDP` auth header (defaults to `true` before connection).
- **`connect-via`**: Not part of the `hysteria2` config schema. Can act as the **first hop** of a `relay` group, but cannot be dialed as a later hop.

## Fields

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name` | — | `string` | Yes | — | Unique proxy name. |
| `server` | — | `string` | Yes | — | Server hostname or IP. |
| `port` | — | `u16` | Yes | — | Primary UDP port. |
| `password` | — | `string` | Yes | — | Hysteria2 authentication password. |
| `skip-cert-verify` | — | `bool` | No | `false` | Skip TLS certificate chain verification (handshake signatures are still verified when `fingerprint` pinning is used). |
| `up` | — | [`Bandwidth`](../types.md#bandwidth) | No | `0` (unset) | Upload bandwidth limit (Mbps or rate string like `"50 Mbps"`, `"5 MBps"`). Enables Brutal CC when `up > 0` and server returns fixed `Hysteria-CC-RX`; else BBR (see notes below). |
| `down` | — | [`Bandwidth`](../types.md#bandwidth) | No | `0` (unset) | Download bandwidth limit (integer/numeric string in Mbps or rate string like `"50 Mbps"`, `"5 MBps"`). Advertised to the server as `Hysteria-CC-RX` (bytes/sec) during authentication. |
| `ports` | — | `string` | No | `None` | Port hopping ranges/list (e.g. `"20000-30000,40000"`). |
| `hop-interval` | `hop_interval` | `u64` (seconds) | No | `30` | Port hopping interval. |
| `obfs` | — | `"salamander"` | No | `None` | Obfuscation type. When set, `obfs-password` is required. |
| `obfs-password` | — | `string` | When `obfs` set | `None` | Salamander obfuscation password. |
| `sni` | — | `string` | No | `server` | TLS SNI. Omitting `sni` or setting `""` falls back to `server` (including IP literals). |
| `alpn` | — | `list[string]` | No | `["h3"]` | TLS ALPN protocols. |
| `fingerprint` | — | `string` | No | `None` | Server certificate SHA-256 hex fingerprint pinning (colons/uppercase accepted; `""` = unset). No trusted CA needed; handshake signatures stay verified. |
| `udp-mtu` | — | `u32` | No | `None` | Custom UDP MTU. |
| `disable-mtu-discovery` | — | `bool` | No | `false` | Disable QUIC PMTU discovery. |
| `tls-cert`, `tls-key` | — | `string` | No | `None` | Paired mTLS client certificate and private key. |

- **Brutal vs. BBR (`up`)**: `up` accepts an integer/numeric string in Mbps or a rate string (such as `"50 Mbps"`, `"5 MBps"`). When `up > 0` and the server returns a fixed `Hysteria-CC-RX` value, ClashRS installs **Brutal** congestion control at `up` bytes/sec (if the server sends `0`) or `min(server_rx, up)` bytes/sec (if non-zero); when `up` is unset/`0` or the server returns `auto`, it keeps default **BBR**.
- **Certificate pinning (`fingerprint`)**: Pinned fingerprints do not require a trusted CA, and handshake signatures remain verified even when `skip-cert-verify: true`.

!!! note "Parsed-only Hysteria2 fields"
    `ca` (logs a warning), `ca-str`, and `cwnd` are accepted in YAML for compatibility with external profiles, but are currently unused at runtime.

## Example

```yaml
proxies:
  - name: hy2-node
    type: hysteria2
    server: hy2.example.com
    port: 443
    ports: "20000-30000"
    hop-interval: 30
    password: "your-hy2-password"
    obfs: salamander
    obfs-password: "your-obfs-password"
    sni: hy2.example.com
    skip-cert-verify: false
```
