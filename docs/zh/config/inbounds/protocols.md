# 协议入站（Shadowsocks、AnyTLS、Hysteria2）

ClashRS 可通过 `shadowsocks`、`anytls` 与 `hysteria2` 监听器充当服务端节点。这三类入站均支持多用户凭据（`users`），认证用户名会自动写入会话供 `IN-USER` 路由规则与 `/user-stats` 流量统计使用，且支持通过 [`inbound-providers`](../providers.md#inbound-providers) 在不重启端口的情况下热更新用户列表。

!!! note "`allow-lan` 校验"
    `shadowsocks`、`anytls` 与 `hysteria2` 均强制校验 `allow-lan`。省略 `allow-lan` 时继承顶层 `allow-lan`（默认 `false`）；监听 `0.0.0.0` 或 `::` 对外提供服务的节点必须设置 `allow-lan: true`（在顶层或监听器上配置）。

## 多用户结构（`InboundUser`）

```yaml
users:
  - name: alice
    password: "user-specific-password"
  - name: bob
    password: "another-password"
```

`name` 字段会作为 `inbound_user` 记录到连接会话中，可用于 `IN-USER` 规则与 `GET /user-stats`。

---

## Shadowsocks 入站（`type: shadowsocks`）

- **编译特性**：`shadowsocks`（默认 `standard` 构建已启用）。
- **传输层**：TCP + 可选 UDP（`udp` 默认 `true`）。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `cipher` | `string` | 是 | — | 加密方式，详见 [Shadowsocks 出站支持的加密方式](../outbounds/shadowsocks.md#supported-ciphers)。 |
| `password` | `string` | 是 | — | 单用户密码，或 SS2022 多用户模式下的服务端 PSK。 |
| `udp` | `bool` | 否 | `true` | 是否启用 UDP 转发。 |
| `users` | `list[InboundUser]` | 否 | `[]` | SS2022 多用户 EIH 列表（`password` 为 Base64 用户密钥）。 |

```yaml
listeners:
  - name: ss2022-server
    type: shadowsocks
    listen: 0.0.0.0
    port: 8388
    allow-lan: true
    cipher: 2022-blake3-aes-128-gcm
    password: "BASE64_SERVER_PSK"
    udp: true
    users:
      - name: alice
        password: "BASE64_ALICE_KEY"
```

---

## AnyTLS 入站（`type: anytls`）

- **编译特性**：全平台内置。
- **传输层**：TCP + TLS；UDP 通过 UoT v2 复用在同一连接上传输。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `password` | `string` | 是 | — | 单用户明文密码（仅在 `users` 为空时生效）。 |
| `users` | `list[InboundUser]` | 否 | `[]` | 多用户明文密码列表；非空时替代 `password`，校验阶段会拒绝重复密码。 |
| `certificate` | `string` | 否 | 自动生成 `localhost` 自签证书 | PEM 证书链文件路径或内联 PEM，须与 `private-key` 成对设置或成对省略。 |
| `private-key` | `string` | 否 | 自动生成 `localhost` 自签私钥 | PEM 私钥文件路径或内联 PEM，须与 `certificate` 成对设置或成对省略。 |
| `fallback` | `string` | 否 | 无 | 密码认证失败的 TLS 连接回落转发地址（`host:port`，如本地 Web 服务，用于防主动探测伪装）；未设置时直接丢弃。未认证连接的回落转发在握手超时之外运行，避免主动探测回落流被提前切断。 |

```yaml
listeners:
  - name: anytls-server
    type: anytls
    listen: 0.0.0.0
    port: 8443
    allow-lan: true
    password: "default-password"
    certificate: certs/fullchain.pem
    private-key: certs/privkey.pem
    fallback: 127.0.0.1:80
    users:
      - name: alice
        password: "alice-password"
```

---

## Hysteria2 入站（`type: hysteria2`）

- **编译特性**：全平台内置。
- **传输层**：基于 QUIC（UDP），固定 ALPN `h3` 并通过 HTTP/3（`POST https://hysteria/auth`）鉴权；TCP 走 QUIC 双向流，UDP 走 QUIC datagram。
- **停止行为**：监听器停止时，正在进行中的握手会被干净中止。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `password` | `string` | 是 | — | 单用户明文密码（仅在 `users` 为空时生效）。 |
| `users` | `list[InboundUser]` | 否 | `[]` | 多用户列表（非空时替代 `password`）。 |
| `certificate` | `string` | 否 | 自动生成 `localhost` 自签证书 | PEM 证书链路径或内联 PEM，须与 `private-key` 成对配置。 |
| `private-key` | `string` | 否 | 自动生成 `localhost` 自签私钥 | PEM 私钥路径或内联 PEM，须与 `certificate` 成对配置。 |

```yaml
listeners:
  - name: hy2-server
    type: hysteria2
    listen: 0.0.0.0
    port: 8443
    allow-lan: true
    password: "default-password"
    certificate: certs/fullchain.pem
    private-key: certs/privkey.pem
    users:
      - name: alice
        password: "alice-hy2-password"
```
