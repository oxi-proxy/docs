# 提供者（`proxy-providers`、`rule-providers`、`inbound-providers`）

提供者用于从远程 HTTP、本地文件（支持操作系统文件监听自动热重载）或内联列表动态加载代理节点、路由规则和入站监听器。

所有本地文件与缓存 `path` 均相对 `-d` 解析，并受 [安全路径](../guides/security.md#safe-paths) 检查约束。

!!! note "HTTP 请求头、状态校验、首次加载重试与重载生命周期"
    - **自定义 `header`**：所有 `type: http` 提供者（`proxy-providers`、`rule-providers` 与 `inbound-providers`）均支持 `header`（`map[string -> string | list[string]]`，可选，默认空）。未显式覆盖 `User-Agent` 时默认发送 `User-Agent: clash-rs/<version>`；请求头名称与值会在配置加载时校验。
    - **HTTP 状态码校验**：非 2xx 响应会直接作为错误拒绝，不再按载荷内容解析。
    - **后台首次加载重试**：若 `proxy-provider` 或 `rule-provider`（HTTP 或本地文件）首次加载失败，提供者会被保留并在后台以指数退避重试——从 **5 秒**起翻倍递增至 `interval` 并封顶 **300 秒（5 分钟）**（即使 `interval: 0` 或未设置亦如此），加载成功后停止重试；延迟加载完成的 `proxy-provider` 会自动恢复已保存的 `select` 代理组选择。
    - **干净重载**：配置重载时，`rule-provider` 的后台轮询与文件监听任务会干净停止，更新按顺序安装生效。

---

## 代理提供者（`proxy-providers`） { #proxy-providers }

支持 **`http`** 与 **`file`** 两种类型（不支持 `inline`）。

### `type: http`

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `type` | `"http"` | 是 | — | 远程 HTTP 节点提供者。 |
| `url` | `string` | 是 | — | 合法 HTTP(S) URL。 |
| `proxy` | `string` | 否 | `DIRECT` | 通过哪个代理或代理组下载 `url`，不能依赖这个提供者自己。 |
| `header` | `map[string -> string \| list[string]]` | 否 | `{}` | 自定义 HTTP 请求头（配置加载时校验；未覆盖 `User-Agent` 时默认发送 `User-Agent: clash-rs/<version>`）。 |
| `path` | `string` | 否 | `proxy_providers/<md5(url)>.yaml` | 本地缓存文件路径（相对 `-d`）。 |
| `interval` | `u64`（秒） | 否 | `86400`（24 小时） | 定时拉取间隔（`0` 禁用定时刷新）。 |
| `health-check` | 对象 | 否 | 见下文 | 健康检查配置。 |

### `type: file`

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `type` | `"file"` | 是 | — | 本地文件节点提供者（自动开启文件系统监听，50 ms 防抖热重载）。 |
| `path` | `string` | 是 | — | 本地 YAML 路径（相对 `-d`）。 |
| `interval` | `u64`（秒） | 否 | `0`（禁用轮询） | 可选轮询间隔。 |
| `health-check` | 对象 | 否 | 见下文 | 健康检查配置。 |

### `health-check`

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `enable` | `bool` | `true` | 是否启用自动定时及更新后健康检查。设为 `enable: false` 时，即使 `interval` 非零也会禁用自动健康检查。 |
| `url` | `string` | `"http://www.gstatic.com/generate_204"` | 测速地址。 |
| `interval` | `u64`（秒） | `300` | 检测间隔（`0` 关闭自动检测）。 |
| `lazy` | `bool` | `true` | 是否仅在有流量使用时才测速。 |

### 提供者文件格式

内容必须是包含顶层 `proxies:` 列表的 YAML（单个解析失败的节点会记录警告并跳过，不影响其他节点）：

```yaml title="providers/nodes.yaml"
proxies:
  - name: hk-01
    type: ss
    server: hk01.example.com
    port: 8388
    cipher: aes-256-gcm
    password: "password"
```

```yaml title="config.yaml"
proxy-providers:
  remote-sub:
    type: http
    url: "https://sub.example.com/proxies.yaml"
    path: ./providers/remote-sub.yaml
    interval: 3600
    health-check:
      enable: true
      url: http://www.gstatic.com/generate_204
      interval: 300
      lazy: true

  local-nodes:
    type: file
    path: ./providers/nodes.yaml
    health-check:
      interval: 0
```

!!! note "未实现的 Mihomo `proxy-providers` 字段"
    `proxy`、`filter`、`exclude-filter`、`exclude-type`、`override`、`payload`、`size-limit`、`dialer-proxy`、`health-check.expected-status`、`health-check.timeout` 均未定义。

---

## 规则提供者（`rule-providers`） { #rule-providers }

支持 **`http`**、**`file`** 与 **`inline`** 三种类型，并在路由初始化时后台异步加载。

### 行为（`behavior`）与格式（`format`）

- **`behavior`**（必填）：
    - `domain`：构建为高效 `DomainSet`，支持精确域名、`*.example.com`（单级通配）、`.example.com`（仅子域）、`+.example.com`（自身及所有子域）。
        - **v0.12.2** 会遍历所有通配符分支。加载 YAML 或文本规则时，ClashRS 按 `.`、`。`、`．`、`｡` 拆分域名，仅对非 ASCII 标签按 IDNA 规则转换为 Punycode，再将域名转为小写并去掉末尾的一个点。ASCII 标签中的字符不做校验。
        - 在 v0.12.2 中，若标签转换失败或结果为空，或规范化后的域名为空、首个标签之后出现空标签（如 `example..com`），ClashRS 会记录警告并跳过整条规则。
        - **v0.12.1** 不会自动将 Unicode 域名转换为 Punycode。国际化域名请使用小写 Punycode，例如将 `bücher.example` 写为 `xn--bcher-kva.example`。
    - `ipcidr`：构建为 IPv4/IPv6 `CidrTrie`。
    - `classical`：不带目标的常规规则列表（`TYPE,PAYLOAD[,OPTIONS]`，不允许嵌套 `RULE-SET`），自动对 `DOMAIN`、`DOMAIN-SUFFIX`、`DOMAIN-KEYWORD`、无 `no-resolve` 的 `IP-CIDR` 以及 **`IP-ASN`** 建立快速索引。
- **`format`**（可选，默认 `yaml`）：
    - `yaml`：包含 `payload: [...]` 列表的 YAML 对象。
    - `text`：按行分隔的纯文本（自动跳过空行及 `#` / `//` 注释行）。
    - `mrs`：Mihomo Rule Set v1 二进制格式（Zstandard 压缩，magic `MRS\x01`）；**仅支持 `domain` 与 `ipcidr`**，`classical` 下报错。

### 各类型字段汇总

| 类型 | 必填字段 | 可选字段与默认值 |
| --- | --- | --- |
| `http` | `type: http`、`url`、`behavior` | `header`（`{}`）、`interval`（`0`）、`path`（`rules/<md5(url)>`）、`format`（`yaml`）、`inline-rules` / `payload` |
| `file` | `type: file`、`path`、`behavior` | `interval`（无；使用系统文件监听热重载）、`format`（`yaml`）、`inline-rules` / `payload` |
| `inline` | `type: inline`、`behavior`、`inline-rules`（别名 `payload`） | `path`（`rules/<md5(name)>`，运行时不用） |

对于 `http` 与 `file` 规则提供者，当 `format` 为 `yaml` 或 `text` 时，`inline-rules` / `payload` 中的规则会与加载的规则合并。

```yaml
rule-providers:
  ad-domains:
    type: http
    behavior: domain
    format: mrs
    url: "https://rules.example.com/ads.mrs"
    path: ./rules/ads.mrs
    interval: 86400

  lan-cidrs:
    type: file
    behavior: ipcidr
    format: text
    path: ./rules/lan.txt

  custom-inline:
    type: inline
    behavior: classical
    payload:
      - DOMAIN-SUFFIX,internal.example.com
      - IP-CIDR,198.51.100.0/24,no-resolve
```

---

## 入站提供者（`inbound-providers`） { #inbound-providers }

从本地文件或远程 HTTP 动态加载额外 [`listeners`](inbounds/index.md) 列表，内容 YAML 需包含顶层 `listeners:` 字段。

| 类型 | 必填字段 | 可选字段与默认值 |
| --- | --- | --- |
| `http` | `type: http`、`url` | `header`（`{}`）、`interval`（`86400` 秒）、`path`（`inbound_providers/<md5(url)>.yaml`） |
| `file` | `type: file`、`path` | `interval`（`0`，禁用轮询；走文件监听） |

对于 `shadowsocks`、`anytls` 与 `hysteria2` 监听器，修改提供者中的 `users` 列表会直接原地热更新用户凭据，不中断监听端口。

```yaml
inbound-providers:
  server-users:
    type: file
    path: ./inbounds/users.yaml
```
