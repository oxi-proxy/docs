# ShadowQUIC 出站（`type: shadowquic`）

- **编译特性**：`shadowquic`（默认 `standard` 构建已启用）。
- **UDP**：始终支持（默认 QUIC datagram，设 `over-stream: true` 时改用 QUIC stream）。
- **`connect-via`**：运行时忽略。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port` | 通用字段 | 是 | — | 标准出站选项。 |
| `username` | `string` | 是 | — | JLS 用户名。 |
| `password` | `string` | 是 | — | JLS 密码。 |
| `server-name` | `string` | 是 | — | JLS 上游伪装域名（SNI）。 |
| `alpn` | `list[string]` | 否 | `["h3"]` | TLS ALPN 列表。 |
| `initial-mtu` | `u16` | 否 | `1300` | 初始 QUIC MTU（最小 `1200`）。 |
| `min-mtu` | `u16` | 否 | `1290` | 最小 QUIC MTU（最小 `1200`）。 |
| `congestion-control` | 字符串或对象 | 否 | `"bbr"` | `"bbr"`、`"cubic"`、`"new-reno"`、`"bbr3"`，或 `brutal: { ... }` 对象（见下）。 |
| `zero-rtt` | `bool` | 否 | `true` | 是否启用 QUIC 0-RTT。 |
| `over-stream` | `bool` | 否 | `false` | `true` 时通过 QUIC 流转发 UDP，`false` 时使用 QUIC datagram。 |
| `keep-alive-interval` | `u32`（毫秒） | 否 | `0`（禁用） | QUIC 保活间隔。 |
| `gso` | `bool` | 否 | `true` | 是否启用 UDP GSO 分片卸载。 |
| `mtu-discovery` | `bool` | 否 | `true` | 是否启用 QUIC 路径 MTU 探测。 |

`congestion-control` 使用对象形式时，格式为 `brutal: { bandwidth, min-window, cwnd-gain, min-ack-rate, min-sample-count, ack-compensate }`。

## 配置示例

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
