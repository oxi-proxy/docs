# 透明代理与网关部署

透明代理在网络层拦截 TCP 与 UDP 流量，使本机应用或局域网设备无需逐个配置 HTTP/SOCKS 代理。ClashRS 支持三种透明代理模式：**TUN**、**TProxy** 与 **Redir**。

## 模式选择：TUN、TProxy 与 Redir 对比 { #mode-comparison }

| 模式 | 支持平台 | 构建特性 | 流量覆盖 | DNS 处理 | 典型适用场景 |
| --- | --- | --- | --- | --- | --- |
| **[TUN](../config/tun.md)**（`tun`） | Linux、Windows、macOS、FreeBSD、Android/iOS/tvOS/OpenHarmony（`fd://`） | `tun`（`standard`） | L3 IP（通过 `watfaq_netstack` 处理 TCP + UDP） | 内置 `dns-hijack`（`["any:53"]` + TUN 网段 DNS 地址）与 `dns-mode` | 桌面工作站、跨平台设备，或不想手动维护 `iptables`/`nftables` 规则的 Linux 网关 |
| **[TProxy](../config/inbounds/transparent.md)**（`type: tproxy`） | Linux、Android | `tproxy`（`standard`） | L4 TCP + UDP（`IP_TRANSPARENT`） | 内置 UDP `dns-hijack: true`（默认），或让局域网直连 `dns.listen` | 已有 `nftables` / `iptables` 策略路由的 Linux 路由器 / 旁路由网关 |
| **[Redir](../config/inbounds/transparent.md)**（`type: redir`） | Linux | `redir`（`standard`） | 仅 TCP（`SO_ORIGINAL_DST` / `IP6T_SO_ORIGINAL_DST`） | 无内置 DNS 劫持（需配合 `dns.listen` 与 NAT 重定向） | 仅支持 TCP NAT `REDIRECT` 的旧版 Linux 环境 |

### 选型建议

- **优先选择 TUN**：适合桌面端、Linux 工作站及大多数 Linux 网关。开启 `auto-route: true`（默认）后，ClashRS 直接通过 **rtnetlink** 管理 Linux 策略路由（无需外部 `iproute2` 命令），并自动监听默认路由与网络变化。
- **需要内核态 L4 转发时选择 TProxy**：适合专用 Linux 局域网网关，在不创建 TUN 网卡的情况下同时透明转发 TCP 与 UDP。
- **仅在只需要 TCP 时使用 Redir**：无法透明代理 UDP 流量。

!!! warning "Linux 不支持 `tun.auto-redirect`"
    在 Linux 上启用 `tun.enable: true` 时设置 `tun.auto-redirect: true` 会直接报错（`InvalidConfig`）。请使用 `auto-route: true` 配合 `so-mark` 与 `route-table`，或改用 `tproxy` 监听器。

---

## 方案一：Linux 工作站 / 网关（TUN 模式） { #tun-blueprint }

该方案将以下配置串联在一起：

