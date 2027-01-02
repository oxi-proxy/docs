# Trojan 出站（`type: trojan`）

- **编译特性**：全平台内置。
- **`connect-via` / `dialer-proxy`**：支持 TCP 与 UDP。
- **mTLS**：支持通过成对的 `tls-cert` 与 `tls-key` 配置客户端证书。

共享传输层配置块（`ws-opts`、`grpc-opts`）的完整字段请参阅 [通用类型与传输层](../types.md#ws-opts)。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `password` | `string` | 是 | — | Trojan 密码。 |
| `sni` | `string` | 否 | `server` | TLS SNI。 |
| `alpn` | `list[string]` | 否 | `ws` 时为 `["http/1.1"]`，其余为 `["h2", "http/1.1"]` | TLS ALPN 列表。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `fingerprint` | `string` | 否 | 无 | 服务端证书的 SHA-256 十六进制指纹（可带冒号）。只接受这张证书，证书可以是自签名的。 |
| `udp` | `bool` | 否 | `false` | 是否启用 UDP 转发（回包保留服务端回报的源地址，并在双栈服务端场景下自动解除 IPv4 映射）。 |
| `network` | `"tcp"` \| `"ws"` \| `"grpc"` | 否 | `"tcp"` | 可选底层传输协议（`"tcp"` 为原生 TLS/TCP）。 |
| `ws-opts` | [`WsOpt`](../types.md#ws-opts) | `network: ws` 时必填 | 无 | WebSocket 配置。 |
| `grpc-opts` | [`GrpcOpt`](../types.md#grpc-opts) | `network: grpc` 时必填 | 无 | gRPC 配置。 |
| `tls-cert`、`tls-key` | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

## 配置示例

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
