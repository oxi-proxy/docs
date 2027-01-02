# Trojan Outbound (`type: trojan`)

- **Feature**: Built-in (all platforms).
- **`connect-via` / `dialer-proxy`**: TCP + UDP supported.
- **mTLS**: Supported via paired `tls-cert` and `tls-key`.

For transport block details (`ws-opts`, `grpc-opts`), see [Common Types & Transports](../types.md#ws-opts).

## Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `password` | `string` | Yes | — | Trojan password. |
| `sni` | `string` | No | `server` | TLS SNI. |
| `alpn` | `list[string]` | No | `["http/1.1"]` for `ws`; `["h2", "http/1.1"]` otherwise | TLS ALPN protocols. |
| `skip-cert-verify` | `bool` | No | `false` | Skip TLS certificate verification. |
| `fingerprint` | `string` | No | `None` | SHA-256 of the server certificate in hex (colons allowed). The connection is accepted only with this certificate, which may be self-signed. |
| `udp` | `bool` | No | `false` | Enable UDP relay (replies preserve the server-reported source address, including IPv4 unmapping on dual-stack servers). |
| `network` | `"tcp"` \| `"ws"` \| `"grpc"` | No | `"tcp"` | Optional underlying transport (`"tcp"` uses native TLS/TCP). |
| `ws-opts` | [`WsOpt`](../types.md#ws-opts) | When `network: ws` | `None` | WebSocket transport options. |
| `grpc-opts` | [`GrpcOpt`](../types.md#grpc-opts) | When `network: grpc` | `None` | gRPC transport options. |
| `tls-cert`, `tls-key` | `string` | No | `None` | Paired mTLS client certificate and private key. |

## Example

```yaml
proxies:
  - name: trojan-grpc
    type: trojan
    server: trojan.example.com
    port: 443
    password: "your-password"
    sni: trojan.example.com
    udp: true
    network: grpc
    grpc-opts:
      grpc-service-name: "trojan-service"
```
