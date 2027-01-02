# AnyTLS 出站（`type: anytls`）

- **编译特性**：全平台内置。
- **`connect-via`**：支持 TCP 与 UDP。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `password` | `string` | 是 | — | AnyTLS 密码。 |
| `sni` | `string` | 否 | `server` | TLS SNI。 |
| `alpn` | `list[string]` | 否 | `["h2", "http/1.1"]` | TLS ALPN 列表。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `udp` | `bool` | 否 | `false` | 是否通过 UoT v2 启用 UDP 转发。v0.14.1 之后的版本支持[全锥形](../../guides/faq.md#udp-full-cone)。 |
| `tls-cert`、`tls-key` | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |
| `fingerprint` | `string` | 否 | 无 | 服务端证书的 SHA-256 十六进制指纹（可带冒号）。只接受这张证书，证书可以是自签名的。 |
| `client-fingerprint` | `string` | 否 | 无 | 让 TLS ClientHello 看起来像浏览器。`chrome`、`edge`、`android`、`360`、`qq`、`random`、`randomized` 都模拟 Chrome；`none` 或空值表示关闭，其他值会打印警告并忽略。 |
| `idle-session-check-interval` | `u64`（秒） | 否 | `30` | 检查空闲会话的间隔。不大于 `5` 的值按 `30` 处理。 |
| `idle-session-timeout` | `u64`（秒） | 否 | `30` | 会话空闲多久后关闭。不大于 `5` 的值按 `30` 处理。 |
| `min-idle-session` | `u64` | 否 | `0` | 超时后仍保留的空闲会话数。 |

## 配置示例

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
