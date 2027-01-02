# Tailscale 出站（`type: tailscale`）

以用户态节点直接接入 Tailscale Tailnet 或自建 Headscale 控制平面。

完整用法见[用 Tailscale 访问家里内网](../../guides/home-network.md)。

- **编译特性**：`tailscale`（默认 `standard` 构建已启用）。
- **UDP**：始终支持。
- **`connect-via`**：不支持（不使用 `CommonConfigOptions`）。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 全局唯一节点名。 |
| `auth-key` | `string` | 否 | 无 | Tailscale / Headscale 预认证密钥。 |
| `hostname` | `string` | 否 | 无 | 注册到 Tailnet 的主机名。 |
| `state-dir` | `string` | 否 | 无 | 持久化 `<state-dir>/tailscale_state.json` 的目录（相对配置文件目录解析）；若 `ephemeral: false` 且未配置，则仅保存在内存并打印警告。 |
| `control-url` | `string` | 否 | 官方 Tailscale 控制面 | 自定义控制面 URL（如 Headscale）。 |
| `client-name` | `string` | 否 | `"clash-rs"` | 上报给控制服务器的客户端名称。 |
| `ephemeral` | `bool` | 否 | `false` | 设为 `true` 时注册为临时节点并忽略 `state-dir` 持久化。 |

## 自建 Headscale

- **必须使用 HTTPS**，证书要由公共 CA 签发。明文 HTTP 和自签名证书都不行。
- **节点要同时有 IPv4 和 IPv6 地址**：在 Headscale 配置里同时设置 `prefixes.v4` 和 `prefixes.v6`。只设一个时，ClashRS 无法连接。

## 配置示例

```yaml
proxies:
  - name: tailnet
    type: tailscale
    auth-key: "tskey-auth-REPLACE_ME"
    hostname: clash-rs-node
    state-dir: tailscale-state
    control-url: "https://headscale.example.com"
    ephemeral: false
```
