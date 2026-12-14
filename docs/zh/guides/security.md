# 安全模型与安全路径

ClashRS 在文件系统访问、外部控制器、入站监听器以及 AI 智能体接入四个层面默认实施最小暴露边界。这些防护机制在普通模式与 `--compatibility` 兼容模式下均默认生效。

## 安全路径（`SafePaths`） { #safe-paths }

无论普通模式还是兼容模式，ClashRS 默认都将**配置文件中提供的所有外部路径**限定在工作目录（`-d`，缺省为当前目录）以内，覆盖范围包括：

- GeoData 文件（`mmdb`、`asn-mmdb`、`geosite`）
- Provider 本地文件与缓存（`proxy-providers`、`rule-providers`、`inbound-providers`）
- TLS 证书与私钥（`tls-cert`、`tls-key`、`certificate`、`private-key`、`ca-cert`）
- 外部面板目录（`external-ui`）
- WebAssembly 插件文件（`plugins.<name>.path`）
- Naive 出站动态库路径（`cronet-lib-path`）
- 通过 `PUT /configs` 传入的显式配置文件路径

!!! tip "启动配置位于 `-d` 之外"
    启动时仍允许通过 `-c` / `-f` 指定工作目录之外的配置文件；后续向 `PUT /configs` 发送空的 `path` 与 `payload` 重载时，会继续沿用该启动配置路径。

### 允许额外根目录（`SAFE_PATHS`）

在进程环境变量中设置 `SAFE_PATHS` 指定额外允许的绝对目录（Unix 用 `:` 分隔，Windows 用 `;` 分隔）：

```bash
# Linux / macOS
SAFE_PATHS=/srv/providers:/srv/geodata clash-rs -d /etc/clash -c config.yaml
```

```powershell
# Windows PowerShell
$env:SAFE_PATHS = "C:\clash\providers;C:\clash\geodata"
clash-rs -d C:\clash -c config.yaml
```

- 显式列出的根目录本身可以是符号链接或 Windows Junction（启动时解析一次，重叠时取最具体路径）；
- 但根目录之下的任意子路径均**禁止**再出现符号链接或 Windows reparse point。

### 跳过安全路径检查（`SKIP_SAFE_PATH_CHECK`）

将 `SKIP_SAFE_PATH_CHECK` 设为 `1`、`t`、`T`、`true`、`TRUE` 或 `True` 可关闭安全路径检查。`SAFE_PATHS` 与 `SKIP_SAFE_PATH_CHECK` 均仅在启动时读取一次。

---

## 外部控制器暴露边界 { #external-controller-security }

外部控制器（`external-controller` / `external-controller-ipc`）可以查看连接流量、切换节点、重载配置并触发重启或升级。ClashRS 对 TCP 与 IPC 两种监听通道均施加了严格的暴露边界：

- **非回环 TCP 强制要求 `secret` 与 CORS**：将 `external-controller` 绑定到任意非回环地址（如 `0.0.0.0:9090`）时，若未**同时配置**非空 `secret` 和显式 CORS 允许来源（`external-controller-cors` 或 `cors-allow-origins`），控制接口会在启动时直接失败。
- **凭据保护**：Bearer 密钥校验（`Authorization: Bearer <secret>` 或 WebSocket `?token=<secret>`）采用恒定时间比较（`aws_lc_rs`），debug/trace 日志自动剥离 `?token=` 查询参数，`/proxies` 响应也会隐藏出站凭据（`password`、`uuid`）。
- **跨站 `Origin` 与 DNS 重绑定（`Host`）防护**：
  - 对 TCP 监听上的所有 HTTP 与 WebSocket 请求生效（不带 `Origin` 头的非浏览器客户端不受 `Origin` 校验影响）。
  - 未配置 `secret`（仅限回环监听）时，默认 `Origin` 策略**仅允许**回环来源（`localhost`、`*.localhost`、`127.0.0.1`、`[::1]`），同时启用 DNS 重绑定校验并拒绝非回环 `Host` 请求头（返回 `403 Forbidden`）。
  - 配置 `secret` 后会自动关闭 `Host` 校验以便反向代理工作；对外暴露控制端口时建议通过 `external-controller-cors.allow-origins` 精确列出受信任来源，避免使用 `*`。
