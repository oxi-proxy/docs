# TUIC 出站（`type: tuic`）

基于 Wind TUIC 与 Quinn 实现的 TUIC v5（QUIC）出站协议。

- **编译特性**：`tuic`（默认 `standard` 构建已启用）。
- **UDP**：始终支持（可选 `native` datagram 或 `quic` stream 模式）。
- **`connect-via`**：允许解析但运行时忽略（QUIC 直连）。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port` | 通用字段 | 是 | — | 标准出站选项。 |
| `uuid` | UUID 字符串 | 是 | — | TUIC v5 UUID。 |
| `password` | `string` | 是 | — | TUIC v5 密码。 |
| `ip` | `string` | 否 | 无 | 覆盖 `server` 的 DNS 解析结果。 |
| `sni` | `string` | 否 | `server` | TLS SNI。 |
| `disable-sni` | `bool` | 否 | `false` | 握手时不发送 SNI。 |
| `alpn` | `list[string]` | 否 | `["h3"]` | TLS ALPN 列表。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `udp-relay-mode` | `"native"` \| `"quic"` | 否 | `"native"` | 大小写不敏感；未知字符串回退为 `"quic"`。 |
| `congestion-controller` | `"bbr"` \| `"bbr3"` \| `"bbr1"` \| `"cubic"` \| `"new_reno"`（`"newreno"`） | 否 | `"bbr"` | QUIC 拥塞控制算法（大小写不敏感）。v0.14.1 之后的版本中 `bbr` 即 BBRv3，`bbr1` 选用旧的 BBRv1。 |
| `reduce-rtt` | `bool` | 否 | `false` | 启用 QUIC 0-RTT 握手。 |
| `fast-open` | `bool` | 否 | `false` | 与 `reduce-rtt` 取逻辑或（`reduce-rtt || fast-open`）。 |
| `heartbeat-interval` | `u64`（毫秒） | 否 | `3000` | 心跳间隔。 |
| `request-timeout` | `u64`（毫秒） | 否 | `4000` | 握手与请求超时。QUIC 空闲超时为 `heartbeat-interval` 的两倍，至少 30 秒。 |
| `max-open-stream` | `u64` | 否 | `32` | 单条 QUIC 连接最大并发流数。 |
| `gc-interval` | `u64`（毫秒） | 否 | `3000` | UDP 分片 GC 间隔。 |
| `gc-lifetime` | `u64`（毫秒） | 否 | `15000` | UDP 分片最大存活时间。 |
| `send-window` | `u64`（字节） | 否 | `16777216`（16 MiB） | QUIC 发送窗口。 |
| `receive-window` | `u64`（字节） | 否 | `8388608`（8 MiB） | QUIC 接收窗口。 |
| `max-udp-relay-packet-size` | `u64` | 否 | `1500` | 兼容保留字段（运行时未使用）。 |
| `tls-cert`、`tls-key` | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

## 配置示例

```yaml
proxies:
  - name: tuic-v5
    type: tuic
    server: tuic.example.com
    port: 8443
    uuid: "00000000-0000-0000-0000-000000000000"
    password: "your-tuic-password"
    sni: tuic.example.com
    alpn:
      - h3
    udp-relay-mode: native
    congestion-controller: bbr3
    reduce-rtt: true
```
