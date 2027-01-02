# REST API 与外部控制

ClashRS 通过 TCP 和/或本地 IPC（Unix Domain Socket / Windows Named Pipe）提供兼容 Clash 生态的 HTTP 与 WebSocket 控制接口。

## 监听方式、鉴权与安全策略

### TCP 监听（`external-controller`）

- 以冒号开头的地址（如 `:9090`）会自动补全为 `127.0.0.1:9090`。
- **非回环地址强制安全检查**：监听任何非本机回环地址（如 `0.0.0.0:9090`）时，**必须同时设置**非空 `secret` 和 CORS 允许来源（`external-controller-cors` 或 `cors-allow-origins`），否则控制接口会拒绝启动。
- **鉴权**：配置非空 `secret` 后，HTTP 请求需携带 `Authorization: Bearer <secret>`，WebSocket 握手亦支持 `?token=<secret>`。密钥采用恒定时间比较（`aws_lc_rs`），且 debug/trace 日志会自动剥离 `?token=` 查询参数。`/ui`、`/ui/*` 以及带 `Origin` 头的 `OPTIONS` 预检请求免鉴权。启用 MCP 时，`/mcp` 还接受本机 AI 智能体的 OAuth 访问令牌；OAuth 端点不校验 secret，但只响应回环地址，详见 [MCP 与 AI 助手](../guides/mcp.md)。
- **CORS**：允许方法为 `GET`、`POST`、`PUT`、`PATCH` 与 `DELETE`，允许请求头 `Authorization` 与 `Content-Type`，默认开启 `allow-private-network: true`。
- **跨站 `Origin` 与 DNS 重绑定（`Host`）防护**：
    - 对 TCP 监听上的所有 HTTP 与 WebSocket 请求生效（不带 `Origin` 头的非浏览器客户端不受 `Origin` 校验影响）。
    - **默认 `Origin` 策略**（未显式配置 CORS 来源时）：配置非空 `secret` 时默认允许 `*`；未配置 `secret`（仅限回环监听）时**仅允许**回环来源（`localhost`、`*.localhost`、`127.0.0.1`、`[::1]`）。被拒绝的来源会收到 `403 Forbidden`（`"forbidden origin"`）。
    - **DNS 重绑定（`Host`）校验**：在未设置 `secret` 且未配置 `*` 来源的回环监听上启用，拒绝非回环且不匹配已配置来源主机的 `Host` 请求头并返回 `403 Forbidden`（`"forbidden host"`）；设置 `secret` 后自动关闭，以便反向代理正常工作。

### IPC 监听（`external-controller-ipc` / `--controller-ipc`）

- **Unix**：Unix Domain Socket（自动创建父目录，绑定前自动清理同名旧 socket 文件）。
- **Windows**：Named Pipe（如 `\\.\pipe\clash-rs`），通过 SDDL 安全描述符控制访问权限（`--controller-pipe-sddl` 或 `LISTEN_NAMEDPIPE_SDDL`，默认 `D:(A;;GRGW;;;BU)(A;;GRGW;;;SY)`）。在服务已连接客户端的同时持续保持可用的监听实例以支持并发连接。
- **无 Token 鉴权**：IPC 依赖操作系统文件/管道权限，不使用 `secret`。
- **独立运行**：TCP 与 IPC 控制器相互独立运行，其中任一监听失败不会停止另一个。

### MCP（`mcp.enable`）

默认（`mcp.enable: true`）情况下，控制器还会提供 MCP 端点 `/mcp`、AI 智能体登录用的 OAuth 端点，以及管理已授权智能体的 `/mcp/clients`。这些路由有单独的 CORS 规则，额外允许 `MCP-Protocol-Version`、`Mcp-Method`、`Mcp-Name` 请求头。详见 [MCP 与 AI 助手](../guides/mcp.md)。

### WebSocket 路径自动重写

