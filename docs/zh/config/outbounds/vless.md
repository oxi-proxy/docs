# VLESS 出站（`type: vless`）

- **编译特性**：全平台内置。
- **`connect-via` / `dialer-proxy`**：支持 TCP 与 UDP。
- **mTLS**：支持通过成对的 `tls-cert` 与 `tls-key` 配置客户端证书（仅非 REALITY 普通 TLS 生效）。

共享传输层配置块（`ws-opts`、`h2-opts`、`grpc-opts`、`xhttp-opts`、`reality-opts`）的完整字段请参阅 [通用类型与传输层](../types.md#ws-opts)。

## 字段

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | `dialer-proxy` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `uuid` | — | `string` | 是 | — | 标准 UUID。 |
| `udp` | — | `bool` | 否 | `true` | 是否启用 UDP 转发。 |
| `packet-encoding` | — | `"xudp"` \| `"none"` | 否 | `"xudp"` | UDP 包的发送方式，v0.14.1 之后的版本可用。`xudp` 用一条流承载所有目标，支持[全锥形](../../guides/faq.md#udp-full-cone)。服务端不支持时设为 `none`。 |
| `tls` | — | `bool` | 否 | `false` | 是否启用普通 TLS（若同时设置了 `reality-opts`，则走 REALITY）。 |
| `skip-cert-verify` | — | `bool` | 否 | `false` | 是否跳过证书校验。 |
| `fingerprint` | — | `string` | 否 | 无 | 服务端证书的 SHA-256 十六进制指纹（可带冒号）。只接受这张证书，证书可以是自签名的。仅在 `tls: true` 且没有 `reality-opts` 时有效。 |
| `server-name` | `servername` | `string` | 否 | `ws-opts.headers.Host` → `xhttp-opts.host` → `server`（REALITY 回退至 `server`） | TLS / REALITY SNI。 |
| `network` | — | `"tcp"` \| `"ws"` \| `"h2"` \| `"grpc"` \| `"xhttp"` \| `"splithttp"` | 否 | `"tcp"` | 底层传输协议。 |
| `ws-opts` | — | [`WsOpt`](../types.md#ws-opts) | `network: ws` 时必填 | 无 | WebSocket 配置。 |
| `h2-opts` | — | [`H2Opt`](../types.md#h2-opts) | `network: h2` 时必填 | 无 | HTTP/2 配置。 |
| `grpc-opts` | — | [`GrpcOpt`](../types.md#grpc-opts) | `network: grpc` 时必填 | 无 | gRPC 配置。 |
| `xhttp-opts` | `splithttp-opts` | [`XhttpOpt`](../types.md#xhttp-opts) | `xhttp`/`splithttp` 时可选 | 默认 `XhttpOpt` | XHTTP / SplitHTTP 配置。 |
| `reality-opts` | — | [`RealityOpt`](../types.md#reality-opts) | 否 | 无 | 启用 TLS REALITY（`public-key` 必填，`short-id` 可选，默认 `""`）。 |
| `flow` | — | `string` | 否 | 无 | 仅识别 `"xtls-rprx-vision"`（仅对 TCP 流生效，UDP 不启用 Vision）。 |
| `client-fingerprint` | — | `string` | 否 | 无 | 让 TLS ClientHello 看起来像浏览器。`chrome`、`edge`、`android`、`360`、`qq`、`random`、`randomized` 都模拟 Chrome；`none` 或空值表示关闭，其他值会打印警告并忽略。对 TLS 和 REALITY 都有效。 |
| `tls-cert`、`tls-key` | — | `string` | 否 | 无 | 成对的 mTLS 证书与私钥（仅非 REALITY 普通 TLS 生效）。 |

## 配置示例

=== "VLESS + REALITY + Vision"

    ```yaml
    proxies:
      - name: vless-reality
        type: vless
        server: reality.example.com
        port: 443
        uuid: "00000000-0000-0000-0000-000000000000"
        udp: true
        tls: true
        flow: xtls-rprx-vision
        servername: www.example.org
        reality-opts:
          public-key: "REPLACE_WITH_32BYTE_URLSAFE_BASE64_KEY"
          short-id: "0123456789abcdef"
    ```

=== "VLESS + XHTTP"

    ```yaml
    proxies:
      - name: vless-xhttp
        type: vless
        server: xhttp.example.com
        port: 443
        uuid: "00000000-0000-0000-0000-000000000000"
        udp: true
        tls: true
        servername: xhttp.example.com
        network: xhttp
        xhttp-opts:
          path: /xhttp
          host: xhttp.example.com
          x-padding-bytes: "100-1000"
    ```