- **防环路由标记**：顶层 `routing-mark: 6666`（DNS 上游也会自动继承）配合 `tun.so-mark: 6666` 与 `tun.route-table: 2468`。在 Linux 上开启 `auto-route: true` 时，`so-mark` 按 `tun.so-mark` → `routing-mark` → `tun.route-table`（默认 `2468`）的顺序解析。
- **内置 Fake-IP DNS**：启用 `dns.enhanced-mode: fake-ip`，通过 `fake-ip-filter` 放行局域网域名，并用 `fallback-filter` 防止 DNS 污染（v0.12.2+ 也可使用 [`fallback-filter.rules`](../config/dns.md#fallback-filter-rules) 替代 Mihomo 风格字段）。
- **TUN 接管流量**：配置 `auto-route: true`、`auto-detect-interface: true`、`dns-hijack: ["any:53"]`，并通过 `route-exclude-address` 绕过局域网网段。（`strict-route: true` 在各平台均可解析，其 WFP 防泄漏规则目前在 Windows 上生效。）

```yaml title="/etc/clash/config.yaml"
mode: rule
log-level: info
allow-lan: false
ipv6: true
routing-mark: 6666

external-controller: 127.0.0.1:9090
secret: "replace-with-a-strong-secret"

mmdb: Country.mmdb
geosite: geosite.dat

dns:
  enable: true
  ipv6: true
  use-hosts: true
  enhanced-mode: fake-ip
  fake-ip-range: 198.18.0.1/16
  fake-ip-filter:
    - "*.lan"
    - "+.local"
    - "time.windows.com"
  default-nameserver:
    - 223.5.5.5
    - 8.8.8.8
  proxy-server-nameserver:
    - https://dns.alidns.com/dns-query
  nameserver:
    - 223.5.5.5
    - 119.29.29.29
  fallback:
    - tls://1.1.1.1:853
    - https://dns.google/dns-query
  fallback-filter:
    geoip: true
    geoip-code: CN
    ipcidr:
      - 240.0.0.0/4
    domain:
      - "+.google.com"
      - "+.github.com"

tun:
  enable: true
  stack: mixed
  auto-route: true
  auto-detect-interface: true
  strict-route: true
  so-mark: 6666
  route-table: 2468
  dns-hijack:
    - any:53
  route-exclude-address:
    - 192.168.0.0/16
    - 10.0.0.0/8

proxies:
  - name: ss-2022
    type: ss
    server: ss.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "REPLACE_WITH_BASE64_PSK"
    udp: true

proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - ss-2022
      - DIRECT

rules:
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,10.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,172.16.0.0/12,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOSITE,cn,DIRECT
  - GEOIP,CN,DIRECT,no-resolve
  - MATCH,PROXY
```

完整的 TUN 字段说明与各平台特性（Windows WFP `strict-route`、macOS `utun`、FreeBSD 多 FIB），请参阅 [TUN 虚拟网卡](../config/tun.md)。

---

## 方案二：Linux 局域网网关（TProxy 模式） { #tproxy-blueprint }

使用 `tproxy` 搭建局域网网关时，请保持顶层 `allow-lan: false`（避免将 `mixed-port`、`port`、`socks-port` 等本机端口简写暴露给局域网），仅在命名 `tproxy` 监听器上单独设置 `allow-lan: true`。

!!! warning "改用命名监听器时请移除顶层 `tproxy-port`"
    切勿同时保留顶层 `tproxy-port: 7893` 和监听 `7893` 端口的命名 `tproxy` 监听器，否则自动生成的 `TPROXY-IN` 与命名监听器会争抢同一端口。

```yaml title="/etc/clash/config.yaml"
mode: rule
log-level: info
allow-lan: false
ipv6: true
routing-mark: 6666

external-controller: 127.0.0.1:9090
secret: "replace-with-a-strong-secret"

mmdb: Country.mmdb
geosite: geosite.dat

dns:
  enable: true
  ipv6: true
  use-hosts: true
  listen:
    udp: 0.0.0.0:5353
    tcp: 0.0.0.0:5353
  enhanced-mode: fake-ip
  fake-ip-range: 198.18.0.1/16
  fake-ip-filter:
    - "*.lan"
    - "+.local"
    - "time.windows.com"
  default-nameserver:
    - 223.5.5.5
    - 8.8.8.8
  proxy-server-nameserver:
    - https://dns.alidns.com/dns-query
  nameserver:
    - 223.5.5.5
    - 119.29.29.29
  fallback:
    - tls://1.1.1.1:853
    - https://dns.google/dns-query
  fallback-filter:
    geoip: true
    geoip-code: CN
    ipcidr:
      - 240.0.0.0/4

listeners:
  - name: tproxy-in
    type: tproxy
    listen: "::"
    port: 7893
    allow-lan: true
    udp: true
    dns-hijack: true
    fw-mark: 6666

proxies:
  - name: ss-2022
    type: ss
    server: ss.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "REPLACE_WITH_BASE64_PSK"
    udp: true

proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - ss-2022
      - DIRECT

rules:
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,10.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,172.16.0.0/12,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOSITE,cn,DIRECT
  - GEOIP,CN,DIRECT,no-resolve
  - MATCH,PROXY
```

### Linux TProxy 策略路由与防火墙要点

ClashRS 负责 `IP_TRANSPARENT` 接包、UDP DNS 劫持（`dns-hijack: true`）以及内置自环防护，Linux 宿主机需将局域网流量导入 `7893` 端口：

1. 开启内核转发（`net.ipv4.ip_forward=1`，如需路由 IPv6 同时开启 `net.ipv6.conf.all.forwarding=1`）。
2. 添加本地策略路由，将带 TProxy 标记（例如 fwmark `1`）的数据包导向 `lo` 的专用路由表。
3. 在 `nftables` 或 `iptables` 的 `PREROUTING` 链中放行回环、私网、组播地址，并**排除带有 `routing-mark`（`6666`）的流量**，再将剩余局域网 TCP/UDP 流量通过 `TPROXY` 导向 `7893` 端口。
4. 将局域网 DHCP 下发的 DNS 指向网关的 `dns.listen` 端口（`5353`，或授予 `CAP_NET_BIND_SERVICE` 后直接监听 `53`），或由 `tproxy` 的 `dns-hijack: true` 直接劫持 UDP 53 流量。

完整的监听器与 DNS 解析选项，请参阅 [透明代理入站](../config/inbounds/transparent.md) 与 [DNS 解析与服务](../config/dns.md)。

---

## 使用 `systemd` 运行（Linux） { #systemd }

TUN（rtnetlink 路由管理）与 TProxy（`IP_TRANSPARENT`）均需要 `CAP_NET_ADMIN` 权限；若 `dns.listen` 直接监听 `53` 端口，还需授予 `CAP_NET_BIND_SERVICE`。

- 将 `config.yaml`、`Country.mmdb`、`geosite.dat` 以及所有本地提供者放在 `/etc/clash` 目录内（或通过 `SAFE_PATHS` 放行额外根目录，详见 [安全路径](security.md#safe-paths)）。
- 可直接使用 [命令行、环境变量与构建特性](../reference/cli.md) 中的 Linux `systemd` 单元示例，其已配置 `AmbientCapabilities=CAP_NET_ADMIN CAP_NET_BIND_SERVICE`、`CapabilityBoundingSet` 与 `LimitNOFILE=1048576`。

---

## 验证清单 { #verification }

切换正式流量至网关前，建议逐项完成以下验证：

1. **严格校验配置语法与字段**：

    ```bash
    clash-rs -d /etc/clash -c config.yaml -t --strict-config
    ```

    根据输出修复拼写错误或不受支持的字段（如 `fwmark`、`tun.inet4-address`、`tun.auto-redirect: true`）。

2. **验证内置 DNS 与 Fake-IP 分配**（通过 [REST API](../reference/api.md)）：

    ```bash
    curl -H "Authorization: Bearer replace-with-a-strong-secret" \
      "http://127.0.0.1:9090/dns/query?name=example.com&type=A"
    ```

    在 `enhanced-mode: fake-ip` 下，代理域名应返回 `198.18.0.0/16` 网段内的地址，而命中 `fake-ip-filter` 的域名应返回真实 IP。

3. **确认路由命中与无回环**：
   - 通过 `GET /connections` 或内置面板 `http://127.0.0.1:9090/ui/` 查看实时连接。
   - 确认出站代理连接经由物理网卡发出（Linux 下带有 `routing-mark: 6666`），且不会再次回流到 TUN 或 `tproxy-in`。

4. **运行自动化配置审计与泄漏检测（可选）**：
   - 若控制器开启了 [MCP 与 AI 助手](mcp.md)，可调用只读工具 `audit_config`（排查 DNS/TUN 联动、`strict-route`、规则遮蔽及未鉴权的局域网监听）与 `check_leaks`（排查缺少 `no-resolve` 的 `GEOIP`/`IP-CIDR` 规则、明文 DNS 泄漏及 IPv6/TUN 绕过；传入 `probe: true` 还可对比直连与代理出口公网 IP 及权威 DNS 解析出口）。
