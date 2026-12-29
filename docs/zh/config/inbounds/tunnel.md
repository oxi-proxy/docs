# 端口转发入站（Tunnel）

Tunnel 入站可将本地端口收到的 TCP 和/或 UDP 流量直接转发到固定的目标地址 `target`。

- **平台 / 特性**：全平台内置。
- **路由行为**：
    - 指定 `proxy`（出站节点或代理组名，支持 `DIRECT`、`REJECT`、`GLOBAL` 以及运行时动态查找的 Provider 节点）时，在任意 `mode` 下均强制走该出站；若目标出站不可用，流量会被丢弃。
    - 省略 `proxy`（或为空字符串）时，走正常的路由规则分发。

## 顶层 `tunnels` 简写

顶层 `tunnels` 同时支持对象映射格式与逗号分隔字符串格式：

```yaml
tunnels:
  - network: [tcp, udp]
    address: 127.0.0.1:1053
    target: 192.0.2.53:53
    proxy: DIRECT
  - "tcp,127.0.0.1:8443,example.org:443"
  - "tcp/udp,127.0.0.1:5353,1.1.1.1:53,PROXY"
```

### 映射字段

| YAML 键名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `network` | `list["tcp" \| "udp"]` | 是 | 非空协议列表（`tcp`、`udp`）。 |
| `address` | `string` | 是 | 本地监听 `host:port`（空主机或 `*` 解析为 `0.0.0.0`，`localhost` 解析为 `127.0.0.1`）。 |
| `target` | [`SocksAddr`](../types.md#socksaddr) | 是 | 固定转发目标 `host:port`（端口不能为 `0`）。 |
| `proxy` | `string` | 否 | 固定出站或代理组名；省略则走常规规则路由。 |

### 字符串格式

```text
network,address,target[,proxy]
```

- `network` 用 `/` 分隔多协议（如 `tcp`、`udp`、`tcp/udp`）。
- 相同 `(listen, port, transport)` 重复定义会报配置错误。
- 生成的监听器名形如 `tunnel-<networks>-<listen>`。顶层 `tunnels` 简写仍对非回环监听地址显式设置 `allow-lan: true`、对回环地址设置 `allow-lan: false`（即 `!listen.ip().is_loopback()`），不受顶层 `allow-lan` 影响；`fw-mark` 继承顶层 `routing-mark`。

## 命名监听器写法（`listeners` + `type: tunnel`）

也可将 `address` 拆分为 `listen` 与 `port`，作为命名监听器配置：

```yaml
listeners:
  - name: dns-tunnel
    type: tunnel
    listen: 127.0.0.1
    port: 1053
    network:
      - tcp
      - udp
    target: 192.0.2.53:53
    proxy: DIRECT
```

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`type`、`listen`、`port`、`fw-mark` | 通用字段 | 是（`fw-mark` 可选） | — | 标准监听器字段（`type: tunnel`）。 |
| `allow-lan` | `bool` | 否 | 未设置（继承顶层 `allow-lan`） | 是否允许非本机地址接入；在 TCP 与 UDP 上均强制校验。 |
| `network` | `list["tcp" \| "udp"]` | 是 | — | 监听协议列表（大小写不敏感）。 |
| `target` | [`SocksAddr`](../types.md#socksaddr) | 是 | — | 固定目标 `host:port`。 |
| `proxy` | `string` | 否 | 无 | 固定出站名；省略则走常规路由。 |
