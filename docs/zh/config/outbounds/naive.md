# Naive 出站（`type: naive`）

基于 Wind + Chromium Cronet，支持 HTTP/2 与 QUIC 传输及可选 UDP over TCP（UoT v2）。

v0.12.2 的多数[官方发布目标](https://github.com/oxi-proxy/clash-rs/blob/b47089bd0808f1ebc9fc716d3a7cae253751a598/.github/target.toml)通过 `naive-static,naive-download` 启用 Naive 并静态链接 Cronet。未启用的目标为 `armv7-unknown-linux-gnueabi`、`mips-unknown-linux-musl`、`i686-pc-windows-msvc`（含 `static-crt`）和 `x86_64-unknown-freebsd`。

Cargo 的 `default` 和 `standard` 特性集均不包含 `naive`。在支持的平台上从源码构建时，可用以下命令下载并静态链接 Cronet。

```bash
cargo build --locked --release -p clash-rs --features naive-static,naive-download
```

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port` | 通用字段 | 是（`port > 0`） | — | 标准出站选项（IPv6 字面量允许带方括号如 `[::1]`）。**设置 `connect-via` / `dialer-proxy` 会直接报 `InvalidConfig` 错误。** |
| `username` | `string` | 是 | — | 非空用户名，且**不能包含冒号 `:`**。 |
| `password` | `string` | 是 | — | 非空密码。 |
| `quic` | `bool` | 否 | `false` | `false` 使用 HTTP/2，`true` 使用 QUIC。 |
| `udp` | `bool` | 否 | `false` | 启用 UDP over TCP（UoT v2，需服务端支持）。 |
| `concurrency` | `u32` | 否 | `1` | 连接并发度（必须 `> 0`）。 |
| `congestion-controller` | `"default"` \| `"bbr"` \| `"bbrv2"` \| `"cubic"` \| `"reno"` | 否 | `"default"` | 拥塞控制算法。 |
| `request-timeout` | `u64`（毫秒） | 否 | `10000` | 请求超时（必须 `> 0`）。 |
| `ca-cert` | `string` | 否 | 无 | 自定义 CA / 自签 PEM 证书（文件路径或内联 PEM；在 `proxy-providers` 中**仅允许内联 PEM**）。 |
| `cronet-lib-path` | `string` | 否 | 无 | 动态链接构建时的 `libcronet` 路径或库名。**仅限主配置**（`proxy-providers` 禁止，受 `SafePaths` 校验，见下方说明）。 |
| `skip-cert-verify` | `bool` | 否 | `false` | **设为 `true` 会直接报错拒绝**；自签证书请使用 `ca-cert`。 |
| `sni` | `string` | 否 | 无 | **若显式设置，必须忽略大小写等于 `server` 主机名**，否则校验报错。 |

## 运行说明

- 动态链接构建中，整个进程内所有 Naive 节点共用首次通过 `cronet-lib-path` 加载的 `libcronet` 共享库，修改后需重启 ClashRS 进程。
- 启用 TUN 时，Naive 在 Linux、macOS 与 Windows 上支持绑定出站网卡，在 Linux 上支持 `routing-mark`（Android 忽略这两项）。
- 若代理域名无法解析，请配置 `dns.proxy-server-nameserver` 或将其加入 `dns.fake-ip-filter`。
- 配置热重载或 Provider 更新替换 Naive 节点后，旧节点释放时会关闭其活跃 TCP/UDP 会话。

## 配置示例

```yaml
proxies:
  - name: naive-h2
    type: naive
    server: naive.example.com
    port: 443
    username: "your-username"
    password: "your-password"
    quic: false
    udp: true
    concurrency: 2
```