- **本地 IPC 权限控制**：`external-controller-ipc`（`--controller-ipc`）不使用 `secret`，而是直接依赖操作系统访问控制——Unix Domain Socket 的文件权限，或 Windows Named Pipe 的 SDDL 安全描述符（`--controller-pipe-sddl` / `LISTEN_NAMEDPIPE_SDDL`，默认 `D:(A;;GRGW;;;BU)(A;;GRGW;;;SY)`）。

完整的控制接口配置与鉴权细节，请参阅 [REST API 与外部控制](../reference/api.md)。

---

## 入站 `allow-lan` 隔离 { #inbound-allow-lan }

所有入站类型（`http`、`socks`、`mixed`、`redir`、`tproxy`、`tunnel`、`shadowsocks`、`anytls`、`hysteria2`）均统一强制执行 `allow-lan` 检查：

- **默认仅限本机边界**：顶层 `allow-lan` 默认为 `false`，仅接受来自回环地址或本机任意本地网卡地址的连接（本机接口地址缓存 5 秒；IPv6 链路本地地址按 `scope_id` 匹配）。
- **按监听器粒度放行（推荐）**：保持顶层 `allow-lan: false`，避免顶层端口简写（`port`、`socks-port`、`mixed-port`）暴露给局域网；仅在 `listeners[]` 中需要接收远端流量的命名监听器（如局域网网关 `tproxy` 或带认证的 `shadowsocks` / `anytls` / `hysteria2` 服务端）上单独设置 `allow-lan: true`。
- **动态继承与显式锁定**：未写 `allow-lan` 的监听器会动态继承顶层 `allow-lan`（通过 `PATCH /configs` 修改可实时生效，无需重启监听）；显式设置了 `allow-lan: true` 或 `false` 的监听器则保持固定。（唯一例外是顶层 `tunnels` 简写，其 `allow-lan` 按监听地址直接决定。）
- **认证与自环防护**：若确需将 `http`、`socks` 或 `mixed` 入站开放给局域网，请务必先配置顶层 `authentication`（`["user:pass"]`）。此外，`tproxy` 与 `redir` 均内置自环防护，会自动丢弃目标指向监听器自身绑定端口（任意本机网卡、回环或 IPv4 子网广播地址）的连接。

各入站字段与行为详情，请参阅 [入站概览](../config/inbounds/index.md) 与 [透明代理入站](../config/inbounds/transparent.md)。

---

## MCP 与 OAuth 2.1 边界 { #mcp-boundaries }

只要启用了 `external-controller` 或 `external-controller-ipc`，内置 MCP 服务端就会默认开启（`mcp.enable: true`）。在不需要 AI 工具的无头服务端上，可显式设置 `mcp: { enable: false }` 关闭。

- **OAuth 2.1 仅限本机回环**：OAuth 发现、授权、令牌端点以及携带 OAuth 令牌的 `/mcp` 请求均要求对端地址和 `Host` 为回环地址（`localhost`、`127.0.0.1` 或 `[::1]`），并拒绝非回环的浏览器 `Origin`。已授权智能体与签发密钥保存在工作目录 `-d` 下的 `mcp.yaml` 中（Unix 权限 `0600`）。
- **通过 `secret` 控制本机智能体授权**：未设置控制器 `secret` 时，本机智能体可直接以全部权限（含写入与管理）调用 `/mcp` 而不经过浏览器审批；设置 `secret` 后，智能体首次接入必须通过浏览器授权页（`/oauth/authorize`，每分钟输错 5 次后临时限流）。
- **权限范围分离**：
  - `clash:read`：只读诊断工具（`get_status`、`explain_route`、`audit_config`、`check_leaks` 等）
  - `clash:write`：可逆运行时操作（切换节点、修改模式、关闭连接、刷新 DNS、更新提供者）
  - `clash:admin`：高影响操作（`reload_config`、`restart`、`update_geo_databases`，授权页默认不勾选）
- **本机进程信息脱敏**：为避免向 AI 模型暴露本机进程隐私，MCP 只读工具会在 `list_connections` 中省略 `metadata.process` 与 `metadata.processPath`，并在规则与诊断输出中将 `PROCESS-NAME` / `PROCESS-PATH`（含 `AND`/`OR`/`NOT` 嵌套子规则）载荷脱敏为 `""`。

完整的 OAuth 流程、智能体撤销方式及 `audit_config` 检查项，请参阅 [MCP 与 AI 助手](mcp.md)。
