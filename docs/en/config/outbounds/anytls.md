# AnyTLS Outbound (`type: anytls`)

- **Feature**: Built-in (all platforms).
- **`connect-via`**: TCP + UDP supported.

## Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `password` | `string` | Yes | — | AnyTLS password. |
| `sni` | `string` | No | `server` | TLS SNI. |
| `alpn` | `list[string]` | No | `["h2", "http/1.1"]` | TLS ALPN list. |
| `skip-cert-verify` | `bool` | No | `false` | Skip TLS certificate verification. |
| `udp` | `bool` | No | `false` | Enable UDP relay via UoT v2. [Full cone](../../guides/faq.md#udp-full-cone) in versions after v0.14.1. |
| `tls-cert`, `tls-key` | `string` | No | `None` | Paired mTLS client certificate and private key. |
| `fingerprint` | `string` | No | `None` | SHA-256 of the server certificate in hex (colons allowed). The connection is accepted only with this certificate, which may be self-signed. |
| `client-fingerprint` | `string` | No | `None` | Make the TLS ClientHello look like a browser's. `chrome`, `edge`, `android`, `360`, `qq`, `random`, and `randomized` all look like Chrome. `none` or an empty value turns it off; other values are ignored with a warning. |
| `idle-session-check-interval` | `u64` (seconds) | No | `30` | How often idle sessions are checked. Values up to `5` count as `30`. |
| `idle-session-timeout` | `u64` (seconds) | No | `30` | How long a session may stay idle before it is closed. Values up to `5` count as `30`. |
| `min-idle-session` | `u64` | No | `0` | Idle sessions to keep after the timeout. |

## Example

```yaml
proxies:
  - name: anytls-node
    type: anytls
    server: anytls.example.com
    port: 443
    password: "your-anytls-password"
    sni: anytls.example.com
    udp: true
```
