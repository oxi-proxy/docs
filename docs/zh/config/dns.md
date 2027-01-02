# DNS 解析与服务

ClashRS 内置防污染 DNS 解析器与多协议本地 DNS 服务器（支持 UDP、TCP、DoT、DoH 与 DoH3）。

当 `dns.enable` 为 `false`（默认值）时，ClashRS 直接使用操作系统 DNS 解析（`SystemResolver`），且不启动本地 DNS 监听服务。

## `dns` 全部配置项

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `enable` | `bool` | `false` | 是否启用内置 DNS 解析器与本地 DNS 服务。 |
| `ipv6` | `bool` | `false` | 是否解析并返回 `AAAA` 记录。**实际生效条件为 `config.ipv6 && dns.ipv6`**（两者均为 `true` 才开启）。 |
| `use-hosts` | `bool` | `true` | 是否优先查询顶层 `hosts` 映射（无论此项为何值，`localhost -> 127.0.0.1` 始终内置）。 |
| `listen` | `string` 或对象 | 无 | 本地 DNS 监听地址；省略则不启动本地监听服务。详见 [本地 DNS 监听](#dns-listeners)。 |
| `enhanced-mode` | `normal` \| `fake-ip` \| `redir-host` | `normal` | `fake-ip` 从 `fake-ip-range` / `fake-ip-range6` 分配虚拟 IP。**`redir-host` 仅保留解析兼容性、实际不生效**（启动时会打印警告）。 |
| `fake-ip-range` | CIDR 字符串 | `"198.18.0.1/16"` | `fake-ip` 模式的 IPv4 虚拟地址池（主机位至少 2 位，即 `<= /30`；设为 `""` 可禁用 IPv4 Fake-IP）。即使 `dns.enable: false` 也会校验格式。 |
| `fake-ip-range6` | CIDR 字符串 | `""`（禁用） | `fake-ip` 模式 IPv6 地址池（`<= /125`，`""` 禁用）；需同时开启 `ipv6` 与 `dns.ipv6`。详见[Fake-IP 与 `hosts`](#fake-ip-hosts-behavior)。 |
| `fake-ip-filter` | `list[string]` | `[]` | 跳过 Fake-IP、返回真实 IP 的域名或 `rule-set:` 列表（自动排除出站代理服务器域名）。详见下方说明。 |
| `default-nameserver` | `list[string]` | `["114.114.114.114", "8.8.8.8"]` | 引导 DNS，用于解析 DoH/DoT 上游及 `proxy-server-nameserver` 中的域名。**不能为空，且每项主机部分必须为纯 IP 地址**。不受 `respect-rules` 影响。 |
| `nameserver` | `list[string]` | `[]` | 主上游 DNS 列表。`dns.enable: true` 时不能为空；唯一例外是同时开启 Mihomo 风格 TUN 时，空的 `nameserver` 会自动回退为 `default-nameserver`。 |
| `fallback` | `list[string]` | `[]` | 备用上游 DNS 列表，配合 `fallback-filter` 使用。 |
| `fallback-filter` | 对象 | 见下文 | 控制何时采用 `fallback` 结果而非主 `nameserver` 结果的过滤规则。 |
| `proxy-server-nameserver` | `list[string]` | `[]` | 专门用于解析出站代理服务器域名的上游 DNS（允许域名形式的 DoH/DoT，由 `default-nameserver` 引导解析）。不受 `respect-rules` 影响。 |
| `nameserver-policy` | `ordered map[键 -> string \| list[string]]` | `{}` | 按域名或 `rule-set:` 指定上游 DNS，**按配置顺序匹配**（首条命中生效）。详见下方说明。 |
| `edns-client-subnet` | 对象 | 无 | 为上游请求附加 ECS（包含 `ipv4` 和/或 `ipv6` CIDR，至少设置其一）。若原请求已带 ECS 选项则不覆盖。 |
| `respect-rules` | `bool` | `false` | 为 `true` 时，`nameserver`、`fallback` 与 `nameserver-policy` 的上游请求通过路由规则引擎转发（而非固定 `DIRECT`）。 |

- **`fake-ip-filter` 匹配语法**：大小写不敏感，支持 `*.lan`、`+.example.com` 等 `StringTrie` 模式，以及 `rule-set:<name>` 或逗号分隔的 `rule-set:a,b`（可引用 `domain` 或 `classical` 规则集；`enhanced-mode: fake-ip` 下引用 `ipcidr` 规则集会报错）。普通出站代理的服务器域名会自动跳过以防回环。
- **`nameserver-policy` 语法与缓存**：键支持单个域名/通配符、逗号分隔的多个域名（`"a.com,+.b.com"`）或 `rule-set:a,b`（支持 `domain`/`classical` 规则集，拒绝 `ipcidr`）；值接受单个上游字符串或上游字符串列表（[`OneOrMany`](types.md#oneormany)，空列表或全部被跳过会报 `InvalidConfig`）。引用的规则集加载或更新时，会自动清空 DNS 响应缓存。

!!! note "未实现的 Mihomo DNS 字段"
    `use-system-hosts`、`cache-algorithm`、`fake-ip-filter-mode`、`direct-nameserver` 在 ClashRS 中未定义。内置响应缓存固定为 1,024 条 LRU（反向 IP→域名缓存固定容量 1,024、TTL 3 秒）。

## Fake-IP 与 `hosts` 查询行为 { #fake-ip-hosts-behavior }

- **地址池校验（`fake-ip-range` 与 `fake-ip-range6`）**：
    - 空字符串 `""` 会禁用对应地址族；处于 `enhanced-mode: fake-ip` 时至少需要保留一个有效地址池。
    - 拒绝组播网段。
    - 最小主机位要求：IPv4 至少 2 位（`<= /30`），IPv6 至少 3 位（`<= /125`，保留 `::0..=::3` 与末尾地址）；TUN 保留地址也会从可分配范围中排除。
    - 与 TUN 同时启用 `fake-ip-range6`（`tun.enable`、`dns.enable`、`dns.ipv6` 与 `enhanced-mode: fake-ip` 均启用）且省略 `tun.gateway-v6` 时，会自动推导 `tun.gateway-v6` 为 `<network + 1>/<prefix_len>`（Apple 平台 macOS / iOS / tvOS 除外）；若显式配置的 `tun.gateway-v6` 落在可分配租约范围内，则会报错拒绝。
- **`HTTPS` / `SVCB` 记录抑制**：针对 Fake-IP 域名的 `HTTPS` 和 `SVCB` 查询（包括带服务前缀的标签，如 `_8443._https.example.com`）直接返回空 `NOERROR`，避免客户端通过 `ipv4hint`/`ipv6hint` 绕过 Fake-IP；命中 `hosts` 或 `fake-ip-filter` 的域名按正常流程解析。
- **其他记录类型**：在 `fake-ip` 模式下，非 `A`/`AAAA` 查询（如 `TXT`、`MX`、`SRV` 等）直接转发至上游。
- **`hosts` 优先级**：当 `use-hosts: true` 时，即使在 `normal` 模式下，本地 DNS 监听器也会直接依据 `hosts` 响应 `A`/`AAAA` 查询，且 `hosts` 优先于 Fake-IP。

## 本地 DNS 监听（`dns.listen`） { #dns-listeners }

`dns.listen` 支持两种格式：

=== "单 UDP 字符串"

    ```yaml
    dns:
      enable: true
      listen: 127.0.0.1:5353
    ```

    以冒号开头的写法（如 `:5353`）会自动补全为 `0.0.0.0:5353`。

=== "多协议对象"

    可同时提供 UDP、TCP、DoT、DoH 与 DoH3 服务：

    ```yaml
    dns:
      enable: true
      listen:
        udp: 127.0.0.1:5353
        tcp: 127.0.0.1:5353
        dot:
          addr: 127.0.0.1:853
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
        doh:
          addr: 127.0.0.1:8443
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
          hostname: dns.example.com
        doh3:
          addr: 127.0.0.1:8443
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
          hostname: dns.example.com
    ```

    - `dot`：`addr`（必填），可选 `ca-cert`、`ca-key`。
    - `doh` 与 `doh3`：`addr`（必填），可选 `ca-cert`、`ca-key`、`hostname`（TLS / QUIC SNI）。
    - 加密监听器（`dot`、`doh`、`doh3`）会提供 X.509 证书链，两者均省略时自动回退至内置自签名证书。**`ca-cert` 与 `ca-key` 必须同时配置或同时省略**（仅配置其一会返回错误）。

## 上游名称服务器 URL 语法

| 协议前缀 | 默认端口 | 示例 |
| --- | --- | --- |
| `udp://`（或省略） | `53` | `1.1.1.1`、`8.8.8.8:5353#PROXY`、`dns.google:5353`、`[2400:3200::1]:5353`、`2001:db8::1#PROXY` |
| `tcp://` | `53` | `tcp://8.8.8.8:53` |
| `tls://`（DoT） | `853` | `tls://dns.quad9.net:853` |
| `https://`（DoH） | `443` | `https://cloudflare-dns.com/dns-query` |
| `dhcp://` | — | `dhcp://eth0`（从指定网卡 DHCP 租约获取 DNS） |
| `system` | — | `system`（v0.14.1 起） |
| `rcode://` | — | `rcode://success`、`rcode://name_error`、`rcode://refused`（v0.14.1 之后的版本） |

源码核实的关键行为：

- **`system`** 使用操作系统的 DNS 服务器。在 iOS 与 Android 上会打印警告并跳过；它会忽略代理 Fragment。
- **`rcode://`** 不查询服务器，直接返回固定的响应码，主要用在 `nameserver-policy` 里，例如屏蔽某个域名。它优先于同一列表里的其他服务器。
- **省略协议前缀的 UDP 上游**同时支持带端口的 IP（`8.8.8.8:5353#PROXY`）、带端口的域名（`dns.google:5353`）、带方括号端口的 IPv6（`[2400:3200::1]:5353`）以及带 Fragment 的裸 IPv6（`2001:db8::1#PROXY`）。
- **DoH 路径**：按 `https://` URL 中写的路径与查询参数请求，没写路径时用 `/dns-query`；使用纯 IP 地址访问 DoH 时会跳过主机名证书校验。
- **支持 URL Fragment 路由修饰符**（`#` 后用 `&` 分隔；Fragment 中的非 ASCII 代理名与网卡名会自动执行百分号解码）：
    - `#<proxy_name>` 或 `#proxy=<proxy_name>`：通过指定出站代理或代理组发起该上游的 DNS 请求。当 `dns.enable: true` 时，`nameserver`、`fallback` 与 `nameserver-policy` 中引用的代理名会在加载阶段校验（需匹配已定义的 `proxies`、`proxy-groups` 或 `DIRECT`、`REJECT`、`GLOBAL`，未知名称会报 `InvalidConfig`）；`default-nameserver` 与 `proxy-server-nameserver` 上的非 `DIRECT` 代理 Fragment 会打印警告并忽略（引导解析始终走 `DIRECT`）。
    - `#interface=<iface|auto>`：绑定出站物理网卡（`auto` 自动探测默认物理网卡；启用 TUN 时会自动继承 TUN 默认出站网卡）。
- **容错与重试**：域名形式的上游若首次引导解析失败，会在后续查询时自动重试；被截断的 UDP 响应（`TC=1`）会自动通过 TCP 重试且不写入缓存。

```yaml
nameserver:
  - https://1.1.1.1/dns-query#PROXY
  - 223.5.5.5#interface=eth0
```

## `fallback-filter`

决定采用 `nameserver` 还是 `fallback` 的结果。`fallback` 为空时不生效，并且只作用于 `A` 与 `AAAA` 查询；其他记录类型使用 `nameserver-policy` 或 `nameserver`。

可以写成 `rules`，也可以使用 Mihomo 兼容字段；两者同时设置会报配置错误。

### `rules`（推荐） { #fallback-filter-rules }

!!! note "版本要求"
    `rules` 需要 v0.12.2 或更高版本。旧版本会忽略该字段，并使用 Mihomo 兼容字段的默认值。

每条规则的格式为 `类型,内容,目标`，目标为 `nameserver` 或 `fallback`。按顺序匹配，命中第一条即生效；最后一条必须是 `MATCH`。

| 类型 | 匹配条件 |
| --- | --- |
| `DOMAIN` | 域名完全一致。 |
| `DOMAIN-SUFFIX` | 该域名及其子域名。 |
| `IP-CIDR` / `IP-CIDR6` | `nameserver` 返回的 IP 在该网段内。 |
| `GEOIP` | `nameserver` 返回的 IP 属于该国家，需要配置 `mmdb`。 |
| `RULE-SET` | 域名或返回的 IP 在该[规则集](providers.md)内，仅支持 `behavior: domain` 与 `behavior: ipcidr`。 |
| `MATCH` | 匹配所有查询，写作 `MATCH,目标`。 |

```yaml
rule-providers:
  cn_ip:
    type: http
    behavior: ipcidr
    format: mrs
    url: "https://fastly.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@meta/geo/geoip/cn.mrs"
    path: ./ruleset/cn_ip.mrs
  private_ip:
    type: http
    behavior: ipcidr
    format: mrs
    url: "https://fastly.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@meta/geo/geoip/private.mrs"
    path: ./ruleset/private_ip.mrs

dns:
  enable: true
  nameserver: [223.5.5.5]
  fallback: [tls://1.1.1.1:853]
  fallback-filter:
    rules:
      - DOMAIN-SUFFIX,google.com,fallback
      - IP-CIDR,240.0.0.0/4,fallback
      - RULE-SET,private_ip,nameserver
      - RULE-SET,cn_ip,nameserver
      - MATCH,fallback
```

- 同一个规则集同时用于此处和路由 `rules` 时，只会加载一份。
- 建议把域名规则写在前面：在遇到 IP 规则之前命中的域名规则只查询其目标，即使查询失败也不会改用另一组。
- 一旦遇到 IP 规则或 `MATCH,nameserver`，就会同时查询两组上游；`nameserver` 查询失败或没有返回 IP 时，也会采用 `fallback`。
- 规则集或 MMDB 尚未加载时，对应规则不会命中。
- 不支持 `no-resolve` 等规则选项。

### Mihomo 兼容字段 { #fallback-filter-mihomo }

未设置 `rules` 时使用这些字段，完全省略 `fallback-filter` 时也是如此。

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `geoip` | `bool` | `true` | 当主 `nameserver` 返回的 IP 不属于 `geoip-code` 国家时采用 `fallback`。若未配置或尚未加载 `mmdb`，该过滤条件默认放行至 `fallback`。 |
| `geoip-code` | `string` | `"CN"` | 国家代码（内部统一转为大写）。 |
| `ipcidr` | `list[CIDR]` | `[]` | 主 DNS 返回 IP 命中列表内任一 CIDR 时改用 `fallback`。 |
| `domain` | `list[string]` | `[]` | 命中这些域名的查询直接采用 `fallback`。 |

`geoip` 会信任内网地址和查不到国家的 IP。改用 `rules` 时，请像上面的示例一样为内网地址添加规则；查不到国家的 IP 则按 `MATCH` 处理。

## 完整 DNS 配置示例

```yaml
ipv6: true
mmdb: Country.mmdb

hosts:
  router.lan: 192.168.1.1

dns:
  enable: true
  ipv6: true
  use-hosts: true
  listen:
    udp: 127.0.0.1:5353
    tcp: 127.0.0.1:5353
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
  nameserver-policy:
    "+.internal.example.com":
      - 192.168.1.1
      - 192.168.1.2
  edns-client-subnet:
    ipv4: 198.51.100.0/24
  respect-rules: false
```
