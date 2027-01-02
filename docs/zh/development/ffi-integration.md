# 嵌入与移动端集成

用 Rust 编写的应用可以依赖 `clash-lib`，在自己的进程里运行 ClashRS。ClashRS 不再提供 C 接口：`clash-ffi` 已在 v0.13.0 移除。其他语言的应用需要写一层很薄的 Rust 封装，调用下面的函数，再用 UniFFI 或 `extern "C"` 等方式导出需要的接口。

## 引入 `clash-lib` { #crate-and-features }

从 [ClashRS 仓库](https://github.com/oxi-proxy/clash-rs)引入 `clash-lib`，并固定到某个发布标签。默认特性为 `zero_copy` 与 `dashboard`，其余按需开启，例如 **`tun`**（使用 `fd://` 时必需）、`shadowsocks`、`tuic`、`wireguard`、`tailscale`、`shadowquic`。

## 启动与停止 { #lifecycle-and-safety }

| 函数 | 用途 |
| --- | --- |
| `clash_lib::start_scaffold(options)` | 运行一个实例，**阻塞当前线程**直到它停止。从其他线程调用 `clash_lib::shutdown()` 可以停止它。 |
| `clash_lib::start_scaffold_instance(options)` | 在新线程里运行一个实例，返回 `(JoinHandle<()>, CancellationToken)`。取消这个令牌只会停止该实例。 |

- **配置**：`Options.config` 可传 YAML 文本（`Config::Str`）或文件（`Config::File`）。`Options.cwd` 是 GeoData、缓存和相对路径所在的目录。
- **运行时**：`TokioRuntime::SingleThread` 比 `MultiThread` 更省内存，适合 iOS Network Extension。
- **重启前要等待**：`shutdown()` 和取消令牌都只是发出信号。要等 `start_scaffold` 返回或线程结束，再关闭 VPN 隧道或启动新实例。
- **Panic**：ClashRS 自己的 release 配置会在 panic 时直接终止进程；嵌入后用的是你应用的配置，不要让 panic 跨越 FFI 边界。
- **日志**：`tracing` 订阅者在每个进程里只安装一次，之后的实例会复用它。
- **控制**：通过 TCP 或 `external-controller-ipc` 访问 [REST API](../reference/api.md)，可查看状态、切换节点、接收日志和重载配置。嵌入的实例不能使用 `POST /restart` 与 `POST /upgrade`。

## `fd://` TUN 集成 { #fd-tun-integration }

移动端操作系统不允许普通应用直接创建命名 TUN 网卡，而是由系统 VPN 框架创建接口并将文件描述符交给扩展进程。

- **配置写法**：将 `tun.device-id`（别名 `device` / `device-url`）设为 `fd://<N>`（需要 `clash-lib` 启用 `tun` 编译特性）：

    ```yaml
    tun:
      enable: true
      device-id: "fd://42"
      gateway: 198.18.0.1/24
      mtu: 1500
      dns-hijack:
        - any:53
    ```

- **移动端强校验**：在 `oxi-tun/src/device.rs` 中，`ios`、`tvos`、`android` 与 `target_env = "ohos"` 目标会拒绝命名 TUN 设备，直接返回 `only fd is supported on mobile platforms`。
- **描述符所有权**：`open_fd(fd)` 通过 `tun_rs::AsyncDevice::from_fd(fd)`（仅 Unix）接管原始描述符。ClashRS 运行期间宿主切勿提前关闭该 fd（若宿主框架必须保留并自行关闭原句柄，请先使用 `dup(2)` 复制一份再传入）。
- **热重载期间保留 fd**：在 Unix 上，`oxi_tun::Tun` 将已打开的 `ExternalDevice` 保存在 `retained_fd` 中。执行 `PUT /configs` 热重载且新配置仍指向同一个 `fd://<N>` 时，ClashRS 会直接复用已有设备句柄，不会关闭或重新打开该文件描述符。
- **不改写系统路由**：移动端上内核路由安装器（`oxi-tun/src/routes/other.rs`）为空操作，路由表、DNS 地址与分流排除网段均由宿主 VPN 服务配置。此外，在 `ios`、`tvos` 与 `ohos` 上，`tun_interface_selection` 会自动关闭出站网卡自动探测，避免干扰系统 VPN 路由。

完整的 `tun:` 字段说明请参阅 [TUN 虚拟网卡透明代理](../config/tun.md)。

## 平台说明 { #platform-targets }

=== "iOS / iPadOS / tvOS"

    - 把 `NEPacketTunnelProvider` 隧道的文件描述符写成 `tun.device-id: "fd://<N>"`。
    - Network Extension 自己的套接字本来就不经过它的隧道，所以 ClashRS 在 `ios` 与 `tvos` 上会关闭出站网卡探测。
    - 参考客户端：[ChocLite](https://apps.apple.com/app/id6467517938)。

=== "Android"

    - 从 `VpnService.Builder.establish()` 取得描述符（`detachFd()` 或复制一份），写成 `tun.device-id: "fd://<N>"`。
    - 用 `VpnService.Builder.addDisallowedApplication(...)` 排除自己的应用，或保护出站套接字，避免流量回环。
    - 参考客户端：[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`）。

=== "OpenHarmony（`ohos`）"

    - 把系统 VPN 的文件描述符写成 `tun.device-id: "fd://<N>"`。
    - 在应用里调用 `VpnConnection.protectProcessNet()`，让 ClashRS 自己的流量不进隧道。ClashRS 在该平台会关闭出站网卡探测。