凡携带 WebSocket 升级头（`Connection: upgrade` 与 `Upgrade: websocket`）且路径不以 `/ws` 开头的请求，中间件会自动在内部重写为 `/ws<path>` 并保留查询参数。因此客户端直接连接 `/connections` 或 `/ws/connections` 均可正常工作。

---

## 接口完整参考

### 系统与 Web 面板

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/` | 欢迎/存活接口，返回 `{"hello": "clash-rs"}`。 |
| `GET` | `/version` | 返回 `{"version": "<version>", "meta": false}`（非空时附带 `commit`）。 |
| `POST` | `/restart` | 1 秒后重启进程（保留原 CLI 参数、环境变量及启动工作目录）。返回 `{"status": "ok"}`、`404`（嵌入式）或 `409`（升级进行中）。 |
| `POST` | `/upgrade` | 从 GitHub Releases 下载并原地升级二进制（校验 SHA-256 与 `-V`，备份旧程序至 `<exe>.old`，1 秒后重启）。详见下方说明。 |
| `GET` | `/ui`、`/ui/`、`/ui/{*path}` | 提供 `external-ui` 静态资源；未配置或为空时回退至内置面板（`dashboard` 特性）。免鉴权。 |

!!! note "`POST /restart` 与 `POST /upgrade` 详情"
    - **`POST /restart`**：保留初始启动工作目录（在 `--compatibility` 下尤为重要）。嵌入式运行时返回 JSON 格式 `404 Not Found`；升级持锁期间返回纯文本 `409 Conflict`（`"an upgrade is in progress"`）。
    - **`POST /upgrade` 查询参数**：`channel`（`""`、`"auto"` 或 `"release"`）与 `force=true`（即使已是最新版本也强制重新安装）。
    - **`POST /upgrade` 状态码**：`200 OK`（升级校验通过并已安排重启）、`400 Bad Request`（无效 `channel`）、`404 Not Found`（嵌入式运行）、`409 Conflict`（已有升级正在进行）、`500 Internal Server Error`（未传 `force=true` 时已是最新版，或下载/校验/安装失败）。

### 配置与 GeoData

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/configs` | 返回当前运行配置摘要（各端口、`bind-address`、`mode`、`log-level`、`ipv6`、`unified-delay`、`allow-lan`、`listeners`、`lan-ips`、`dns-listen`）。 |
| `PUT` | `/configs` | 全量重载配置：按 `payload`、`path`（`SafePaths` 校验）或启动配置加载（支持可选 `?force=`）；完成后返回 `204` 或 `500`。 |
| `PATCH` | `/configs` | 运行时局部更新端口、`bind-address`、`mode`、`log-level`、`ipv6`、`unified-delay`、`allow-lan`。返回 `202 Accepted`。 |
| `POST` | `/configs/geo` | 在线更新 GeoData（Country/ASN MMDB、GeoSite；60s 超时、原子回滚）并清空 DNS 缓存；返回 `204`、`200` 或 `500`。 |
| `POST` | `/upgrade/geo` | `POST /configs/geo` 的 Mihomo 兼容别名。 |

- **`PUT /configs`**：支持 Mihomo 兼容的可选查询参数 `?force=` 与 JSON 体 `{"path"?: string, "payload"?: string}`——提供 `payload` 时直接解析 YAML；否则若 `path` 非空经 `SafePaths` 校验后加载；均为空时重载启动配置文件。等待重载完成后返回：成功 `204 No Content`，失败返回 `500` 及 `{"message": "..."}`。
- **`PATCH /configs`**：支持修改 `port`、`socks-port`、`redir-port`、`tproxy-port`、`mixed-port`、`bind-address`、`mode`、`log-level`、`ipv6`、`unified-delay`、`allow-lan`；`allow-lan` 实时生效无需重启监听器，端口/绑定地址变更仅重启受影响的监听器。
- **`POST /configs/geo`**：更新成功返回 `204 No Content`，未配置任何 GeoData 源时返回 `200 OK` 及 `{"updated": false}`，出错返回 `500`。

