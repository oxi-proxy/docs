# 通用类型与传输层选项

本页说明 ClashRS 配置中多处复用的基础数据类型、证书格式以及出站共享传输层配置块。

## 基础数据类型

### `BindAddress` { #bindaddress }

用于顶层 `bind-address` 与 `listeners[].listen`，支持以下写法：

| 取值 | 解析结果 | 说明 |
| --- | --- | --- |
| `"*"` | `0.0.0.0` | 监听所有 IPv4 网卡 |
| `"localhost"` | `127.0.0.1` | IPv4 本机回环 |
| `"::"` 或 `"[::]"` | `::` | 监听所有 IPv6 / 双栈地址 |
| `"127.0.0.1"`、`"192.168.1.10"`、`"::1"` | 对应 IP 字面量 | 任意合法 IPv4 或 IPv6 地址 |

### `Port` { #port }

用于顶层端口简写字段（`port`、`socks-port`、`mixed-port`、`redir-port`、`tproxy-port`），同时接受 YAML 整数（`7890`）或数字字符串（`"7890"`），范围 `0..=65535`。

!!! note
    在 `listeners[]` 与 `proxies[]` 内部，`port` 必须为 YAML 整数（`u16`）。

### `SocketMark` { #socketmark }

32 位无符号整数（`u32`），在 Linux（及启用 `tproxy` 特性的 Android）上通过 `SO_MARK` 生效，其他平台忽略。

- **Linux**：直接设置 `SO_MARK`（设为 `0` 时清除标记）。
- **Android（`socket_mark`）**：校验掩码 `0x7ce0_0000`（仅允许 bits 21–23 与 26–30），应用时按位 OR 到现有 socket 标记。

### `SocksAddr` { #socksaddr }

`host:port` 格式的目标地址（如 `example.com:443`、`192.0.2.53:53`、`[2001:db8::1]:443`），端口不能为 `0`。用于 `tunnels`、`listeners`（`type: tunnel`）以及 `/providers/rules/{name}/match` API。

### `OneOrMany` { #oneormany }

同时接受单个字符串或字符串列表。用于顶层 `hosts`（单个 IP 或 IP 列表）以及 `dns.nameserver-policy`（单个上游或上游列表）。

## 带宽（`Bandwidth`） { #bandwidth }

用于 Hysteria2 的 `up` 与 `down` 带宽限制，内部以字节/秒（`u64`）存储。

支持以下写法：

- **裸整数或纯数字字符串**：按 **Mbps** 解析（例如 `50` 或 `"50"` → 50 Mbps = `6,250,000` B/s）。
- **带单位速率字符串** `<数字>[可选空格]<单位>`：`<单位>` 为 `<前缀>bps`（比特/秒）或 `<前缀>Bps`（字节/秒），**区分大小写**，支持 SI 十进制前缀 `""`、`K`（10³）、`M`（10⁶）、`G`（10⁹）、`T`（10¹²）。

| 示例 | 含义 | 内部值（B/s） |
| --- | --- | --- |
| `50` / `"50"` | 50 Mbps | `6,250,000` |
| `"50 Mbps"` / `"50Mbps"` | 50 Mbps | `6,250,000` |
| `"5 MBps"` | 5 MB/s | `5,000,000` |
| `"800 Kbps"` | 800 kbps | `100,000` |
| `"1 Gbps"` | 1 Gbps | `125,000,000` |
| `"7 Bps"` | 7 B/s | `7` |

小写单位（如 `"50 mbps"`）或缺少 `bps`/`Bps` 的写法（如 `"50 M"`）均会解析失败。

## TLS 证书与私钥（`tls-cert` / `tls-key` / `certificate` / `private-key`） { #tls-certificates }

凡接受 PEM 证书或私钥的配置项（出站 mTLS 的 `tls-cert`/`tls-key`、入站 `anytls`/`hysteria2` 的 `certificate`/`private-key`、`naive` 的 `ca-cert`），均支持两种写法：

