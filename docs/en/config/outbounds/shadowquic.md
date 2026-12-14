# ShadowQUIC Outbound (`type: shadowquic`)

- **Feature**: `shadowquic` (enabled in `standard` / default builds).
- **UDP**: Always enabled (QUIC datagram by default, or QUIC stream when `over-stream: true`).
- **`connect-via`**: Ignored at runtime.

## Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name`, `server`, `port` | Common | Yes | — | Standard outbound options. |
| `username` | `string` | Yes | — | JLS username. |
| `password` | `string` | Yes | — | JLS password. |
| `server-name` | `string` | Yes | — | JLS upstream camouflage hostname (SNI). |
| `alpn` | `list[string]` | No | `["h3"]` | TLS ALPN list. |
| `initial-mtu` | `u16` | No | `1300` | Initial QUIC MTU (minimum `1200`). |
| `min-mtu` | `u16` | No | `1290` | Minimum QUIC MTU (minimum `1200`). |
| `congestion-control` | string or map | No | `"bbr"` | `"bbr"`, `"cubic"`, `"new-reno"`, `"bbr3"`, or a `brutal: { ... }` map (see below). |
| `zero-rtt` | `bool` | No | `true` | Enable QUIC 0-RTT. |
| `over-stream` | `bool` | No | `false` | Relay UDP over QUIC streams instead of QUIC datagrams. |
| `keep-alive-interval` | `u32` (ms) | No | `0` (disabled) | QUIC keep-alive interval. |
| `gso` | `bool` | No | `true` | Enable UDP Generic Segmentation Offload. |
| `mtu-discovery` | `bool` | No | `true` | Enable QUIC path MTU discovery. |

When using object form for `congestion-control`, specify `brutal: { bandwidth, min-window, cwnd-gain, min-ack-rate, min-sample-count, ack-compensate }`.

## Example

```yaml
proxies:
  - name: sq-node
    type: shadowquic
    server: sq.example.com
    port: 443
    username: "jls-user"
    password: "jls-password"
    server-name: www.example.org
    alpn:
      - h3
    congestion-control: bbr3
    zero-rtt: true
    over-stream: false
```
