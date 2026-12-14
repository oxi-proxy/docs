# Hysteria2 出站（`type: hysteria2`）

- **编译特性**：全平台内置。
- **UDP**：由服务端认证响应头 `Hysteria-UDP` 动态决定（建连前默认 `true`）。
- **`connect-via`**：配置结构不含该字段。可作为 `relay` 代理组的**第一跳**，但不能作为后续跳被拨号。

## 字段

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name` | — | `string` | 是 | — | 全局唯一节点名。 |
| `server` | — | `string` | 是 | — | 服务器域名或 IP。 |
| `port` | — | `u16` | 是 | — | 主 UDP 端口。 |
| `password` | — | `string` | 是 | — | Hysteria2 认证密码。 |
| `skip-cert-verify` | — | `bool` | 否 | `false` | 是否跳过 TLS 证书链校验（即使设为 `true`，握手签名校验在启用 `fingerprint` 固定校验时仍会执行）。 |
| `up` | — | [`Bandwidth`](../types.md#bandwidth) | 否 | `0`（未设置） | 上行带宽上限（Mbps 或如 `"50 Mbps"`、`"5 MBps"`）；`up > 0` 且服务端返回固定 `Hysteria-CC-RX` 时启用 Brutal，否则 BBR（见下）。 |
| `down` | — | [`Bandwidth`](../types.md#bandwidth) | 否 | `0`（未设置） | 下行带宽上限（接受整数/数字字符串表示 Mbps，或带单位的速率字符串如 `"50 Mbps"`、`"5 MBps"`），在认证阶段作为 `Hysteria-CC-RX`（字节/秒）通告给服务端。 |
| `ports` | — | `string` | 否 | 无 | 端口跳跃范围/列表（如 `"20000-30000,40000"`）。 |
| `hop-interval` | `hop_interval` | `u64`（秒） | 否 | `30` | 端口跳跃间隔。 |
| `obfs` | — | `"salamander"` | 否 | 无 | 混淆类型；设置时 `obfs-password` 必填。 |
| `obfs-password` | — | `string` | 设置 `obfs` 时必填 | 无 | Salamander 混淆密码。 |
| `sni` | — | `string` | 否 | `server` | TLS SNI；省略或设为 `""` 时回退至 `server`（包括 IP 字面量）。 |
| `alpn` | — | `list[string]` | 否 | `["h3"]` | TLS ALPN 列表。 |
| `fingerprint` | — | `string` | 否 | 无 | 服务端证书 SHA-256 十六进制指纹固定（支持冒号与大写，`""` 视为未设置）；无需受信任 CA，仍校验握手签名。 |
| `udp-mtu` | — | `u32` | 否 | 无 | 自定义 UDP MTU。 |
| `disable-mtu-discovery` | — | `bool` | 否 | `false` | 是否禁用 QUIC PMTU 探测。 |
| `tls-cert`、`tls-key` | — | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

- **Brutal 与 BBR 切换（`up`）**：接受整数/数字字符串（Mbps）或带单位速率字符串（如 `"50 Mbps"`、`"5 MBps"`）。当 `up > 0` 且服务端返回固定数值的 `Hysteria-CC-RX` 时启用 **Brutal** 拥塞控制（服务端返回 `0` 时按 `up` 字节/秒发送，返回非零值时取 `min(server_rx, up)` 字节/秒）；当 `up` 未设置/`0` 或服务端返回 `auto` 时保持默认 **BBR**。
- **证书指纹固定（`fingerprint`）**：命中固定指纹时不要求受信任 CA，且即使 `skip-cert-verify: true` 仍会验证握手签名。

!!! note "仅保留解析、运行时未生效的字段"
    `ca`（会打印警告）、`ca-str` 与 `cwnd` 仅为兼容外部配置而允许解析，当前运行时不会生效。

## 配置示例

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