### 代理与代理组

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/proxies` | 获取所有代理与代理组（`{"proxies": {...}}`）。响应中会省略代理凭据（`password`、`uuid`）。 |
| `GET` | `/proxies/{name}` | 获取单个代理或代理组详情（不存在返回 `404`）。响应中会省略代理凭据（`password`、`uuid`）。 |
| `PUT` | `/proxies/{name}` | 切换 `select` 组节点或锁定/解锁 `url-test` 组（体 `{"name": "<target>"}`；受 `profile.store-selected` 持久化），返回 `202`。 |
| `GET` | `/proxies/{name}/delay` | 单节点/代理组测速。必填参数：`?url=<test_url>&timeout=<ms>`。返回 `{"delay": <ms>, "overall": <ms>}`。 |
| `GET` | `/group` | 获取所有代理组列表（`{"proxies": [...]}`）。 |
| `GET` | `/group/{name}` | 获取单个代理组详情（非组或不存在返回 `404`）。 |
| `GET` | `/group/{name}/delay` | 测试代理组及全部成员延迟（必填 `?url=&timeout=`，传空 `url=` 使用组配置 URL）。返回 `{"<group_name>": <ms>}`。 |
| `GET` | `/group/{name}/decision` | **ClashRS 扩展**：查看 `smart` 组针对某个目标给各成员的评分（其他组返回 `400`）。使用[目标参数](#target-parameters)。 |

对于 `GET /group/{name}/delay`，`url` 与 `timeout` 两个查询参数均须提供以通过解析；若代理组已配置测速 URL 可传空值 `url=`，当组自身未配置或为空时回退使用 `?url=`。

### 提供者（Providers）

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/providers/proxies` | 获取所有代理提供者（`{"providers": {...}}`）。 |
| `GET` | `/providers/proxies/{provider}` | 获取单个代理提供者详情。 |
| `PUT` | `/providers/proxies/{provider}` | 触发刷新指定代理提供者（`202 Accepted`）。 |
| `GET` | `/providers/proxies/{provider}/healthcheck` | 触发指定代理提供者健康检查（`202 Accepted`）。 |
| `GET` | `/providers/proxies/{provider}/{proxy}` | 获取提供者中单个节点详情。 |
| `GET` | `/providers/proxies/{provider}/{proxy}/healthcheck` | 对提供者中单个节点测速（`?url=...&timeout=...`）。 |
| `GET` | `/providers/rules` | 获取所有规则提供者（`{"providers": {...}}`）。 |
| `GET` | `/providers/rules/{provider}` | 获取单个规则提供者详情。 |
| `PUT` | `/providers/rules/{provider}` | 触发刷新规则提供者（`202 Accepted`）。 |
| `GET` | `/providers/rules/{provider}/rules` | **ClashRS 扩展接口**：返回该规则提供者的前 500 条规则（`{"rules": [...]}`）。 |
| `GET` | `/providers/rules/{provider}/match` | **ClashRS 扩展接口**：测试 `?target=<host:port>` 是否命中该规则提供者（`{"match": <bool>, "rule": "<matching rule>"}`）。 |

