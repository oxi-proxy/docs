# WebAssembly 出站插件（`plugins:`）

ClashRS 支持加载打包为 **WebAssembly Component**（`.wasm`）的自定义出站代理协议。

- **编译特性**：`plugin`（`plus` 与 `perf` 构建默认包含；**`default` / `standard` 构建未启用**）。未启用 `--features plugin` 时，非空的顶层 `plugins:` 会打印警告，且未知的代理 `type` 会在 YAML 反序列化阶段报错。
- **`connect-via` / `dialer-proxy` 与 `relay`**：经宿主拨号器支持 TCP 与 UDP 链式代理。插件节点可作为 `relay` 代理组的**第 0 跳**，但不能作为 `relay` 的后续跳被拨号（`ConnectorType::None`）。
- **UDP**：首次建连前默认汇报 `true`（避免 `/proxies` 列表请求提前实例化）；实际打开首条 UDP 会话时会校验插件声明的 UDP 支持情况。

```bash
cargo build --locked --release -p clash-rs --features plugin
```

!!! tip "编写自定义 `.wasm` 插件"
    本页仅介绍 YAML 配置项。如需开发自定义 WebAssembly 出站插件——包含 `oxi-proxy:plugin@0.1.0` WIT 接口契约、沙箱边界、运行时生命周期与资源限制——请参阅 [WebAssembly 插件开发](../../development/wasm-plugins.md)。示例插件见 [oxi-proxy/plugins](https://github.com/oxi-proxy/plugins)。

## 顶层 `plugins:` 映射 { #top-level-plugins }

在顶层 `plugins:` 中声明各个插件，每个键名都会注册为一个新的出站 `type`：

| YAML 键名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `<plugin-name>.path` | `string` | 是 | `.wasm` WebAssembly Component 文件路径，相对 `-d`（`$CWD`）解析，并受 `SafePaths` 约束。 |

!!! warning "保留协议名不可覆盖"
    插件名不能覆盖任何内置代理类型（如 `ss`、`trojan`、`vmess`、`vless`、`direct`、`reject` 等）；冲突会在配置校验（`-t`）和加载阶段直接拒绝。

## 代理节点字段（`proxies:` / `proxy-providers`） { #proxy-entry-fields }

| YAML 键名 | 别名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | — | `string` | 是 | 全局唯一代理名称。 |
| `type` | — | `string` | 是 | 必须匹配顶层 `plugins:` 中已声明的键名；在 `proxy-providers` 中引用未声明插件的节点会被跳过并打印警告。 |
| `server` | — | `string` | 否 | 可选服务器域名或 IP，用于避开 fake-IP 并填充 `/proxies` 元数据；非字符串值会被拒绝。 |
| `dialer-proxy` | `connect-via` | `string` | 否 | 用于该插件外发连接的前置代理或代理组（`dialer-proxy` 优先于 `connect-via`）；前置代理不可用时直接报错，绝不静默回退至 `DIRECT`。 |
| *(其余键)* | — | 任意 YAML | 否 | 协议自定义选项。整条代理节点的 YAML 映射会被序列化为 JSON 字符串后原样传入插件构造函数（`proxy.create`）。 |

## 配置示例 { #example }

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
