# 出站代理概览

出站代理在顶层 `proxies` 列表中定义（或通过 [`proxy-providers`](../providers.md#proxy-providers) 动态加载），每个节点必须拥有全局唯一的 `name`。

系统会自动注册内置出站 **`DIRECT`** 与 **`REJECT`**，用户配置中不可定义同名节点。

## 支持的全部出站协议（16 种内置协议 + WebAssembly 插件）

| `type` | 传输层 / 特点 | 默认 UDP | `connect-via` 支持 | 所需编译特性 | 详细文档 |
| --- | --- | --- | --- | --- | --- |
| `direct` | 直连出口 | 恒为 `true` | TCP | 内置 | 本页 |
| `reject` | 拒绝连接 | `false` | 全部 | 内置 | 本页 |
| `ss` | 原生、`obfs`、`v2ray-plugin`（WS）、`shadow-tls` v3 | `true` | TCP + UDP | `shadowsocks`（`standard`） | [Shadowsocks](shadowsocks.md) |
| `trojan` | TLS、WS、gRPC、mTLS | `false` | TCP + UDP | 内置 | [Trojan](trojan.md) |
| `vmess` | TCP、TLS、WS、H2、gRPC、XHTTP、mTLS | `true` | TCP + UDP | 内置 | [VMess](vmess.md) |
| `vless` | TCP、TLS、WS、H2、gRPC、XHTTP、REALITY、Vision、mTLS | `true` | TCP + UDP | 内置 | [VLESS](vless.md) |
| `tuic` | QUIC v5（`bbr`/`bbr3`/`cubic`/`new_reno`）、mTLS | 恒为 `true` | 不支持 | `tuic`（`standard`） | [TUIC](tuic.md) |
| `hysteria2` | QUIC、Brutal 拥塞控制（`up`/`down`）、端口跳跃、Salamander 混淆、mTLS | 服务端协商 | 无此字段 | 内置 | [Hysteria2](hysteria2.md) |
| `shadowquic` | QUIC / over-stream、JLS、brutal/bbr/bbr3 | 恒为 `true` | 不支持 | `shadowquic`（`standard`） | [ShadowQUIC](shadowquic.md) |
| `anytls` | TLS + UoT v2、mTLS | `false` | TCP + UDP | 内置 | [AnyTLS](anytls.md) |
| `naive` | HTTP/2 或 QUIC（Cronet）+ UoT v2 | `false` | 显式拒绝报错 | `naive`（多数官方预编译包已启用） | [Naive](naive.md) |
| `socks5` | 明文 TCP 或 TLS + UDP | `true` | TCP + UDP | 内置 | [SOCKS5](socks5.md) |
| `wireguard` | 用户态 BoringTun（IPv4/IPv6） | `false` | UDP 隧道经前置连接器（仅可作首跳） | `wireguard`（`standard`） | [WireGuard](wireguard.md) |
| `ssh` | SSH 隧道（密码、私钥、host-key、TOTP） | `false` | TCP | `ssh`（`standard`） | [SSH](ssh.md) |
| `tailscale` | Tailnet / Headscale 组网 | 恒为 `true` | 不支持 | `tailscale`（`standard`） | [Tailscale](tailscale.md) |
| `tor` | Tor 洋葱路由 | `false` | 不支持 | `onion`（`plus` 构建） | [Tor](tor.md) |
| *`<plugin>`* | WebAssembly Component（`.wasm`）自定义协议 | 由插件汇报（启动前默认 `true`） | TCP + UDP（经宿主拨号器） | `plugin`（`plus` 构建） | [WebAssembly 插件](plugin.md) |

!!! warning "不支持的出站类型与单节点字段"
    - **不支持的类型**：不支持 `http` 出站、`snell` 与 `ssr`（YAML 解析阶段直接报错）。
    - **不存在的单节点字段**：没有 `smux`、`ip-version` 或独立 `shadow-tls-opts`（ShadowTLS 通过 `ss` 的 `plugin: shadow-tls` 配置）。单节点 `interface` / `routing-mark` 仅 `tor` 出站支持；其他协议请使用顶层 `interface` / `routing-mark` 或路由规则修饰符 `interface=<iface>`。

## 通用出站字段（`CommonConfigOptions`）

适用于 `ss`、`socks5`、`anytls`、`trojan`、`vmess`、`vless`、`wireguard`、`tuic`、`naive`、`ssh` 与 `shadowquic`：

| YAML 键名 | 别名 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | — | `string` | 是 | 全局唯一代理名称。 |
| `server` | — | `string` | 是 | 服务器域名或 IP。 |
| `port` | — | `u16` | 是 | 服务器端口（整数）。 |
| `connect-via` | `dialer-proxy` | `string` | 否 | 用于拨号此节点的前置代理或代理组名（仅限支持的协议，详见下方[链式拨号](#chain-dialing)）。 |

### 链式拨号（`connect-via` / `dialer-proxy`） { #chain-dialing }

- **协议支持**：仅适用于上表中支持 `connect-via` 的协议。标注“不支持”的协议——包括 `tuic`（配置中可解析但运行时忽略）以及 `shadowquic`、`hysteria2`、`tailscale`、`tor`——仍直接连接服务器（`naive` 配置该字段会直接返回 `InvalidConfig` 报错）。
- **按连接动态查找顺序**：对于支持的协议，每次建立连接按以下顺序解析目标代理名：
    1. 静态节点与代理组
    2. 同一 `proxy-provider` 内的兄弟节点
    3. `GLOBAL`（全部 Provider 节点）
- **多跳与错误处理**：支持链式 `dialer-proxy` 跳转与环路检测；当目标代理缺失或不可用时直接返回错误，绝不静默回退至 `DIRECT`。

## 内置 `direct` 与 `reject`

除自动注册的 `DIRECT` 与 `REJECT` 外，也可以定义自定义别名：

```yaml
proxies:
  - name: my-direct
    type: direct
  - name: my-reject
    type: reject
```

## 客户端双向认证（mTLS）

`anytls`、`trojan`、`vmess`、`vless`（非 REALITY）、`tuic` 与 `hysteria2` 均支持通过 `tls-cert` 与 `tls-key` 配置 mTLS 客户端证书（支持文件路径或内联 PEM，须成对提供）。详见 [TLS 证书与私钥](../types.md#tls-certificates)。