### 规则、连接、流聚合与监控

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/rules` | 获取当前全部路由规则（`{"rules": [...]}`）。 |
| `GET` | `/rules/preview` | **ClashRS 扩展**：查看某个目标会命中哪条规则和哪个出站，不实际连接。使用[目标参数](#target-parameters)。 |
| `POST` | `/rules/preview` | 同上，但用请求里给出的候选规则列表。请求体：`{"host": ..., "port": ..., "network": ..., "rules": ["DOMAIN,example.com,DIRECT", ...]}`。 |
| `GET` | `/connections` | HTTP 返回当前活跃连接快照；WebSocket 升级后按周期推送快照（可选 `?interval=<secs>`，默认 `1`）。 |
| `DELETE` | `/connections` | 关闭所有活跃连接。 |
| `DELETE` | `/connections/{id}` | 按 UUID 关闭单个连接。 |
| `GET` | `/flows` | **ClashRS 扩展**：按 `(dst_host, dst_port, protocol)` 聚合流统计，支持 `?top`、`?include_closed` 与 WS `?interval`（见下）。 |
| `GET` | `/memory` | HTTP 返回 `{"inuse", "oslimit"}` 字节数；WS 按 `?interval=<secs>` 推送（默认 `1`，`0` 钳制为 `1`）且 `oslimit` 一致。 |
| `GET`（WS） | `/traffic`（或 `/ws/traffic`） | WebSocket 每秒推送实时速率 `{"up": <B/s>, "down": <B/s>}`。 |
| `GET`（WS） | `/logs`（或 `/ws/logs`） | WebSocket 推送实时 `LogEvent` JSON 日志流（消费滞后时跳过旧条目而非关闭连接）。 |
| `GET`（WS） | `/ws/events` | **ClashRS 扩展**：以 JSON 推送核心事件（`runId`、`id`、`timestamp`、`type`、`severity`、`source`、`data`）的 WebSocket 流。先补发最近的事件；带上 `?run_id=<runId>&since=<id>` 可从断点继续。 |
| `GET` | `/user-stats` | **ClashRS 扩展接口**：返回并清零自上次调用以来按 `inboundUser` 累计的流量（`{"<user>": {"upload": <bytes>, "download": <bytes>}}`）。 |

- **`GET /flows` 参数**：`?top=<1..=500>`（默认 `20`）、`?include_closed=<bool>`（默认 `true`）；WebSocket 升级支持 `?interval=<secs>`（默认 `5`）。

### 缓存与 DNS

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `POST` | `/cache/fakeip/flush` | 清空 Fake-IP 映射缓存（未开启 Fake-IP 返回 `400`，成功返回 `204`）。 |
| `POST` | `/cache/dns/flush` | 清空 DNS 响应缓存（`204 No Content`）。 |
| `GET` | `/dns/query` | 调用内置 DNS 解析器查询（系统解析器模式下返回 `400`）。必填参数：`?name=<domain>&type=<RRType>`（大小写不敏感，未知 `type` 返回 `400`；v0.14.1 及更早版本会当作 `A`），返回 DoH JSON 响应。 |
| `GET` | `/dns/stats` | **ClashRS 扩展**：DNS 解析统计，包括缓存命中率（使用系统解析器时返回 `501`）。 |

### 诊断

以下都是 **ClashRS 扩展**。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/diagnostics/network` | 像客户端一样实际连接目标（限时 5 秒），返回命中的规则、经过的代理和各阶段耗时。使用[目标参数](#target-parameters)。 |
| `GET` | `/diagnostics/proxies/quality` | 各代理自上次重启或统计重置以来的连接质量与流量合计。 |
| `GET` | `/diagnostics/proxies/quality/{id}` | 单个代理的近期样本，`id` 为列表里的 `proxyId`。 |

#### 目标参数 { #target-parameters }

`?host=<域名或 IP>` 必填；`port` 默认 `443`；`network` 为 `tcp`（默认）或 `udp`。

## `curl` 调用示例

```bash
# 查看版本
curl -H "Authorization: Bearer change-me" http://127.0.0.1:9090/version

# 运行时切换路由模式
curl -X PATCH http://127.0.0.1:9090/configs \
  -H "Authorization: Bearer change-me" \
  -H "Content-Type: application/json" \
  -d '{"mode": "global"}'

# 切换 PROXY 代理组选中节点
curl -X PUT http://127.0.0.1:9090/proxies/PROXY \
  -H "Authorization: Bearer change-me" \
  -H "Content-Type: application/json" \
  -d '{"name": "vless-reality"}'

# 通过 Unix Domain Socket 查询内置 DNS
curl --unix-socket /tmp/clash-rs.sock \
  "http://localhost/dns/query?name=example.com&type=A"
```
