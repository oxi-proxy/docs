# 快速开始

本节介绍如何安装 ClashRS、编写最小可用配置并验证代理连通性。

## 安装方式

=== "下载预编译二进制"

    前往 [GitHub Releases](https://github.com/oxi-proxy/clash-rs/releases) 下载与操作系统及 CPU 架构匹配的压缩包。

    在 Linux / macOS 上赋予可执行权限并检查版本：

    ```bash
    chmod +x clash-rs
    ./clash-rs -v
    ```

    !!! note "Windows TUN 依赖说明"
        在 Windows 上启用 TUN 需以管理员身份运行 `clash-rs.exe`。在 Windows MSVC（`x86`、`x64`、`ARM64`）的 TUN 构建中，Wintun 会**自动内嵌**到可执行文件中，无需额外放置 DLL；非 MSVC 的 Windows 构建需将对应架构的 [`wintun.dll`](https://wintun.net/) 放在 `clash-rs.exe` 同级目录下。

=== "Docker 运行"

    官方镜像发布在 GitHub Container Registry：

    ```bash
    docker run -d \
      --name clash-rs \
      --restart unless-stopped \
      -p 7890:7890 \
      -p 9090:9090 \
      -v /path/to/clash-config:/etc/clash \
      ghcr.io/oxi-proxy/clash-rs:latest \
      -d /etc/clash -c config.yaml
    ```

    该镜像基于 distroless Debian 13，默认执行 `CMD ["-d", "/root/.config/clash/"]`，并内置了 `/usr/bin/yq`。如在 Linux 容器内启用 TUN，还需附加 `--cap-add NET_ADMIN --device /dev/net/tun`。

=== "从源码编译"

    ### 构建依赖

    - Rust 工具链（Edition 2024）
    - `cmake`（3.29 及以上）
    - `libclang`（LLVM）
    - Node.js / `npm`（启用默认 `dashboard` 特性时需要；如不构建内置面板，可传入 `--no-default-features --features standard` 跳过 Node.js 依赖）
    - `nasm`（仅 Windows 需要）

    ### 编译命令

    ```bash
    git clone https://github.com/oxi-proxy/clash-rs.git
    cd clash-rs

    # 标准 Release 构建（默认特性：standard、dashboard）
    cargo build --release

    # Plus 构建（额外包含 Tor / onion 与 WebAssembly 出站插件）
    cargo build --release --features plus

    # 包含静态 Cronet 的 Naive 出站构建
    cargo build --locked --release -p clash-rs --features naive-static,naive-download
    ```

### Cargo 特性组合（Features）

| 特性名 | 包含能力 |
| --- | --- |
| `default`（`clash-bin`） | `standard`、`dashboard`（`aws-lc-rs` 已无条件作为唯一加密后端） |
| `standard` | `shadowsocks`、`tuic`、`ssh`、`shadowquic`、`wireguard`、`tailscale`、`zero_copy`、`tproxy`、`tun`、`redir`、`mcp` |
| `plus` | `standard` 全部能力 + `onion`（Tor）+ `plugin`（WebAssembly 出站插件） |
| `plugin` | 基于 Wasmtime 的 WebAssembly 出站协议插件 |
| `perf` | `plus` 全部能力 + `jemallocator`（Windows MSVC 上自动跳过 `jemallocator`） |
| `naive` / `naive-static` / `naive-download` | 多数[官方预编译包](../config/outbounds/naive.md)已内置 Naive 并静态链接 Cronet。Cargo 默认特性不包含 Naive。 |
| `telemetry` | OpenTelemetry / Jaeger 链路追踪导出 |

## 编写最小配置

创建一个工作目录并保存 `config.yaml`：

```yaml
mixed-port: 7890
allow-lan: false
mode: rule
log-level: info
external-controller: 127.0.0.1:9090

proxies:
  - name: demo-ss
    type: ss
    server: proxy.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "YOUR_BASE64_PASSWORD"
    udp: true

proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - demo-ss
      - DIRECT

rules:
  - DOMAIN-SUFFIX,example.com,PROXY
  - MATCH,DIRECT
```

!!! tip "自动创建默认模板"
    正常启动时，如果指定的配置文件尚不存在，ClashRS 会自动生成一个仅包含 `port: 7890` 的默认配置文件。注意：使用 `-t` / `--test-config` 校验配置时**不会**自动创建该文件，若配置文件缺失会直接以退出码 `1` 失败退出。

## 校验并启动

1. **先校验配置文件语法与逻辑**：

    ```bash
    clash-rs -d ./clash-data -c config.yaml -t
    ```

    若希望拒绝配置中的未知字段（而非静默忽略），可同时加上 `--strict-config`：

    ```bash
    clash-rs -d ./clash-data -c config.yaml -t --strict-config
    ```

2. **启动 ClashRS**：

    ```bash
    clash-rs -d ./clash-data -c config.yaml
    ```

3. **验证代理工作正常**：

    ```bash
    curl -x http://127.0.0.1:7890 https://example.com
    ```

4. **打开内置 Web 面板**：

    配置 `external-controller` 且使用默认 `dashboard` 特性构建时，直接在浏览器访问 `http://127.0.0.1:9090/ui/` 即可管理节点与连接。

## 下一步

- 查看所有命令行参数与环境变量：[命令行与环境变量](cli.md)
- 配合桌面或移动端客户端使用：[图形客户端与面板](gui.md)
- 深入学习各项配置参数：[配置参考](../config/index.md)
