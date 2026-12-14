# MCP 与 AI 助手

ClashRS 内置 [Model Context Protocol](https://modelcontextprotocol.io/)（MCP）服务端，Claude Code 等 AI 智能体可以直接查看和控制运行中的内核：解释某个目标会怎么路由、查看连接失败、推荐规则、切换节点等。内置面板也提供 **AI 助手**页面，用你选择的模型通过同一套工具对话。

MCP 由外部控制器在 `/mcp` 提供，使用 MCP 协议版本 `2026-07-28`（无状态 Streamable HTTP），也兼容使用旧版本协议的客户端。

## 启用

MCP 已编译进默认（`standard`）构建，只要设置了 `external-controller` 或 `external-controller-ipc` 就会开启。如需关闭：

```yaml
mcp:
  enable: false
```

| 键 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `mcp.enable` | `bool` | `true` | 在外部控制器的 `/mcp` 提供 MCP，以及智能体登录用的 OAuth 端点。 |

MCP 没有单独的监听端口，直接使用控制器自身的 TCP 和 IPC 监听。经 IPC 访问时，`/mcp` 与其他 API 一样依赖操作系统权限；智能体登录和面板需要 TCP 监听。已授权的智能体及签发令牌用的密钥保存在工作目录（`-d`）下的 `mcp.yaml` 中，在首次授权智能体时创建（Unix 上权限为 `0600`）。撤销单个智能体请使用 **设置 → MCP** 或下方 API；要一次性撤销所有智能体，请停止 ClashRS、删除该文件后再启动。ClashRS 运行时删除该文件不会生效，下次登录还会重新写入。

## 谁可以调用 `/mcp`

| 调用方 | 认证方式 | 来源 |
| --- | --- | --- |
| 面板与脚本 | `Authorization: Bearer <secret>`，使用控制器的 `secret`；拥有全部权限 | 控制器监听到的任何地址 |
| AI 智能体（Claude Code 及其他 MCP 客户端） | 在浏览器中批准后获得的 OAuth 2.1 访问令牌 | 仅限本机：请求的 Host 必须是 `localhost`、`127.0.0.1` 或 `[::1]` |
| 未设置 `secret` 时的任何人 | 无需认证；拥有全部权限，包括写入与管理工具 | 仅限本机，且只接受原生客户端或回环地址上的网页；未设置 secret 的控制器不能绑定非回环地址 |

OAuth 端点（`/.well-known/oauth-protected-resource[/mcp]`、`/.well-known/oauth-authorization-server`、`/.well-known/openid-configuration`、`/oauth/authorize`、`/oauth/token`）不经过控制器的 secret 校验。这些端点以及携带 OAuth 令牌的 `/mcp` 请求，要求对端和 `Host` 均为回环地址，并拒绝非回环地址的浏览器 `Origin`。授权页（`/oauth/authorize`）只接受其自身的来源。

## 接入 AI 智能体

让智能体连接本机控制器的 `/mcp` 地址。以 Claude Code 为例：

```sh
claude mcp add --transport http clash-rs http://127.0.0.1:9090/mcp
```

控制器设置了 `secret` 时，智能体首次使用会打开 ClashRS 提供的授权页。未设置 `secret` 时，本机智能体直接以全部权限连接，不经过此页；如需逐个批准智能体并限制其权限，请设置 `secret`。

1. 页面显示智能体名称及其元数据所在的站点。
2. 选择授予的权限。读取权限始终包含。**写入**和**管理**仅在智能体申请时出现：写入默认勾选（取消勾选即为只读），管理默认不勾选。
3. 输入控制器的 `secret`（若已设置）后批准。一分钟内输错五次后，页面会暂时拒绝继续尝试。

智能体通过 [Client ID Metadata Document](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/) 注册：客户端 ID 是一个 HTTPS 地址，由 ClashRS 拉取。不使用动态注册，也无需预先登记。ClashRS 只从公网地址拉取这些文档，并且直接连接校验过的那个地址。

| 权限范围 | 允许的操作 |
| --- | --- |
| `clash:read` | 所有只读工具 |
| `clash:write` | 易于撤回的修改：选择节点、切换模式、关闭连接、清空 DNS 缓存、修改运行时设置、更新 Provider |
| `clash:admin` | 影响较大的操作：重新加载配置、重启、下载新的地理数据库 |

调用缺少权限的工具会返回 `403` 和 `insufficient_scope`，智能体可以据此向你申请更多权限。这要求客户端发送 `Mcp-Method` 和 `Mcp-Name` 头（协议 `2026-07-28`）；旧版客户端，以及没有写入权限却传入测试 `url` 的调用，会收到工具错误。访问令牌有效期为 1 小时；刷新令牌有效期 30 天，每次使用都会轮换，重复使用旧的刷新令牌会撤销该智能体。

### 管理已授权的智能体

面板的 **设置 → MCP** 中列出已授权的智能体及其最近使用时间，并可撤销。也可以用控制器 secret 通过 API 操作：

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/mcp/clients` | 返回 `{"clients": [...]}`，每项含 `id`、`clientId`、`clientName`、`scope`、`createdAt`、`lastUsed`（Unix 秒，首次使用前为 `null`）。 |
| `DELETE` | `/mcp/clients/{id}` | 撤销智能体。成功返回 `204`，不存在返回 `404`。 |

## 工具

每个工具都声明了 `readOnlyHint`；管理类工具设置了 `destructiveHint: true`，客户端可据此在执行前征求确认。

| 工具 | 权限 | 说明 |
| --- | --- | --- |
| `get_status` | 读取 | 版本、运行模式、流量总量与速率、内存、连接数 |
| `list_proxies` | 读取 | 代理组及当前选择，或某个组的成员 |
| `test_delay` | 读取 | 通过某个代理或代理组测延迟；只要传入 `url`（即使是默认地址）就需要写入权限，只读测试请省略该参数 |
| `test_group_members` | 读取 | 测试代理组内每个成员的延迟；只要传入 `url`（即使是默认地址）就需要写入权限，只读测试请省略该参数 |
| `list_rules` | 读取 | 按匹配顺序列出路由规则 |
| `explain_route` | 读取 | 解释某个目标的路由：模式、命中的规则、目标及各代理组选择的链路；不会建立连接 |
| `list_connections` | 读取 | 当前连接及其规则和链路 |
| `get_flows` | 读取 | 按流量排序的主要目标 |
| `dns_query` | 读取 | 使用 ClashRS 的解析器解析域名 |
| `get_config` | 读取 | 当前通用设置 |
| `get_recent_logs` | 读取 | 最近的日志（保留最近 1000 行，默认返回 100 行），可按级别或文本筛选 |
| `list_proxy_providers`、`healthcheck_proxy_provider` | 读取 | 代理 Provider（订阅）及其健康状态 |
| `list_rule_providers`、`match_rule_provider` | 读取 | 规则 Provider，以及某个域名或 IP 是否在其中 |
| `list_connection_failures` | 读取 | 最近失败的出站连接：目标、出站、规则与错误 |
| `suggest_rules` | 读取 | 根据最近的失败推荐规则（见下文） |
| `audit_config` | 读取 | 配置体检（见下文） |
| `check_leaks` | 读取 | DNS 与路由泄露检测（见下文） |
| `select_proxy`、`set_mode`、`close_connections`、`flush_dns_cache` | 写入 | 切换节点或模式、关闭连接、清空 DNS 缓存 |
| `update_config`、`update_proxy_provider`、`update_rule_provider` | 写入 | 运行时配置修改（`update_config` 不会写回配置文件）与刷新 Provider |
| `reload_config`、`restart`、`update_geo_databases` | 管理 | 从文件或 YAML 文本重新加载配置、重启进程、更新地理数据库 |

!!! note "本地进程信息隐私保护"
    为避免向 AI 模型暴露本机进程信息，MCP 只读工具会在 `list_connections` 中省略 `metadata.process` 与 `metadata.processPath`，并在 `list_rules`、`explain_route`、`list_connections`、`get_flows`、`list_connection_failures` 与 `suggest_rules` 中将 `PROCESS-NAME` / `PROCESS-PATH` 规则的匹配值（含 `AND`/`OR`/`NOT` 逻辑组合内部）脱敏为 `""`。

### 规则推荐

ClashRS 会保留最近 512 次失败的出站连接（TCP 和 UDP）。`suggest_rules` 将这些失败，以及发送了数据却始终没有收到响应的连接，按域名后缀和出站分组，返回 `DOMAIN-SUFFIX` 或 `IP-CIDR` 规则行、建议的目标（经 DIRECT 失败的流量建议走代理组，经代理失败的建议走 DIRECT），以及应插入到哪条规则之前。设置 `verify: true` 时，会分别经 DIRECT 和代理组各发起一次测试连接，不影响代理的健康状态和延迟记录。

推荐结果不会自动生效，也没有可修改配置文件的 MCP 工具：请将其加入配置后重新加载。能自行读写文件的智能体（如 Claude Code）在拥有管理权限时，可以修改文件后调用 `reload_config`。

### 配置体检与泄露检测

`audit_config` 检查当前加载的配置，返回的每条问题都带有严重程度（`high`、`medium`、`low`、`info`）、说明和修复建议：

- **安全：** 对局域网开放却未设置 `authentication` 的 HTTP/SOCKS/mixed 监听；对外监听的控制器使用过短的 secret；CORS 为 `*`。
- **规则：** 缺少最终的 `MATCH`；`MATCH` 之后的规则；重复规则；被前面的 `DOMAIN-SUFFIX` 或 `IP-CIDR` 覆盖的规则。
- **代理组：** 空的或未被使用的代理组；健康检查间隔短于 60 秒；只有一个成员的自动选择组。
- **DNS 与 TUN：** 开启 TUN 但未开启 DNS 或 DNS 劫持；TUN 不路由任何流量；未开启 strict route；`ipv6` 与 `dns.ipv6` 设置不一致。

`check_leaks` 查找绕过代理的流量：

- 未加 `no-resolve` 的 `GEOIP` 和 `IP-CIDR` 规则，会让后面规则才走代理的域名先经 ClashRS 配置的 DNS 服务器解析。
- 查询直接发出的明文 DNS 服务器。它会顺着 `#代理` 跟踪代理组当前的选择，开启 `dns.respect-rules` 时还会看每个服务器匹配的规则。
- TUN 没有接管应答的 DNS 查询，以及在有全局 IPv6 地址的机器上可能绕过 TUN 的 IPv6 流量。

设置 `probe: true` 时，还会通过 `api.ipify.org` 比较经 DIRECT 和经代理看到的公网 IP。不传 `via` 时，规则模式用最终 `MATCH` 的目标，全局模式用 `GLOBAL`；直连模式下没有可比较的代理，除非传入 `via`，否则这一项会报错。它还会通过 `whoami.akamai.net` 显示实际向权威 DNS 发起查询的解析器。两个工具都不会修改任何配置。

## 面板中的 AI 助手 { #ai-assistant-in-the-dashboard }

点击面板顶栏的 **AI 助手**。该页面在浏览器中运行对话，模型通过控制器 secret 调用上述 MCP 工具。非只读的工具，以及指定了测试 URL 的延迟测试，会等待你点击**允许**或**拒绝**后才执行。

在页面上的设置按钮中选择模型：

| 服务商 | 接口地址 | 说明 |
| --- | --- | --- |
| Anthropic | 留空即 `https://api.anthropic.com`，也可填写兼容的中转地址 | 默认 Claude Opus 5.5；提供 Sonnet 5.5 与 Haiku 5.5 作为候选，也可填写任意模型名 |
| OpenAI 兼容 | 任意 Chat Completions 接口，例如 `https://api.openai.com/v1`、DeepSeek、OpenRouter、`http://127.0.0.1:11434/v1`（Ollama）、LM Studio | 模型需支持工具（函数）调用；本地服务可不填密钥 |

- 请求由**浏览器直接发往服务商**，不经过 ClashRS 转发，因此接口需要允许浏览器跨域请求（CORS）。本地服务通常需要手动开启，例如 Ollama 的 `OLLAMA_ORIGINS`。
- API 密钥以明文保存在浏览器的本地存储中，只发送给所配置的接口；请勿在共用的浏览器中保存。
- 工具结果（如连接的主机、DNS 解析结果和日志）会作为对话内容发送给模型服务商。
- 该页面需要内核开启 MCP；若配置了 `mcp.enable: false`，页面会给出提示。
