# 路由规则（`rules`）

在 `mode: rule`（默认模式）下，ClashRS 从上到下依次匹配 `rules`，并将连接转发至首条命中规则的目标。若所有规则均未命中（例如省略 `MATCH`），连接会自动回退至 `DIRECT`。

## 语法格式

```text
TYPE,PAYLOAD,TARGET[,OPTIONS...]
MATCH,TARGET[,OPTIONS...]
```

- 内置目标：**`DIRECT`** 与 **`REJECT`**（以及配置中定义的任意代理或代理组名称）。
- **不存在** `REJECT-DROP`、`PASS`、`COMPATIBLE`。
- **不支持** `sub-rules` 与 `script`。

## 支持的全部规则类型（共 19 类）

| 规则关键字 | 别名 | 匹配规则与语义 | 是否触发 DNS 解析 |
| --- | --- | --- | --- |
| `DOMAIN` | — | 精确域名匹配（ASCII 大小写不敏感；对纯 IP 目标返回 `false`）。 | 否 |
| `DOMAIN-SUFFIX` | — | 域名后缀匹配（匹配自身及 `.suffix` 子域，不会误匹配 `fakegoogle.com`）。 | 否 |
| `DOMAIN-KEYWORD` | — | 域名子串包含匹配（大小写不敏感）。 | 否 |
| `DOMAIN-REGEX` | — | Rust 正则匹配域名（默认大小写不敏感）。 | 否 |
| `GEOSITE` | — | 匹配 `geosite` 分类（支持 `!code` 取反与 `code@attr` 属性过滤，大小写不敏感）；未配置或分类缺失时降级为不匹配（见下）。 | 否 |
| `GEOIP` | — | 匹配 `mmdb` 中的国家代码（如 `CN`）；无内置 `PRIVATE` 特判，完全依赖 MMDB 数据。 | 是（除非带 `no-resolve`） |
| `IP-ASN` | — | 匹配目标纯数字 ASN（如 `62041`，拒绝 `AS62041`）；依赖 `asn-mmdb`，亦可用于 `classical` 规则集（见下）。 | 是（除非带 `no-resolve`） |
| `IP-CIDR` | `IP-CIDR6` | 匹配目标 IPv4 / IPv6 CIDR（两个关键字均可同时匹配 v4/v6）。 | 是（除非带 `no-resolve`） |
| `SRC-IP-CIDR` | — | 匹配客户端源 IP CIDR（`sess.source.ip()`）。 | 否 |
| `SRC-PORT` | `SRC-PORT-RANGE` | 匹配源端口：单端口（`80`）、范围（`8000-8080` 或 `8000:8080`）或 `/` 分隔多段（`80/443/8000-8080`）。 | 否 |
| `DST-PORT` | `DST-PORT-RANGE`、`PORT-RANGE` | 匹配目标端口，语法同 `SRC-PORT`。 | 否 |
| `IN-TYPE` | — | 入站类型（大小写不敏感：`HTTP`、`SOCKS`/`SOCKS5`、`TUN`、`TPROXY`、`REDIR`、`TUNNEL`、`SS`、`ANYTLS`、`HY2` 等；完整列表见下）。 | 否 |
| `IN-USER` | — | 精确匹配入站认证用户名（`sess.inbound_user`，如 SS2022/AnyTLS/Hysteria2 多用户），payload 不可为空。 | 否 |
| `PROCESS-NAME` | — | 精确匹配本机进程名（Windows 不区分 ASCII 大小写，Unix 区分大小写）；支持平台见下文说明。 | 否 |
| `PROCESS-PATH` | — | 精确匹配本机可执行文件的**完整路径**（不是子串匹配，也不匹配裸进程名）。支持平台与大小写规则同 `PROCESS-NAME`。 | 否 |
| `NETWORK` | — | 匹配传输层协议：`TCP`/`tcp` 或 `UDP`/`udp`。 | 否 |
| `RULE-SET` | — | 引用 [`rule-providers`](providers.md#rule-providers) 中定义的规则集。 | `domain` 不解析；`ipcidr`/`classical` 默认解析，带 `no-resolve` 时不解析 |
| `AND` / `OR` / `NOT` | — | 支持最多 100 层括号嵌套的逻辑组合规则（见下文）。 | 任一子规则需解析时触发 |
| `MATCH` | — | 兜底匹配所有剩余流量（`MATCH,TARGET[,interface=<name>]`）。 | 否 |

!!! note "规则类型细节补充（`IP-ASN`、`IN-TYPE`、`PROCESS-*`、`GEOSITE`）"
    - **`IP-ASN` 语法与缺失数据库**：完整格式为 `IP-ASN,<asn>,<TARGET>[,no-resolve][,interface=<name>]`（自治系统号）。未配置顶层 `asn-mmdb` 时会记录警告且 `IP-ASN` 规则永不匹配。
    - **`IN-TYPE` 全部支持值**：`HTTP`、`HTTPCONNECT`/`HTTP-CONNECT`、`SOCKS`/`SOCKS5`、`TUN`、`TPROXY`、`REDIR`、`TUNNEL`、`SHADOWSOCKS`/`SS`、`ANYTLS`、`HYSTERIA2`/`HY2`、`IGNORE`/`INNER`。
    - **`PROCESS-NAME` / `PROCESS-PATH` 支持平台**：通过 `listeners` 支持 Linux / macOS / Windows / FreeBSD / OpenBSD / NetBSD，其余平台恒为 `false`。不以 `/`、`\\` 或 `<drive>:\` / `<drive>:/` 开头的相对路径或片段形式 `PROCESS-PATH` 为兼容性仍允许加载，但会在启动、重载及 `-t` 校验时输出警告（因 `PROCESS-PATH` 执行完整路径精确匹配）。
    - **缺失 `GEOSITE` 数据库或分类**：ClashRS 会记录警告并将该规则降级为不匹配而不会 panic；在 `AND`/`OR`/`NOT` 组合规则中，不可用的 `GEOSITE` 叶节点会使外层组合规则整体失效，从而避免 `NOT,((GEOSITE,missing))` 反向命中为 `true`。

!!! warning "不支持的规则类型"
    以下规则类型在 ClashRS 中**不存在**，配置加载时会直接报 `unsupported rule type`：
    `DOMAIN-WILDCARD`、`IN-PORT`、`IN-NAME`、`IN-IP`、`PROCESS-NAME-REGEX`、`PROCESS-PATH-REGEX`、`UID`、`DSCP`、`IP-SUFFIX`、`SRC-GEOIP`、`SRC-IP-ASN`、`SRC-IP-SUFFIX`、`SUB-RULE`、`SCRIPT`、`FINAL`（请改用 `MATCH`）。

## 规则修饰符（Options）

修饰符采用严格校验（出现未知或重复修饰符均会报错），共支持 **2 个**：

1. **`no-resolve`**
    - 遇到域名目标时不触发 DNS 解析。
    - 仅允许用于 `GEOIP`、`IP-ASN`、`IP-CIDR`、`IP-CIDR6`、`SRC-IP-CIDR` 与 `RULE-SET`。
2. **`interface=<iface_name>`**
    - 可用于任意顶层规则（含 `MATCH` 与 `AND`/`OR`/`NOT`，**不可**写在逻辑组合内部子规则上）。
    - 命中规则后将出站 socket 绑定到指定网卡（找不到该网卡时记录警告并回退默认网卡）。

## 逻辑组合规则（`AND`、`OR`、`NOT`）

内部子规则省略目标字段（子规则可带 `no-resolve`，但 `interface=` 只能写在最外层）：

```yaml
rules:
  - AND,((NETWORK,UDP),(DST-PORT,443)),REJECT
  - OR,((DOMAIN-SUFFIX,example.com),(IP-CIDR,192.0.2.0/24,no-resolve)),PROXY
  - NOT,((GEOIP,CN,no-resolve)),PROXY
  - AND,((IN-USER,alice),(GEOSITE,cn)),DIRECT,interface=eth0
```

- `NOT` 必须恰好包含 **1 个** 子表达式。
- 最大括号嵌套深度为 **100 层**（超出时返回 `InvalidConfig` 错误）。
- 格式错误的复合规则、非法规则、缺失的 `RULE-SET` 引用以及格式错误的规则提供者 URL 会**直接导致配置加载或重载报错失败**，不再静默回退为 `MATCH,REJECT` 或导致进程异常终止。

## 配置示例

```yaml
rules:
  - IN-USER,vip-user,PROXY
  - PROCESS-NAME,curl,DIRECT
  - RULE-SET,private-domains,DIRECT
  - DOMAIN-SUFFIX,example.com,PROXY
  - DOMAIN-REGEX,^ad[0-9]+\.example\.net$,REJECT
  - GEOSITE,cn,DIRECT
  - GEOSITE,geolocation-!cn,PROXY
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOIP,CN,DIRECT,no-resolve
  - AND,((NETWORK,UDP),(DST-PORT,443)),REJECT
  - MATCH,PROXY
```
