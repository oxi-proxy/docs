# TUN 虚拟网卡透明代理

ClashRS 内置用户态 Rust 网络协议栈（`smoltcp` / `watfaq_netstack`），可在 Windows、Linux、macOS、FreeBSD、Android、iOS、tvOS 与 OpenHarmony（`ohos`）上提供三层 TUN 透明代理能力。

需编译启用 `tun` 特性（默认 `standard` 构建已包含）。

## 原生模式与 Mihomo 兼容模式

只要 `tun` 配置块中出现以下任意一项，ClashRS 就会自动进入 **Mihomo 兼容（共享配置）转换模式**：

- 设置了 `stack`、`dns-mode`、`auto-detect-interface` 或 `auto-route` 中任一字段；
- `route-address` 或 `route-exclude-address` 非空。

仅设置 `strict-route: true` **不会**触发共享配置默认值。

两种模式的默认值差异如下：

| YAML 字段 | 原生模式默认值 | Mihomo 兼容模式默认值 |
| --- | --- | --- |
| `gateway` | `198.18.0.1/24` | 启用 `tun.enable`、`tun.stack` 且 `dns.fake-ip-range` 非空时为 `<fake-ip-range network + 1>/30`，否则 `198.18.0.1/24` |
| `gateway-v6` | `dns.fake-ip-range6` 激活时自动推导（Apple 平台除外），否则为无 | `dns.fake-ip-range6` 激活时自动推导（Apple 平台除外）；否则当顶层 `ipv6: true` 时默认 `fdfe:dcba:9876::1/126` |
| `auto-route` | `true` | `true` |
| `auto-detect-interface` | `true`（省略时） | `true` |
| `dns-hijack` | 关闭 | `["any:53"]`（仅当 `dns.enable: true` 时）+ TUN 子网 DNS 主机地址 |
| `dns-mode` | 无 | `""`（`Auto`：在非 macOS 平台上同时启用自动路由和 DNS 劫持时为 `hijack`，否则为 `disabled`） |

## `tun` 全部字段

