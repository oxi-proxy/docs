# WireGuard 出站（`type: wireguard`）

基于 BoringTun 的用户态 WireGuard 客户端。

- **编译特性**：`wireguard`（默认 `standard` 构建已启用）。
- **`connect-via` / `dialer-proxy`**：支持——通过配置的前置连接器拨号 WireGuard 对端的 UDP 隧道（仍为 `ConnectorType::None`，不可作为 `relay` 代理组的后续跳被拨号）。

## 字段

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | `dialer-proxy` | 通用字段 | 是（`connect-via` 可选） | — | 对端节点域名/IP、UDP 端口及可选的 WireGuard UDP 隧道前置代理。 |
| `private-key` | — | `string` | 是 | — | 32 字节 Base64 本地私钥（配置加载时校验格式，报错信息不回显密钥内容）。 |
| `public-key` | — | `string` | 是 | — | 32 字节 Base64 对端公钥（配置加载时校验格式）。 |
| `pre-shared-key` | `preshared-key` | `string` | 否 | 无 | 可选 32 字节 Base64 预共享密钥（配置加载时校验格式，报错信息不回显密钥内容）。 |
| `ip` | — | IPv4 或 IPv4 CIDR | 是 | — | 本地隧道 IPv4 CIDR（如 `10.0.0.2/32`）或裸 IPv4 地址（如 `10.0.0.2`），加载时校验地址族。 |
| `ipv6` | — | IPv6 或 IPv6 CIDR | 否 | 无 | 本地隧道 IPv6 CIDR（如 `fd00::2/128`）或裸 IPv6 地址（如 `fd00::2`），加载时校验地址族。 |
| `mtu` | — | `u16` | 否 | `1420` | 隧道 MTU。 |
| `udp` | — | `bool` | 否 | `false` | 是否在隧道内启用 UDP 转发。 |
| `remote-dns-resolve` | — | `bool` | 否 | `false` | 是否通过隧道向 `dns` 列表解析目标域名。 |
| `dns` | — | `list[IP]` | 否 | 无 | 隧道内 DNS 服务器 IP 列表（固定端口 53，`remote-dns-resolve: true` 时随机选取）。 |
| `allowed-ips` | — | `list[CIDR]` | 否 | `[]` | 允许的对端网段列表。 |
| `reserved-bits` | `reserved` | `list[u8]` \| `string` | 否 | `[0, 0, 0]` | WireGuard 保留字段，必须正好 3 字节，可写成列表或 Base64。 |

## 配置示例

```yaml
proxies:
  - name: wg-peer
    type: wireguard
    server: wg.example.com
    port: 51820
    ip: 10.66.66.2/32
    ipv6: fd42:42:42::2/128
    private-key: "BASE64_PRIVATE_KEY"
    public-key: "BASE64_PEER_PUBLIC_KEY"
    mtu: 1280
    udp: true
    remote-dns-resolve: true
    dns:
      - 1.1.1.1
    reserved-bits: [0, 0, 0]
```