1. **文件路径**（相对 `-d` 解析，受 `SafePaths` 校验）；
2. **内联 PEM 文本**（内容包含 `-----BEGIN`，可使用 YAML 多行块 `|`）。

```yaml
tls-cert: |
  -----BEGIN CERTIFICATE-----
  ...
  -----END CERTIFICATE-----
tls-key: |
  -----BEGIN PRIVATE KEY-----
  ...
  -----END PRIVATE KEY-----
```

!!! warning "必须成对配置"
    出站 `tls-cert` 与 `tls-key`（以及入站 `certificate` 与 `private-key`）必须**同时提供**或**同时省略**，仅提供其一会报配置错误。

## 共享出站传输层配置块

### `ws-opts` { #ws-opts }

用于 `trojan`、`vmess`、`vless` 且 `network: ws` 时（必填）。

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `path` | `string` | `""` | WebSocket 握手路径（如 `"/ws"`）。 |
| `headers` | `map[string -> string]` | `{}` | 附加 HTTP 请求头（常见如 `Host`）。 |
| `max-early-data` | `i32` | `0` | 大于 `0` 时启用 WebSocket 0-RTT Early Data。 |
| `early-data-header-name` | `string` | `""` | 携带 Early Data 的请求头名（如 `"Sec-WebSocket-Protocol"`）。 |

### `h2-opts` { #h2-opts }

用于 `vmess`、`vless` 且 `network: h2` 时（必填）。

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `host` | `list[string]` | `[server]` | HTTP/2 `:authority` 主机列表。 |
| `path` | `string` | `""` | HTTP/2 请求路径（如 `"/h2"`）。 |

### `grpc-opts` { #grpc-opts }

用于 `trojan`、`vmess`、`vless` 且 `network: grpc` 时（必填）。

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `grpc-service-name` | `string` | `""` | gRPC 服务名（实际请求路径拼接为 `"/{grpc-service-name}"`）。 |

### `xhttp-opts`（别名 `splithttp-opts`） { #xhttp-opts }

用于 `vmess`、`vless` 且 `network: xhttp` 或 `network: splithttp` 时（可选，省略则全用默认值）。

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `path` | `string` | `"/"` | 请求路径（自动规范化首尾 `/` 并保留 `?query`）。 |
| `host` | `string` | `headers.Host` 或 `server` | 请求 `Host` 头。 |
| `mode` | `string` | `"auto"` | 兼容字段；当前 ClashRS 统一通过 HTTP/2 POST 流传输。 |
| `headers` | `map[string -> string]` | `{}` | 额外请求头（`Host` 与 `Referer` 由内部处理）。 |
| `x-padding-bytes` | `string` | 在 `Referer` query 中随机生成 100..=1000 字节 | 填充规则：`"0"` 或 `"0-0"` 禁用填充；支持 `"min-max"` 范围、固定数字或字面量（显式设置时同时发送 `X-Padding` 头）。 |

!!! note "填充混淆"
    v0.14.1 之后的版本支持 `x-padding-obfs-mode: true`，此时按下列选项发送填充，不再放进 `Referer`。`x-padding-bytes` 必须是 1 到 65535 的长度或范围，默认 `100-1000`。

    | YAML 键名 | 默认值 | 说明 |
    | --- | --- | --- |
    | `x-padding-placement` | `queryInHeader` | `queryInHeader`（请求头里的 URL 查询参数）、`header`、`cookie` 或 `query`。 |
    | `x-padding-key` | `x_padding` | 查询参数或 Cookie 的名字。 |
    | `x-padding-header` | `X-Padding` | `queryInHeader` 与 `header` 使用的请求头名。 |
    | `x-padding-method` | `repeat-x` | `repeat-x` 或 `tokenish`。 |

### `reality-opts` { #reality-opts }

仅用于 `vless` 启用 TLS REALITY（设置后优先于普通 `tls: true`）。

| YAML 键名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `public-key` | `string` | 是 | URL-safe 无填充 Base64 编码的 32 字节 X25519 公钥。 |
| `short-id` | `string` | 否 | 可选十六进制 Short ID（省略或设为 `null` 时默认为空字符串 `""`）。 |
