# 配置概览与基础设置

ClashRS 使用单个 YAML 配置文件（默认位于工作目录 `-d` 下的 `config.yaml`）。在反序列化之前，ClashRS 会自动展开标准 YAML 锚点与合并键（`<<: *anchor`）。

YAML 语法与反序列化错误会报告精确的行号、列号、指示符（`^`）以及前后各 2 行上下文（包含 `<<: *anchor` 合并键展开位置）。

默认情况下，ClashRS 会静默忽略未知的 YAML 字段，以方便直接加载 Mihomo 或其他 Clash 客户端的配置；如需严格排查字段拼写或不支持的选项，请在命令行加上 `--strict-config`。

## 顶层配置区块

| 配置段 | 说明 | 详细文档 |
| --- | --- | --- |
| 基础与控制字段 | 端口简写、绑定、模式、日志、IPv6、GeoData、`hosts`、`profile`、`experimental`、外部控制 | 本页 |
| `dns` | 内置防污染 DNS、Fake-IP、分流策略与本地 DNS 服务 | [DNS 解析与服务](dns.md) |
| `tun` | 跨平台 TUN 虚拟网卡透明代理 | [TUN 虚拟网卡](tun.md) |
| `listeners` / `tunnels` / `inbound-providers` | 多协议入站监听器与固定端口转发 | [入站代理](inbounds/index.md) |
| `proxies` | 出站代理节点列表 | [出站代理](outbounds/index.md) |
| `plugins` | WebAssembly 出站协议插件（`map[name -> { path }]`，需启用 `plugin` 特性） | [插件出站](outbounds/plugin.md) |
| `proxy-groups` | 手动选择、自动测速、故障转移、负载均衡、链式代理与智能选路 | [代理组](proxy-groups.md) |
| `rules` | 流量分流规则 | [路由规则](rules.md) |
| `proxy-providers` / `rule-providers` | 远程、本地文件及内联节点/规则提供者 | [提供者（Providers）](providers.md) |

## 基础配置项

### 入站端口简写与网络

