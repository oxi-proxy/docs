# WebAssembly 出站插件（`plugins:`）

ClashRS 支持将自定义出站代理协议打包为 **WebAssembly Component**（`.wasm`），底层基于 Wasmtime（component-model async / WASI p2 + p3）运行。

- **编译特性**：`plugin`（`plus` 与 `perf` 构建默认包含；**`default` / `standard` 构建未启用**）。未启用 `--features plugin` 时，非空的顶层 `plugins:` 会打印警告，且未知的代理 `type` 会在 YAML 反序列化阶段报错。
- **`connect-via` / `dialer-proxy`**：通过 `host.dialer` 支持 TCP 与 UDP。可作为 `relay` 代理组的第 0 跳，但不能作为 `relay` 的后续跳被拨号（`ConnectorType::None`）。
- **UDP**：首次建连前默认汇报 `true`（避免面板拉取列表时提前实例化）；实际调用 `connect_datagram()` 时会在启动实例后检查插件的 `supports-udp()` 返回值。

```bash
cargo build --locked --release -p clash-rs --features plugin
```

## 配置方式

### 顶层 `plugins:` 映射

在顶层 `plugins:` 中声明各个插件，每个键名都会注册为一个新的出站 `type`：

| YAML 键名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `<plugin-name>.path` | `string` | 是 | `.wasm` WebAssembly Component 文件路径，相对 `-d`（`$CWD`）解析，并受 `SafePaths` 约束。 |

!!! warning "保留协议名不可覆盖"
    插件名不能覆盖任何内置代理类型（如 `ss`、`trojan`、`vmess`、`vless`、`direct`、`reject` 等）；冲突会在配置校验（`-t`）和加载阶段直接拒绝。

### 代理节点字段（`proxies:` / `proxy-providers`）

| YAML 键名 | 别名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | — | `string` | 是 | 全局唯一代理名称。 |
| `type` | — | `string` | 是 | 必须匹配顶层 `plugins:` 中已声明的键名；在 `proxy-providers` 中引用未声明插件的节点会被跳过并打印警告。 |
| `server` | — | `string` | 否 | 可选服务器域名或 IP，用于避开 fake-IP 并填充 `/proxies` 元数据；非字符串值会被拒绝。 |
| `dialer-proxy` | `connect-via` | `string` | 否 | 用于该插件外发连接的前置代理或代理组（`dialer-proxy` 优先于 `connect-via`）；前置代理不可用时直接报错，绝不静默回退至 `DIRECT`。 |
| *(其余键)* | — | 任意 YAML | 否 | 协议自定义选项。整条代理节点的 YAML 映射会被序列化为 JSON 字符串后原样传入 `proxy.create(options: string)`。 |

### 配置示例

```yaml
plugins:
  my-proto:
    path: plugins/my-proto.wasm

proxies:
  - name: custom-node
    type: my-proto
    server: proxy.example.com
    # dialer-proxy: jump-box # 可选：须引用已定义的代理节点或代理组
    port: 443
    token: "secret-token"
    udp: true
```

## WIT 接口概览

插件实现 `package oxi-proxy:plugin@0.1.0;`（`world plugin { import host; export outbound; }`），接口定义位于 `clash-lib/src/proxy/plugin/wit/plugin.wit`：

```wit
package oxi-proxy:plugin@0.1.0;

world plugin {
    import host;
    export outbound;
}
```

### 宿主导入（`host`）

插件运行在空的 `WasiCtx` 沙箱中（无宿主文件系统访问权限、无原始 OS 套接字权限）。所有网络流量都必须经由 `host.dialer` 发出，自动继承 `dialer-proxy`、出站网卡绑定与 `routing-mark`：

| 导入接口 | 说明 |
| --- | --- |
| `log(level, message)` | 向 ClashRS 日志系统输出日志（`trace`、`debug`、`info`、`warn`、`error`）。 |
| `dialer.connect-tcp(addr, tx)` | 向 `addr` 建立 TCP 流；写入 `tx` 的字节发往上游，返回的流输出收到的字节。 |
| `dialer.connect-tls(addr, tls, tx)` | 建立由宿主完成 TLS 握手的加密流（`tls.sni` 默认回退至 `addr.host`，支持 `alpn` 与 `skip-cert-verify`）。 |
| `dialer.bind-udp(remote, tx)` | 绑定面向 `remote` 的 UDP 套接字；写入 `tx` 的数据包发往 `packet.addr`，返回的流输出收到的回复包。 |
| `dialer.resolve(host)` | 通过内核 DNS 解析 `host` 并返回 IP 字面量列表。**配置了 `dialer-proxy` / `connect-via` 时会拒绝调用**，以防止本地 DNS 泄漏。 |

### 插件导出（`outbound`）

| 导出接口 | 说明 |
| --- | --- |
| `proxy.create(options: string)` | 静态构造函数，接收整条 YAML 代理配置序列化后的 JSON 字符串。 |
| `proxy.supports-udp()` | 返回该代理实例是否支持 UDP 转发。 |
| `proxy.connect-stream(dialer, target, tx)` | 处理发往 `target` 的出站 TCP 流，返回下行字节流。 |
| `proxy.connect-datagram(dialer, tx)` | 处理出站 UDP 会话；`tx` 结束表示客户端关闭，插件应随之结束返回的流。 |

## 运行语义与资源限制

- **生命周期与热重载**：每次配置加载仅编译一次 `.wasm` 组件；每个配置的代理节点独占一个 Wasmtime `Store`，在首次建连时惰性启动，并在发生 WebAssembly trap 后自动重启。配置热重载期间，活跃连接会继续持有旧实例直到连接结束。
- **链式代理与 `relay`**：插件节点支持 `dialer-proxy` / `connect-via`，也可作为 `relay` 代理组的第 0 跳，但无法作为 `relay` 的后续跳被拨号（`ConnectorType::None`）。
- **UDP 能力探测**：插件节点尚未启动时，`support_udp()` 先汇报 `true`，避免面板请求 `/proxies` 时提前实例化所有 `.wasm` `Store`；调用 `connect_datagram()` 时会先启动实例并按 `supports-udp()` 的实际结果校验。

### 资源限制

| 限制项 | 上限 | 说明 |
| --- | --- | --- |
| 单实例线性内存 | `512 MiB` | 每个 Wasmtime `Store` 的硬上限。 |
| 资源表条目数 | `65,536` | 单实例可同时持有的组件资源句柄上限。 |
| Epoch 中断周期 | `10 ms` | 在 0 条活跃连接下持续空转的孤儿插件约在 1 秒（100 个 tick）后被 trap 中断。 |
| 单包 UDP 载荷上限 | `65,535 B` | 单个 UDP 数据报载荷最大值。 |
| 主机名长度上限 | `255 B` | 跨越宿主/插件边界传递地址时的域名长度上限。 |
| 单条日志长度上限 | `4,096 B` | `host.log` 单条消息字节上限。 |
| 字节流分片上限 | `64 KiB` | 字节流单次传输分片大小上限。 |
| 上游排空宽限期 | `5 s` | 连接关闭时等待上游排空的宽限时间。 |
