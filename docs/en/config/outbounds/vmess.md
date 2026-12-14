# VMess Outbound (`type: vmess`)

- **Feature**: Built-in (all platforms).
- **`connect-via` / `dialer-proxy`**: TCP + UDP supported.
- **mTLS**: Supported via paired `tls-cert` and `tls-key`.

For transport block details (`ws-opts`, `h2-opts`, `grpc-opts`, `xhttp-opts`), see [Common Types & Transports](../types.md#ws-opts).

## Fields

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | `dialer-proxy` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `uuid` | — | `string` | Yes | — | Standard UUID. |
| `alter-id` | `alterId` | `u16` | Yes | — | Use `0` for AEAD. |
| `cipher` | — | `string` | Recommended | `""` | One of `auto`, `aes-128-gcm`, `chacha20-poly1305`, or `none` (case-insensitive). **Omitting it fails at dial time** with `invalid security` (see note below). |
| `udp` | — | `bool` | No | `true` | Enable UDP relay (uses per-destination associations, up to 256 destinations per client socket). |
| `tls` | — | `bool` | No | `false` | Enable TLS. |
| `skip-cert-verify` | — | `bool` | No | `false` | Skip TLS certificate verification. |
| `server-name` | `servername` | `string` | No | `ws-opts.headers.Host` → `xhttp-opts.host` → `server` | TLS SNI override. |
| `network` | — | `"tcp"` \| `"ws"` \| `"h2"` \| `"grpc"` \| `"xhttp"` \| `"splithttp"` | No | `"tcp"` | Transport protocol (when `tls: true`, ALPN defaults to `["http/1.1"]` for `ws` and `["h2"]` for `h2`/`grpc`/`xhttp`/`splithttp`). |
| `ws-opts` | — | [`WsOpt`](../types.md#ws-opts) | When `network: ws` | `None` | WebSocket options. |
| `h2-opts` | — | [`H2Opt`](../types.md#h2-opts) | When `network: h2` | `None` | HTTP/2 options (malformed values return a config error cleanly). |
| `grpc-opts` | — | [`GrpcOpt`](../types.md#grpc-opts) | When `network: grpc` | `None` | gRPC options (malformed values return a config error cleanly). |
| `xhttp-opts` | `splithttp-opts` | [`XhttpOpt`](../types.md#xhttp-opts) | Optional for `xhttp`/`splithttp` | Default `XhttpOpt` | XHTTP / SplitHTTP options. |
| `tls-cert`, `tls-key` | — | `string` | No | `None` | Paired mTLS client certificate and private key. |

`cipher: auto` selects `aes-128-gcm` on `x86_64`, `aarch64`, and `s390x`, and `chacha20-poly1305` on all other architectures.

## Example

```yaml
proxies:
  - name: vmess-ws-tls
    type: vmess
    server: vmess.example.com
    port: 443
    uuid: "00000000-0000-0000-0000-000000000000"
    alterId: 0
    cipher: auto
    udp: true
    tls: true
    servername: vmess.example.com
    network: ws
    ws-opts:
      path: /ws
      headers:
        Host: vmess.example.com
```
