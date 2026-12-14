# 透明代理入站（TProxy 与 Redir）

除 [TUN](../tun.md) 之外，ClashRS 还支持基于内核转发的 **TProxy**（TCP + UDP）与 **Redir**（TCP）透明代理入站。

## TProxy 入站（`type: tproxy`）

- **支持平台**：**仅 Linux 与 Android**（其他平台启用时会打印警告并跳过）。
- **编译特性**：`tproxy`（默认 `standard` 构建已启用）。
- **传输层**：TCP 与 UDP（依赖 `IP_TRANSPARENT`）。
- **类型别名**：同时支持 `type: tproxy` 与 `type: t-proxy`。

### 独有字段

除通用监听器字段（`name`、`listen`、`port`、`allow-lan`、`fw-mark`）外：

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `udp` | `bool` | `true` | 配置字段兼容；运行时 `TproxyInbound` 始终处理 UDP。 |
| `dns-hijack` | `bool` | `true` | 是否劫持经由 TProxy 的 UDP DNS 流量交由内置 DNS 解析。 |

=== "命名监听器（局域网网关推荐）"

    ```yaml
    listeners:
      - name: tproxy-in
        type: tproxy
        listen: 0.0.0.0
        port: 7893
        allow-lan: true # 仅对 tproxy-in 放开局域网接入
        udp: true
        dns-hijack: true
        fw-mark: 6666
    ```

=== "顶层端口简写"

    ```yaml
    tproxy-port: 7893
    allow-lan: true # 会同时放开所有顶层简写端口（含 mixed-port）的局域网接入
    routing-mark: 6666
    ```

!!! warning "`tproxy` 强制校验 `allow-lan`（破坏性变更）"
    `tproxy` 在 TCP 与 UDP 上均强制校验 `allow-lan`。当 `allow-lan: false`（默认）时，仅接受本机自身发出的流量。

    将 ClashRS 用作**局域网网关**时，建议改用上方的命名监听器 `tproxy-in`，同时删除顶层 `tproxy-port`，避免自动生成的 `TPROXY-IN` 与 `tproxy-in` 争用同一端口。顶层保留 `allow-lan: false`，仅在 `tproxy-in` 上设置 `allow-lan: true`。

    顶层 `allow-lan: true` 会将所有简写监听器（含 `mixed-port`、`port` 和 `socks-port`）一并开放给局域网。使用此设置前请先配置 `authentication`。

!!! tip "Linux 路由防环与自环保护"
    - 务必配置顶层 `routing-mark`（或 `fw-mark`），并在 `iptables` / `nftables` 的 `TPROXY` 规则中跳过带有该标记的数据包，避免 ClashRS 自身发出的出站流量再次回流至 `tproxy-port`。
    - **内置自环保护**：`tproxy`（TCP 与 UDP，在 DNS 劫持之后检查）和 `redir`（TCP）会自动丢弃目标为监听器自身绑定端口且目标地址为本机任意网卡地址、回环地址或 IPv4 子网广播地址的连接。

## Redir 入站（`type: redir`）

- **支持平台**：**仅 Linux**（依赖 `SO_ORIGINAL_DST` / `IP6T_SO_ORIGINAL_DST`）。
- **编译特性**：`redir`（默认 `standard` 构建已启用）。
- **传输层**：仅 TCP。
- **独有字段**：除通用监听器字段外无额外字段。

=== "顶层端口简写"

    ```yaml
    redir-port: 7892
    routing-mark: 6666
    ```

=== "命名监听器"

    ```yaml
    listeners:
      - name: redir-in
        type: redir
        listen: 0.0.0.0
        port: 7892
        allow-lan: true
        fw-mark: 6666
    ```
