# 入站监听概览

入站监听器负责接收本地或远端客户端连接，并将流量交由 ClashRS 路由调度器分发。ClashRS 支持五种入站配置方式：

1. **顶层端口简写**（`port`、`socks-port`、`mixed-port`、`redir-port`、`tproxy-port`）
2. **显式命名 `listeners`**：支持多协议、多端口与细粒度控制
3. **顶层 `tunnels`**：固定目标的 TCP / UDP 端口转发
4. **`inbound-providers`**：从本地文件或 HTTP 远程动态加载入站列表
5. **[`tun`](../tun.md)**：跨平台三层虚拟网卡透明代理

## 顶层端口简写映射

顶层端口简写字段（类型 [`Port`](../types.md#port)）会自动转换为命名监听器，并继承顶层 `bind-address`、`allow-lan` 与 `routing-mark`：

| 顶层键名 | 别名 | 生成监听器名 | 入站类型 | 隐式默认参数 | 所需特性 |
| --- | --- | --- | --- | --- | --- |
| `port` | `http_port` | `HTTP-IN` | `http` | — | 内置 |
| `socks-port` | — | `SOCKS-IN` | `socks` | `udp: true` | 内置 |
| `mixed-port` | — | `MIXED-IN` | `mixed` | `udp: true` | 内置 |
| `redir-port` | — | `REDIR-IN` | `redir` | — | `redir`（`standard`） |
| `tproxy-port` | — | `TPROXY-IN` | `tproxy` | `udp: true`、`dns-hijack: true` | `tproxy`（`standard`） |

当 `bind-address` 保持默认值（`0.0.0.0`）且顶层 `ipv6: true` 时，顶层端口简写会自动升级为双栈 `::`。

## 支持的 `listeners` 类型

| 类型 | 传输协议 | 平台 / 编译特性 | 详细文档 |
| --- | --- | --- | --- |
| `http` | TCP | 全平台 / 内置 | [HTTP 与 Mixed](http.md) |
| `mixed` | TCP + SOCKS5 UDP | 全平台 / 内置 | [HTTP 与 Mixed](http.md) |
| `socks` | TCP + UDP（`UDP_ASSOCIATE`） | 全平台 / 内置 | [SOCKS5](socks.md) |
| `tproxy`（或 `t-proxy`） | TCP + UDP | Linux、Android / `tproxy` | [透明代理](transparent.md) |
| `redir` | TCP | Linux / `redir` | [透明代理](transparent.md) |
| `tunnel` | TCP / UDP | 全平台 / 内置 | [端口转发（Tunnel）](tunnel.md) |
| `shadowsocks` | TCP + UDP | 全平台 / `shadowsocks` | [协议入站](protocols.md) |
| `anytls` | TCP + UoT v2 | 全平台 / 内置 | [协议入站](protocols.md) |
| `hysteria2` | QUIC（UDP） | 全平台 / 内置 | [协议入站](protocols.md) |

## `listeners` 通用字段

`listeners` 中的每一项均包含以下公共字段：

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 监听器名称。 |
| `type` | `string` | 是 | — | 入站类型（见上表）。 |
| `listen` | [`BindAddress`](../types.md#bindaddress) | 是 | — | 监听 IP（支持 `*`、`localhost`、`::`、`[::]` 或具体 IP）。 |
| `port` | `u16` | 是 | — | 监听端口（须为整数）。 |
| `allow-lan` | `bool` | 否 | 未设置（继承顶层 `allow-lan`） | 是否允许非本机地址接入（`Option<bool>`），统一作用于全部入站类型；详见[下方规则](#allow-lan-rules)。 |
| `fw-mark` | [`SocketMark`](../types.md#socketmark) | 否 | 无 | Linux / Android 路由标记（写入 `Session.so_mark`）。 |

```yaml
listeners:
  - name: local-mixed
    type: mixed
    listen: 127.0.0.1
    port: 7890
    allow-lan: false
```

### `allow-lan` 校验与作用域 { #allow-lan-rules }

- **统一生效**：所有入站类型（`http`、`socks`、`mixed`、`redir`、`tproxy`、`tunnel`、`shadowsocks`、`anytls`、`hysteria2`）均强制执行 `allow-lan` 检查。
- **本机边界（`false`）**：仅接受来自回环地址或本机任意本地网卡地址发起的连接（本地接口地址缓存 5 秒；IPv6 链路本地地址同时匹配 `scope_id`）。
- **动态继承与显式锁定**：监听器省略 `allow-lan` 时会动态跟随顶层 `allow-lan`——通过 `PATCH /configs` 修改顶层 `allow-lan` 会对所有未显式设置该字段的监听器**即时生效而无需重启端口**；而显式设置了 `allow-lan: true` 或 `allow-lan: false` 的监听器则保持固定不变。
- **`tunnels` 简写例外**：顶层 `tunnels` 简写会按监听地址显式设置 `allow-lan`（非回环为 `true`、回环为 `false`），不受顶层全局 `allow-lan` 开关影响。
- **局域网网关 `tproxy`**：将 `tproxy` 用作局域网网关时，需开启 `allow-lan: true`——建议在命名 `tproxy` 监听器上单独设置，使其他顶层端口简写保持仅本机可访问。另见[入站 `allow-lan` 隔离](../../guides/security.md#inbound-allow-lan)。

### 去重与认证规则

- **加载优先级**：先注册 `listeners`，再注册 `tunnels`，最后注册顶层端口简写。若 `listeners[]` 中的显式条目与顶层端口简写具有相同的 `name`、`type`、`listen` 与 `port`，即使前者单独设置了 `allow-lan`，也由显式 `listeners[]` 条目优先覆盖。完全相同的条目会记录警告并去重（注意 `name` 参与判等，不同名称绑定同一端口会在监听时冲突）。来自 `inbound-providers` 的重复监听器会被忽略，不会覆盖已在运行的监听器。
- **全局 `authentication`**：顶层 `authentication: ["user:pass"]` 统一作用于 `http`、`socks` 和 `mixed` 入站（含顶层简写与 `listeners[]`）。协议入站（`shadowsocks`、`anytls`、`hysteria2`）各自使用自身的 `password` / `users` 进行认证。
- **多用户热更新**：`shadowsocks`、`anytls` 与 `hysteria2` 通过 `inbound-providers` 更新 `users` 时支持原地热更新，无需重启监听端口。详见 [提供者（Providers）](../providers.md#inbound-providers)。