| YAML 键名 | 别名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `enable` | — | `bool` | `false` | 是否启用 TUN 入站。 |
| `device-id` | `device-url`、`device` | `string` | `"utun1989"` | 设备标识：`fd://<N>`（Unix 已打开文件描述符）、`dev://<NAME>`（Windows 支持 `dev://NAME?guid=<uuid>`）或裸名称 `<NAME>`。 |
| `stack` | — | `mips` \| `system` \| `gvisor` \| `mixed` | 无 | Mihomo 兼容字段；运行时统一使用内置 Rust 协议栈（`watfaq_netstack`）。 |
| `dns-mode` | — | `""`（`Auto`）\| `disabled` \| `native` \| `hijack` | 无（Mihomo 模式默认 `Auto`） | 控制 TUN 网卡 DNS 配置与 WFP DNS 阻断（Windows 上生效显著）；`native`/`hijack` 要求已启用 DNS 与 TUN DNS 拦截（见下方说明）。 |
| `auto-detect-interface` | — | `bool` | `true`（省略时） | 省略或 `true` 时开启出站网卡探测与网络变更监听（未设顶层 `interface` 时）；`false` 同时禁用（见下方说明）。 |
| `strict-route` | — | `bool` | `false` | 严格防泄漏路由（仅当 `auto-route` 为 `true` 时生效）。目前在 Windows 上通过 WFP 实现；单独设置此项不会触发共享配置默认值。 |
| `auto-redirect` | — | `bool` | `false` | Mihomo 兼容字段；**Linux 开启 TUN 时设为 `true` 返回 `InvalidConfig`**（无 redirect 后端），其他平台忽略。 |
| `exclude-interface` | — | `list[string]` | `[]` | **仅 Windows 编译存在的兼容字段**（运行时不做过滤）；非 Windows 平台不存在此字段。 |
| `gateway` | — | IPv4 CIDR | `198.18.0.1/24`（`tun.enable` + `stack` + 非空 `fake-ip-range` 时为 `<fake-ip-range network + 1>/30`） | TUN 接口 IPv4 地址与网段。 |
| `gateway-v6` | — | IPv6 CIDR | 由 `dns.fake-ip-range6` 推导（非 Apple），或 `fdfe:dcba:9876::1/126`（Mihomo + `ipv6: true`），否则无 | TUN 接口 IPv6 地址与网段（配置即启用 TUN IPv6）；省略时按规则推导，且不可落入 `fake-ip-range6` 租约范围（见下方说明）。 |
| `routes` | — | `list[CIDR]` | 无 | 原生模式下的自定义路由网段列表。当 `auto-route: true` 时，会先将 `routes` 合并进纳入网段，再扣除 `route-exclude-address`。 |
| `route-all` | — | `bool` | `false` | 原生模式下的全流量接管开关（仅在 `auto-route: false` 时生效）。 |
| `auto-route` | — | `bool` | **`true`**（原生与 Mihomo 模式均默认） | 自动安装系统路由；显式设 `false` 可仅使用原生 `route-all` / `routes`（仍会触发共享配置默认值，详见下方说明）。 |
| `route-address` | — | `list[CIDR]` | `[]` | 纳入 TUN 的目标网段（需 `auto-route: true`）；若为空且设置了 `route-exclude-address`，默认从 `0.0.0.0/0`（及 IPv6 `::/0`）开始拆分。 |
| `route-exclude-address` | — | `list[CIDR]` | `[]` | 从接管网段中排除的 CIDR 列表（需 `auto-route: true`），内部自动做子网拆分。 |
| `mtu` | — | `u16` | Windows `65535`，其他平台 `1500` | TUN 接口 MTU。 |
| `so-mark` | — | [`SocketMark`](types.md#socketmark) | Linux 回退顺序：`tun.so-mark` -> `routing-mark` -> `route-table`（`2468`） | Linux / Android 策略路由防环标记（Linux `auto-route: true` 全路由模式下按上述顺序回退）。 |
| `route-table` | — | `u32` | `2468` | Linux 策略路由表编号（同时作为 `so-mark` 最终回退值）；FreeBSD 上用作 bypass FIB 编号。 |
| `dns-hijack` | — | `bool` 或 `list[string]` | 原生关闭 / Mihomo `["any:53"]`（仅当 `dns.enable: true`） | TUN 内 DNS 劫持规则，详见下文。 |

### 关键字段联动说明

- **`gateway-v6` 推导顺序**：省略时按以下顺序推导：（1）当 `tun.enable`、`dns.enable`、`dns.ipv6`、`enhanced-mode: fake-ip` 与 `fake-ip-range6` 均已设置时，推导为 `<fake-ip-range6 network + 1>/<prefix_len>`（Apple 平台除外）；（2）否则在共享配置模式且顶层 `ipv6: true` 时默认 `fdfe:dcba:9876::1/126`。若显式设置的 `gateway-v6` 位于 `fake-ip-range6` 的可分配租约范围内，会报 `InvalidConfig`。
- **`auto-route: false` 与 `dns-hijack` / `dns-mode`**：显式设置 `auto-route: false` 仍会触发共享配置默认值——在 `dns.enable: true` 且省略 `dns-hijack` 时默认劫持 `any:53`，如需关闭请显式设置 `dns-hijack: false`。只要 `tun.enable: true` 且未启用 DNS 或 TUN DNS 拦截，将 `dns-mode` 设为 `native` 或 `hijack` 就会返回 `InvalidConfig`（关闭劫持时请同步改为 `dns-mode: disabled`）。
- **网络变更监听（`auto-detect-interface`）**：所有模式下启用（且未显式设置顶层 `interface`）时，macOS、Windows（事件驱动的 `NotifyRouteChange2` / `NotifyIpInterfaceChange` / `NotifyUnicastIpAddressChange`）与 Linux（rtnetlink）均会监听默认路由与网络变化，自动重选出站网卡、重建 TUN 协议栈并重连 DNS 上游。

### `dns-hijack` 两种写法差异

- **布尔值（`true` / `false`）**：设为 `true` 仅劫持 **UDP 53 端口**（不劫持 TCP 53）。
- **列表（如 `["any:53", "tcp://1.1.1.1:53"]`）**：剥离可选的 `scheme://` 前缀后**同时匹配 TCP 与 UDP**；支持 `any:<port>` 或 `IP:port`（IPv6 需方括号如 `[::1]:53`），且自动附加 IPv4（如 `198.18.0.2:53`）与 IPv6（设置 `gateway-v6` 时）的 TUN 子网 DNS 主机地址。

!!! note "未定义的 Mihomo TUN 字段"
    `inet4-address` 与 `inet6-address` 不存在，请改用 `gateway` 与 `gateway-v6`。`endpoint-independent-nat`、`gso`、`udp-timeout`、`include-uid`、`exclude-uid`、`include-package`、`exclude-package` 等字段也未实现。

## 各平台注意事项

=== "Windows"

    - 需要**管理员权限**运行。
    - **Wintun** 在 Windows MSVC（`x86`、`x64`、`ARM64`）TUN 构建中**自动内嵌**；非 MSVC Windows 构建通过 `tun-rs` 动态加载 `wintun.dll`。
    - 默认 MTU 为 `65535`；可通过 `dev://ClashRS?guid=<uuid>` 固定适配器 GUID（否则基于名称按 UUIDv5 确定性生成以复用适配器）。
    - 全路由模式安装 `/1` 拆分路由（`0.0.0.0/1`、`128.0.0.0/1`，开启 IPv6 时加 `::/1`、`8000::/1`），并为自动路由的 TUN 适配器设置**接口跃点数（metric）为 `0`**，使 Windows 优先通过 TUN 发起 DNS 查询。
    - 通过事件驱动的 IP Helper API（`NotifyRouteChange2`、`NotifyIpInterfaceChange`、`NotifyUnicastIpAddressChange`）监听网络变化，自动重选出站网卡、重建 TUN 协议栈并重连 DNS 上游。
    - 开启 `strict-route: true` 且 `auto-route: true` 时，会安装会话作用域的 **WFP（Windows Filtering Platform）** 过滤规则：
        - 放行 ClashRS 进程与 TUN 流量；
        - 只要**启用了 TUN DNS 拦截**（`native`、`hijack` 或旧版 `dns-hijack`），即阻断非 TUN 的 **TCP 与 UDP 53 端口**（包括局域网或 `route-exclude-address` 目标，同时保持回环地址 DNS 可达）；
        - 若未设置 `gateway-v6`，阻断非 TUN 的出站 IPv6，但仍放行回环（`::1`）、链路本地、唯一本地（ULA）、显式 IPv6 `route-exclude-address` 网段及本地协议（ICMPv6 NDP、DHCPv6、MLD、mDNS）。

=== "Linux"

    - 需要 `root` 或 `CAP_NET_ADMIN` 权限。TUN 路由管理与网络变更监听均**直接使用 rtnetlink**（运行时无需外部 `ip` / `iproute2` 命令）。
    - 全路由模式（`auto-route: true`）使用策略路由表（`route-table`，默认 `2468`）防环，`so-mark` 按 `tun.so-mark` -> 顶层 `routing-mark` -> `tun.route-table`（默认 `2468`）的顺序回退。
    - 新建设备时尝试开启 `IFF_VNET_HDR` TUN offload（TSO/USO），不支持时自动回退。
    - **当 `tun.enable: true` 且 `auto-redirect: true` 时直接返回 `InvalidConfig` 错误。**

=== "macOS"

    - 命名设备名**必须以 `utun` 开头**（如 `utun1989`）。
    - 全路由模式安装 `/1` 路由并通过 `-ifscope <default_iface>` 绕过物理网卡防止回环，同时监听默认路由与网络变化以重选出站网卡、重建 TUN 协议栈并重连 DNS 上游。
    - `dns-mode: ""`（自动模式）在 macOS 上解析为 `disabled`（不会自动改写系统 DNS）。
    - Apple 平台不会根据 `dns.fake-ip-range6` 自动推导 `gateway-v6`。

=== "FreeBSD"

    - 采用多路由表（`setfib(2)` + `net.fibs`）：FIB 0 默认路由指向 TUN，ClashRS 进程切入 bypass FIB（编号取 `route-table`），并将状态持久化至临时文件以支持崩溃重启自愈。

=== "Android、iOS、tvOS 与 OpenHarmony"

    - **仅支持 `fd://<N>`**（传入命名设备会直接报错）。
    - 路由由宿主 VPN 服务（`VpnService`、`NEPacketTunnelProvider` 或 OpenHarmony `VpnConnection.protectProcessNet()`）负责管理。
    - **iOS、tvOS 与 OpenHarmony（`ohos`）**不会自动探测出站网卡或监听网络变化，由宿主 VPN 服务 / OpenHarmony `VpnConnection.protectProcessNet()` 负责防环。
    - 如需通过 C ABI 嵌入 ClashRS 并从移动端 VPN 扩展传入 `fd://<N>`，请参阅 [FFI 与移动端集成](../development/ffi-integration.md)。

## 配置示例

=== "Mihomo 风格（桌面端推荐）"

    ```yaml
    ipv6: true

    dns:
      enable: true
      ipv6: true
      enhanced-mode: fake-ip
      fake-ip-range: 198.18.0.1/16
      default-nameserver:
        - 223.5.5.5
        - 8.8.8.8
      nameserver:
        - https://1.1.1.1/dns-query

    tun:
      enable: true
      stack: mixed
      auto-route: true
      auto-detect-interface: true
      strict-route: true
      dns-hijack:
        - any:53
      route-exclude-address:
        - 192.168.0.0/16
        - 10.0.0.0/8
    ```

=== "Linux 网关原生风格"

    ```yaml
    routing-mark: 6666

    tun:
      enable: true
      device-id: "dev://utun1989"
      gateway: 198.18.0.1/24
      auto-route: false # 关闭默认的 auto-route: true，仅使用原生 route-all / routes
      route-all: true
      route-table: 2468
      so-mark: 6666
      dns-hijack:
        - any:53
    ```
