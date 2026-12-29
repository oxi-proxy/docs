# 服务端与多用户部署

ClashRS 支持通过 **`shadowsocks`**（含 Shadowsocks 2022 EIH）、**`anytls`** 与 **`hysteria2`** 监听器作为多协议、多用户代理服务端运行。结合 `inbound-providers`、`IN-USER` 路由规则与 `GET /user-stats` 接口，可以实现无中断用户热更新、按用户分流以及按用户流量统计。

## 架构概览 { #architecture }

| 核心组件 | 在多用户服务端中的作用 | 详细文档 |
| --- | --- | --- |
| `shadowsocks` / `anytls` / `hysteria2` 监听器 | 带认证的协议入站，通过 `users`（`name` + `password`）区分多用户 | [协议入站](../config/inbounds/protocols.md) |
| 监听器级 `allow-lan: true` | 保持顶层 `allow-lan: false`，仅在对外协议端口上放行远端连接 | [安全模型与安全路径](security.md#inbound-allow-lan) |
| `certificate` 与 `private-key` | `anytls` 与 `hysteria2` 的 TLS 证书链与私钥（`SafePaths` 内的文件或内联 PEM） | [TLS 证书与私钥](../config/types.md#tls-certificates) |
| `inbound-providers` | 从本地文件（系统文件监听）或 HTTP 接口加载 `listeners:`；修改 `users` 时原地热更新，不中断监听端口 | [入站提供者](../config/providers.md#inbound-providers) |
| `IN-USER` 规则 | 按认证用户名执行分流、访问限制或出站网卡绑定 | [路由规则](../config/rules.md) |
| `GET /user-stats` | 读取并清零按用户统计的上下行字节数 | [REST API 与外部控制](../reference/api.md) |

---

## TLS 证书与安全路径（`SafePaths`） { #tls-and-safe-paths }

`anytls` 与 `hysteria2` 监听器的 `certificate` 与 `private-key` 支持两种配置形式：

1. **文件路径**：相对 `-d` 解析，并受 [安全路径](security.md#safe-paths) 约束；
2. **内联 PEM 文本**：内容包含 `-----BEGIN`（适合由密钥管理系统动态渲染配置）。

两个字段必须**同时提供**或**同时省略**（同时省略时会生成自签 `localhost` 证书，仅适用于本地测试）。

!!! tip "使用 Let's Encrypt 等外部 ACME 证书"
    `SafePaths` 禁止允许根目录**之下**出现符号链接（例如 `/etc/letsencrypt/live/<domain>/fullchain.pem` 指向 `../../archive/` 的符号链接）。生产环境建议在 ACME 续期钩子中将新证书复制到工作目录 `-d` 内的 `/etc/clash/certs/` 并收紧文件权限，避免直接软链到外部目录。

---

## 主配置与无中断用户热更新 { #config-blueprint }

建议在主配置 `config.yaml` 中保留全局安全边界、路由规则与 `inbound-providers` 声明，将多用户协议监听器拆分到独立的提供者文件（或带 `header` 鉴权的 HTTP 接口）中维护。

=== "主配置（`config.yaml`）"

    ```yaml title="/etc/clash/config.yaml"
    mode: rule
    log-level: info
    allow-lan: false
    ipv6: true

    # 控制接口仅绑定回环地址（或改用 external-controller-ipc）供本机统计脚本访问
    external-controller: 127.0.0.1:9090
    secret: "replace-with-a-strong-secret"
    mcp:
      enable: false

    geosite: geosite.dat

    inbound-providers:
      server-users:
        type: file
        path: ./inbounds/users.yaml
        interval: 0 # 使用操作系统文件监听自动热重载

    # 可选出站代理（用于将特定用户转发至下一跳节点）
    proxies:
      - name: egress-jp
        type: anytls
        server: jp.example.net
        port: 443
        password: "replace-with-egress-password"
        sni: jp.example.net
        udp: true

    rules:
      # 阻止公网客户端访问回环及 RFC1918 私网地址
      - IP-CIDR,127.0.0.0/8,REJECT,no-resolve
      - IP-CIDR,10.0.0.0/8,REJECT,no-resolve
      - IP-CIDR,172.16.0.0/12,REJECT,no-resolve
      - IP-CIDR,192.168.0.0/16,REJECT,no-resolve

      # 使用 IN-USER 与逻辑组合规则按用户分流
      - IN-USER,alice,egress-jp
      - AND,((IN-USER,bob),(GEOSITE,cn)),DIRECT,interface=eth0
      - MATCH,DIRECT
    ```

=== "入站提供者（`inbounds/users.yaml`）"

    ```yaml title="/etc/clash/inbounds/users.yaml"
    listeners:
      # Shadowsocks 2022 多用户 EIH（TCP + UDP）
      - name: ss2022-server
        type: shadowsocks
        listen: "::"
        port: 8388
        allow-lan: true
        cipher: 2022-blake3-aes-128-gcm
        password: "REPLACE_WITH_BASE64_SERVER_PSK"
        udp: true
        users:
          - name: alice
            password: "REPLACE_WITH_BASE64_ALICE_KEY"
          - name: bob
            password: "REPLACE_WITH_BASE64_BOB_KEY"

      # AnyTLS（TCP + UoT v2），监听 8443/TCP 并配置主动探测回落
      - name: anytls-server
        type: anytls
        listen: "::"
        port: 8443
        allow-lan: true
        password: "fallback-unused-when-users-non-empty"
        certificate: certs/fullchain.pem
        private-key: certs/privkey.pem
        fallback: 127.0.0.1:80
        users:
          - name: alice
            password: "alice-anytls-password"
          - name: bob
            password: "bob-anytls-password"

      # Hysteria2（QUIC/UDP），与 AnyTLS 共用 8443 端口的 UDP
      - name: hy2-server
        type: hysteria2
        listen: "::"
        port: 8443
        allow-lan: true
        password: "fallback-unused-when-users-non-empty"
        certificate: certs/fullchain.pem
        private-key: certs/privkey.pem
        users:
          - name: alice
            password: "alice-hy2-password"
          - name: bob
            password: "bob-hy2-password"
    ```

### 协议与热更新关键说明

- **无中断用户热更新**：编辑 `./inbounds/users.yaml` 中的 `users` 列表（或刷新 `http` 入站提供者）时，`shadowsocks`、`anytls` 与 `hysteria2` 会**原地更新用户凭据**，无需关闭监听套接字，也不中断无关连接。
- **HTTP 入站提供者**：如需从中心控制面拉取 `listeners:`，可将类型改为 `type: http` 并配置 `url`、可选 `header`（如 `Authorization`）、`interval`（默认 `86400` 秒）与本地缓存 `path`。详见 [入站提供者](../config/providers.md#inbound-providers)。
- **凭据语义**：
    - **`shadowsocks`**：`password` 是 Shadowsocks 2022 多用户 EIH 的服务端 PSK；每条 `users[].password` 必须是符合算法密钥长度的 Base64 用户密钥（`2022-blake3-aes-128-gcm` 为 16 字节，`2022-blake3-aes-256-gcm` / `2022-blake3-chacha20-ietf-poly1305` 为 32 字节）。
    - **`anytls` 与 `hysteria2`**：YAML 中仍需保留 `password` 字段（单用户回退）；当 `users` 非空时以 `users` 为准。`anytls` 在校验阶段会拒绝重复的用户密码。
- **主动探测伪装（`anytls.fallback`）**：未通过密码认证的 TLS 连接会被转发至 `fallback`（`host:port`），且转发运行在握手超时之外；未配置时直接丢弃。
- **端口复用**：`anytls` 使用 TCP，而 `hysteria2` 使用 UDP（QUIC），因此两者可在同一台主机上共用 `8443`（或 `443`）端口。

---

## 按用户分流（`IN-USER`） { #per-user-routing }

所有经认证的入站会话都会将命中的 `users[].name` 记录为 `inbound_user`，可在 `rules` 中通过 `IN-USER` 单独匹配或结合 `AND` / `OR` / `NOT` 组合使用（详见 [路由规则](../config/rules.md)）：

```yaml
rules:
  - IN-USER,alice,egress-jp
  - AND,((IN-USER,bob),(DST-PORT,25)),REJECT
  - AND,((IN-USER,bob),(GEOSITE,cn)),DIRECT,interface=eth0
  - MATCH,DIRECT
```

- `IN-USER` 对 `users[].name` 执行**精确匹配**，且载荷不能为空。
- 在多网卡服务器上，可在最外层规则末尾附加 `interface=<iface>`，将特定用户的出站流量绑定到指定出口网卡。

---

## 按用户流量统计（`GET /user-stats`） { #traffic-accounting }

ClashRS 为每个已认证的 `inbound_user` 累计上下行字节数，并通过 `GET /user-stats` 对外提供（详见 [REST API 与外部控制](../reference/api.md)）：

```bash
curl -sS -H "Authorization: Bearer replace-with-a-strong-secret" \
  http://127.0.0.1:9090/user-stats
```

返回示例：

```json
{
  "alice": { "upload": 10485760, "download": 52428800 },
  "bob": { "upload": 2097152, "download": 8388608 }
}
```

!!! warning "读取即清零语义"
    每次调用 `GET /user-stats` 都会**返回并重置**内部按用户流量计数器。请确保仅由单一采集脚本定时拉取，并将返回的增量累加写入外部计费或监控存储。

---

## 校验与生产加固清单 { #hardening-checklist }

1. **重载或重启前执行严格校验**：

    ```bash
    clash-rs -d /etc/clash -c config.yaml -t --strict-config
    ```

2. **以最小权限通过 `systemd` 运行**：
    - 若监听 `443` 等特权端口，请授予 `CAP_NET_BIND_SERVICE`，并设置 `LimitNOFILE=1048576` 以支撑高并发连接（参见 [命令行、环境变量与构建特性](../reference/cli.md) 中的 `systemd` 示例）。
3. **收紧控制器访问范围**：
    - 将 `external-controller` 仅绑定至 `127.0.0.1:9090`（并配置强 `secret`），或通过受权限保护的 Unix Domain Socket（`external-controller-ipc`）访问。若必须对外暴露 TCP，请同时配置 `secret` 与精确的 `external-controller-cors.allow-origins`。
4. **关闭无头服务端不需要的入口**：
    - 保持顶层 `allow-lan: false`（仅在带认证的协议监听器上设置 `allow-lan: true`）。
    - 不需要 AI 工具时设置 `mcp: { enable: false }`。
5. **在低内存 VPS 上配置内存限制**：
    - 可在 `systemd` 环境变量中设置 `CLASH_RS_MEM_LIMIT_MB`（以及可选的 `CLASH_RS_MEM_HARD_RATIO`）以控制内存占用与连接驱逐，详见 [运行时环境变量](../reference/cli.md)。