| YAML 键名 | 别名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `port` | `http_port` | [`Port`](types.md#port) | 无 | HTTP 代理端口（自动映射为监听器 `HTTP-IN`）。 |
| `socks-port` | — | [`Port`](types.md#port) | 无 | SOCKS5 代理端口，默认开启 UDP（映射为 `SOCKS-IN`）。 |
| `mixed-port` | — | [`Port`](types.md#port) | 无 | HTTP + SOCKS5 混合端口，默认开启 UDP（映射为 `MIXED-IN`）。 |
| `redir-port` | — | [`Port`](types.md#port) | 无 | Linux TCP Redirect 透明代理端口（需 `redir` 特性，映射为 `REDIR-IN`）。 |
| `tproxy-port` | — | [`Port`](types.md#port) | 无 | Linux / Android TProxy 透明代理端口（需 `tproxy` 特性，映射为 `TPROXY-IN`）。 |
| `authentication` | — | `list[string]` | `[]` | `http`、`socks`、`mixed` 入站认证凭据，格式为 `"username:password"`（按首个 `:` 拆分，无 `:` 时密码为空）。 |
| `allow-lan` | — | `bool` | `false` | 允许非本机地址接入全部入站（顶层 `tunnels` 简写按监听地址决定，不受此项影响）。详见[入站规则](inbounds/index.md#allow-lan-rules)与[安全模型](../guides/security.md#inbound-allow-lan)。 |
| `disable-keep-alive` | — | `bool` | 桌面/服务端 `false`，Android 与 iOS **`true`** | 禁用 TCP `SO_KEEPALIVE`；为 `false` 时启用保活探测（移动端需显式设 `false`，详见下方说明）。 |
| `bind-address` | — | [`BindAddress`](types.md#bindaddress) | `0.0.0.0`（未修改且 `ipv6: true` 时自动升级为 `::`） | 顶层端口简写的监听地址，支持 `*`、`localhost`、`::`、`[::]` 或具体 IP。 |
| `mode` | — | `rule` \| `global` \| `direct` | `rule` | 路由模式（亦接受首字母大写 `Rule`、`Global`、`Direct`）。 |
| `log-level` | — | `trace` \| `debug` \| `info` \| `warning`（`warn`）\| `error` \| `silent`（`off`） | `info` | 日志输出级别；若环境变量 `RUST_LOG` 有效则由其覆盖。 |
| `unified-delay` | — | `bool` | `false` | 在已建立的 HTTP 连接上执行二次测速，排除握手开销。 |
| `ipv6` | — | `bool` | `false` | 全局 IPv6 开关：将默认 `bind-address` 升为 `::`，控制 DNS IPv6（`config.ipv6 && dns.ipv6`）及 Mihomo TUN 的 `gateway-v6`。 |
| `interface` | `interface-name` | `string` | 无 | 启用 TUN 时的默认物理出站网卡名或 IP 地址。 |
| `routing-mark` | — | [`SocketMark`](types.md#socketmark) | 无 | Linux（及启用 `tproxy` 的 Android）出站 socket 路由标记（`SO_MARK`）。未设 `tun.so-mark` 时由 TUN 继承，DNS 客户端也会继承。 |

!!! note "TCP 保活探测默认参数"
    当 `disable-keep-alive` 为 `false` 时，ClashRS 会自动为 TCP 套接字配置 `SO_KEEPALIVE`：

    - **入站连接**：空闲 `10s`、间隔 `1s`、重试 `3` 次
    - **出站连接**：空闲 `30s`、间隔 `10s`、重试 `6` 次

    Windows 平台不设置重试次数参数。

### 外部控制与 Web 面板

| YAML 键名 | 别名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `external-controller` | — | `string` | 无 | REST API TCP 监听地址（`:9090` 补全为 `127.0.0.1:9090`）；非回环绑定须同时配置 `secret` 与 CORS（见[安全模型](../guides/security.md#external-controller-security)、[REST API](../reference/api.md)）。 |
| `external-controller-ipc` | `external-controller-unix`（Unix）、`external-controller-pipe`（Windows） | `string` | 无 | Unix Domain Socket 路径或 Windows Named Pipe（如 `\\.\pipe\clash-rs`），可与 TCP 同时启用，可被 `--controller-ipc` 覆盖。 |
| `external-ui` | — | `string` | 无 | 外部 Web 面板目录（相对 `-d`），通过 `/ui/` 提供静态文件；为空或不存在时回退至内置面板。 |
| `external-ui-url` | — | `string` | 无 | 当 `external-ui` 为空时自动下载解压的 `.zip`/`.tgz` 地址（支持 `#force=true`、`#_clash_outbound=<name>`）。详见[外置面板](../quick-start/gui.md#external-ui)。 |
| `secret` | — | `string` | 无 | TCP 控制接口鉴权密钥（`Authorization: Bearer <secret>` 或 WebSocket `?token=<secret>`）；IPC 不使用该鉴权。 |
| `external-controller-cors` | — | 对象 | 无 | CORS 策略：`allow-origins`（`list[string]`）与 `allow-private-network`（`bool`，默认 `true`）；显式 `[]` 会覆盖 `cors-allow-origins`。 |
| `cors-allow-origins` | — | `list[string]` | 无 | `external-controller-cors.allow-origins` 的旧版回退字段；仅在 `external-controller-cors.allow-origins` 省略（`None`）时生效。 |
| `mcp` | — | 对象 | `{ enable: true }` | `enable: bool`（默认 `true`）在控制器上为 AI 智能体和面板助手提供 MCP。详见 [MCP 与 AI 助手](../guides/mcp.md)。 |

```yaml
external-controller: 0.0.0.0:9090
secret: "strong-random-secret"
external-controller-cors:
  allow-origins:
    - "https://metacubex.github.io"
    - "http://127.0.0.1:9090"
  allow-private-network: true
```

### GeoData 与静态 Hosts

所有 GeoData 路径均相对 `-d` 解析（受 [安全路径](../guides/security.md#safe-paths) 限制），**仅在显式配置路径时（或 `--compatibility` 模式下自动补全默认路径时）才会加载或自动下载**。

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `mmdb` | `string` | 无（`--compatibility` 下默认 `Country.mmdb`） | 国家 GeoIP MMDB 路径（支持 MaxMind `geoip2::Country` 与 Mihomo `geoip.metadb`），供 `GEOIP` 与 `dns.fallback-filter.geoip` 使用。 |
| `mmdb-download-url` | `string` | `https://github.com/Loyalsoldier/geoip/releases/latest/download/Country.mmdb` | `mmdb` 缺失或调用 `POST /configs/geo` 时使用的下载地址。 |
| `asn-mmdb` | `string` | 无 | ASN MMDB 数据库路径。`IP-ASN` 路由规则依赖此字段（未配置时会记录警告，且 `IP-ASN` 规则永远不会命中）。 |
| `asn-mmdb-download-url` | `string` | `https://git.io/GeoLite2-ASN.mmdb` | `asn-mmdb` 下载地址。 |
| `geosite` | `string` | 无（`--compatibility` 下默认 `geosite.dat`） | GeoSite 数据库路径，供 `GEOSITE` 规则使用。 |
| `geosite-download-url` | `string` 或 `list[string]` | Loyalsoldier `v2ray-rules-dat`（Fastly jsDelivr -> GitHub Releases） | 单个 URL 或按优先级尝试的非空镜像列表；默认镜像列表优先尝试 Fastly jsDelivr（20 秒超时），失败后回退至 GitHub Releases。 |
| `hosts` | `map[域名 -> IP \| list[IP] \| 域名]` | `{}` | 静态映射（需 `dns.use-hosts: true`）。一个域名可以对应单个 IP、IP 列表（[`OneOrMany`](types.md#oneormany)）或另一个域名，内置 `localhost -> 127.0.0.1`。 |

- **`mmdb` 格式细节**：兼容 Mihomo `geoip.metadb` 中的服务标签（如 `TELEGRAM`）；空国家字符串按未命中处理。
- **`hosts` 条目**：列表形式支持双栈映射（例如 `[192.0.2.1, 2001:db8::1]`）；无效条目会打印警告并跳过。

### `profile`

控制工作目录 `-d` 内的本地持久化缓存：

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `store-selected` | `bool` | `true` | 将 `select` 代理组的选择结果持久化至 `cache.db`（`--compatibility` 模式下为 `clash-rs-cache.db`）。 |
| `store-fake-ip` | `bool` | `false` | 是否将 Fake-IP 映射表持久化至磁盘；为 `false` 时使用内存存储，容量按各 Fake-IP 地址池的可分配租约数自动设定，**每个地址族上限为 `262,144`（`1 << 18`）**。 |
| `store-smart-stats` | `bool` | `true` | 每 30 秒持久化 `smart` 代理组评分统计（`false` 时严格遵守，既不加载也不写入）。 |

配置重载前与优雅关闭时会立即刷新 `profile` 缓存，且不会覆盖已禁用的缓存分区。

```yaml
profile:
  store-selected: true
  store-fake-ip: false
  store-smart-stats: true
```

### `experimental`

实验性缓冲区与运行时调优参数：

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `tcp-buffer-size` | `usize`（字节） | `65536`（64 KiB） | TCP 双向转发拷贝缓冲区大小。 |
| `tun-tcp-buffer-size` | `usize`（字节） | `262144`（256 KiB）；iOS 为 `65536`（64 KiB） | 每个 TUN TCP 缓冲区的大小，范围为 16 KiB 到默认值。调小可以省内存，但可能降低吞吐。v0.14.1 之后的版本可用。 |
| `anytls-duplex-buffer-size` | `usize`（字节） | `262144`（256 KiB） | AnyTLS 内部 duplex 管道缓冲区大小。 |
| `anytls-relay-buffer-size` | `usize`（字节） | `32768`（32 KiB） | AnyTLS 中继读缓冲区大小。 |
| `closed-flows-cap` | `usize` | `50` | `/flows` 接口保留的已关闭流环形缓冲区条数上限。 |
| `connection-diagnostics-retention-secs` | `u64`（秒） | `300` | 详细连接诊断信息的保留时间。 |
| `ignore-resolve-fail` | `bool` | `false` | 为兼容配置保留的字段（当前运行时未读取）。 |

## 不支持的 Mihomo / Clash 顶层字段

以下其他 Clash 分支常见的顶层字段在 ClashRS 中**未定义**（普通模式静默忽略，`--strict-config` 下报错）：

- `geodata-mode`、`geodata-loader`、`geox-url`
- `fwmark`（请使用 `routing-mark`）
- `skip-auth-prefixes`、`lan-allowed-ips`、`lan-disallowed-ips`
- `sniffer`、`ntp`、`sub-rules`、`script`、`find-process-mode`、`global-client-fingerprint`、`ebpf`
