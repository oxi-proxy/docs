# WebAssembly 插件开发

ClashRS 支持将自定义出站代理协议实现为 **WebAssembly Component**（`.wasm`），无需分叉或重新编译代理内核。插件运行在内嵌的 **Wasmtime** 运行时中（启用 `component-model`、`component-model-async` 与 epoch 中断），同时链接了 **WASI Preview 2 与 Preview 3**（`wasmtime-wasi` `p2` + `p3`），支持 Rust（`wasm32-wasip2`）与 Python（`componentize-py`）等语言。

关于终端用户的 YAML 配置方式（`--features plugin`、顶层 `plugins:`、`proxies:` 字段以及 `dialer-proxy` / `relay` 用法），请参阅 [WebAssembly 出站插件](../config/outbounds/plugin.md)。

完整可用的插件示例见 [oxi-proxy/plugins](https://github.com/oxi-proxy/plugins)：其中用 Rust 和 Python 分别实现了 Trojan 协议，并附有与内置 `trojan` 的性能对比。

## WIT 接口规范（`oxi-proxy:plugin@0.1.0`） { #wit-interface }

插件实现 `package oxi-proxy:plugin@0.1.0;`（`world plugin { import host; export outbound; }`），完整接口定义位于 `clash-lib/src/proxy/plugin/wit/plugin.wit`：

```wit
package oxi-proxy:plugin@0.1.0;

interface types {
    /// `host` is a domain name or an IP literal.
    record address {
        host: string,
        port: u16,
    }

    /// `addr` is the destination when sent and the source when received.
    record packet {
        data: list<u8>,
        addr: address,
    }

    record tls-options {
        /// Defaults to the dialed host.
        sni: option<string>,
        alpn: list<string>,
        skip-cert-verify: bool,
    }

    enum log-level {
        trace,
        debug,
        info,
        warn,
        error,
    }
}

/// Everything a plugin may reach on the network. Connections go through the
/// core's dialer, so `dialer-proxy`, interface binding and routing marks
/// apply to them.
interface host {
    use types.{address, packet, tls-options, log-level};

    /// Network access for one proxied connection.
    resource dialer {
        /// Bytes written to `tx` are sent; the returned stream yields the
        /// bytes received.
        connect-tcp: async func(addr: address, tx: stream<u8>) -> result<stream<u8>, string>;
        /// Same as `connect-tcp`, with TLS done by the host.
        connect-tls: async func(addr: address, tls: tls-options, tx: stream<u8>) -> result<stream<u8>, string>;
        /// Packets written to `tx` are sent to their `addr`; the returned
        /// stream yields received packets, `addr` being the sender. `remote`
        /// is the peer the socket mostly talks to. Ending `tx` closes the
        /// socket.
        bind-udp: async func(remote: address, tx: stream<packet>) -> result<stream<packet>, string>;
        /// Resolves through the core's DNS; returns IP literals.
        resolve: async func(host: string) -> result<list<string>, string>;
    }

    log: func(level: log-level, message: string);
}

interface outbound {
    use types.{address, packet};
    use host.{dialer};

    resource proxy {
        /// `options` is the proxy's config entry as JSON.
        create: static func(options: string) -> result<proxy, string>;
        supports-udp: func() -> bool;
        /// Bytes written to `tx` come from the client; the returned stream
        /// carries the bytes sent back to it.
        connect-stream: async func(dialer: dialer, target: address, tx: stream<u8>) -> result<stream<u8>, string>;
        /// Packets in `tx` come from the client, `addr` being the
        /// destination. Packets written to the returned stream go back to the
        /// client, `addr` being the source. `tx` ends when the client goes
        /// away; the plugin should then end the returned stream.
        connect-datagram: async func(dialer: dialer, tx: stream<packet>) -> result<stream<packet>, string>;
    }
}

world plugin {
    import host;
    export outbound;
}
```

## 沙箱边界与宿主导入（`host`） { #sandbox-and-host-imports }

每个插件实例均运行在**空的 `WasiCtx`**（`WasiCtx::builder().build()`）中：插件**无法访问宿主文件系统**，也**无法打开原始 OS 套接字**。所有网络 I/O 都必须通过传入 `connect-stream` / `connect-datagram` 的每连接 `host.dialer` 资源完成，由 ClashRS 自动施加 `dialer-proxy` / `connect-via`、出站网卡绑定（`interface` 或规则 `interface=<iface>`）与 `routing-mark`（`SO_MARK`）。

| 导入接口 | 签名与行为 | 说明 |
| --- | --- | --- |
| `host.log` | `log(level: log-level, message: string)` | 输出带插件名标签的 ClashRS `tracing` 日志（`trace`、`debug`、`info`、`warn`、`error`）。超过 `4,096 B` 的消息会在 UTF-8 字符边界处截断并附加 `…`。 |
| `dialer.connect-tcp` | `async func(addr, tx) -> result<stream<u8>, string>` | 向 `addr` 建立 TCP 流（`host` 最长 `255 B`）；写入 `tx` 的字节发往上游，返回的流输出收到的字节。 |
| `dialer.connect-tls` | `async func(addr, tls, tx) -> result<stream<u8>, string>` | 建立 TCP 并由宿主 `TlsClient` 握手；`tls.sni` 默认 `addr.host`，支持 `skip-cert-verify` 与 `alpn`（见[资源限制](#resource-limits)）。 |
| `dialer.bind-udp` | `async func(remote, tx) -> result<stream<packet>, string>` | 绑定面向 `remote` 的 UDP 套接字；`tx` 包发往 `packet.addr`，返回流输出回复（`addr` 为发送方），结束 `tx` 即关闭。 |
| `dialer.resolve` | `async func(host) -> result<list<string>, string>` | 通过 ClashRS 的 DNS 解析 `host` 并返回 IP 字面量列表。配置了 [`proxy-server-nameserver`](../config/dns.md) 时使用它，否则使用常规解析器。 |

!!! warning "配置 `dialer-proxy` / `connect-via` 时会拒绝 `dialer.resolve`"
    当代理节点配置了 `dialer-proxy`（或 `connect-via`）时，调用 `dialer.resolve(host)` 会直接返回错误（`resolve is unavailable with a dialer-proxy: pass the host name to connect-* instead`），以防插件导致本地 DNS 泄漏。经前置代理链式拨号时，请将域名直接传给 `connect-tcp`、`connect-tls` 或 `bind-udp`，不要先做本地解析。

## 插件导出（`outbound`） { #guest-exports }

| 导出接口 | 签名与行为 | 说明 |
| --- | --- | --- |
| `proxy.create` | `static func(options: string) -> result<proxy, string>` | 静态构造函数，接收整条 YAML 代理节点配置序列化后的 JSON 字符串。返回 `Err(msg)` 会使实例启动失败并报错 `plugin rejected options: <msg>`。 |
| `proxy.supports-udp` | `func() -> bool` | 在 `proxy.create` 成功后立即调用一次；宿主将结果缓存，并在每次 `connect_datagram()` 时校验。 |
| `proxy.connect-stream` | `async func(dialer, target, tx) -> result<stream<u8>, string>` | 处理发往 `target` 的单条出站 TCP 流：`tx` 为客户端上行字节流，返回的流为发回客户端的下行字节流。 |
| `proxy.connect-datagram` | `async func(dialer, tx) -> result<stream<packet>, string>` | 处理单个出站 UDP 会话（`tx` 为客户端上行包，`addr` 为目标；返回流为回复包，`addr` 为来源）；`tx` 结束时须关闭返回流以释放资源。 |

## 运行时生命周期与语义 { #runtime-lifecycle }

- **每次配置加载仅编译一次**：配置加载阶段（`clash-lib/src/proxy/plugin/mod.rs`）会校验 `SafePaths`，将每个 `.wasm` 编译为 Wasmtime `Component`，并通过 `instantiate_pre` 预检导入导出签名（**不执行任何 guest 代码**）。编译在非异步工作线程执行（`block_in_place` / `spawn_blocking`，GNU Linux 上编译完成后会调用 `malloc_trim(0)` 归还编译器释放的堆内存）。所有引用同一插件的代理节点共享同一个已编译的 `LoadedPlugin`。
- **按代理节点惰性实例化**：每个配置的代理节点独占一个 Wasmtime `Store`（`Instance`），在首次收到 `connect_stream` 或 `connect_datagram` 请求时才启动。
- **延迟 UDP 能力检查**：代理实例尚未启动前，`support_udp()` 先汇报 `true`，避免面板请求 `/proxies` 时提前实例化全部 `.wasm` `Store`。实际调用 `connect_datagram()` 时会先启动实例、缓存 `supports-udp()` 返回值，若插件返回 `false` 则报错拒绝。
- **Trap 后自动重启**：如果 guest 代码触发 WebAssembly trap（panic、内存越界、超出内存上限或孤儿自旋中断），实例后台任务会退出并关闭命令通道；该实例上的在途连接失败，**下一条新连接**会自动重新创建新的 `Instance`。
- **热重载平滑排空**：在 `PUT /configs` 配置热重载期间，既有活跃连接会持有保活句柄（`Guarded` / 通道发送端），使旧版插件 `Store` 继续运行直至全部在途流与数据报自然结束，同时新连接切换到重载后的新实例。
- **链式代理与 `relay` 规则**：插件节点支持 `dialer-proxy` / `connect-via`（前置代理不可用时直接报错，绝不静默回退至 `DIRECT`），并可作为 `relay` 代理组的**第 0 跳**，但对外汇报 `ConnectorType::None`，不能作为 `relay` 的后续跳被拨号。

## 资源限制 { #resource-limits }

ClashRS 在 `clash-lib/src/proxy/plugin/engine.rs` 与 `clash-lib/src/proxy/plugin/io.rs` 中对每个插件实例强制执行以下上限：

| 限制项 | 上限 | 强制方式 |
| --- | --- | --- |
| 单实例线性内存 | `512 MiB` | 单个 Wasmtime `Store` 内所有线性内存总和硬上限（`MemoryBudget` `ResourceLimiter`）。 |
| 资源表条目数 | `65,536` | 单实例可同时持有的组件资源句柄上限（`ResourceTable::set_max_capacity`）。 |
| Epoch 中断周期 | `10 ms` | 运行中的 guest 每 `10 ms` 让出调度权，防止 CPU 密集代码饿死 Tokio 工作线程；在 `0` 条活跃连接下持续空转的孤儿插件会在 `100` 个 tick（约 `1 s`）后被中断（trap）。 |
| 单包 UDP 载荷上限 | `65,535 B` | 单个 UDP 数据报载荷最大值，超限包直接丢弃。 |
| 主机名长度上限 | `255 B` | 适用于 `address.host` 与 `dialer.resolve(host)`（UDP 包超长主机名直接丢弃）。 |
| TLS ALPN 上限 | 单条 `1..=255 B` | 适用于 `dialer.connect-tls`，编码总长须 `<= 65,535 B`。 |
| 单条日志长度上限 | `4,096 B` | `host.log` 单条消息上限，超长部分截断并附 `…`。 |
| 字节流分片上限 | `64 KiB` | 组件字节流单次传输分片上限（配 4 分片写入队列）。 |
| 上游排空宽限期 | `5 s` | 客户端关闭连接后等待队列中数据排空的最长时间，超时即丢弃写入端。 |

## 使用 Rust 编写插件 { #building-in-rust }

ClashRS 在 `clash-lib/tests/plugins/direct/` 提供了官方参考插件，演示了基于 `wit-bindgen`（`async-spawn`）的直通（passthrough）与字节转发（copy）两种模式。

1. **配置 `Cargo.toml`**：

    ```toml
    [package]
    name = "my-proto-plugin"
    version = "0.1.0"
    edition = "2024"

    [lib]
    crate-type = ["cdylib"]

    [dependencies]
    serde = { version = "1", features = ["derive"] }
    serde_json = "1"
    wit-bindgen = { version = "0.64", features = ["async-spawn"] }

    [profile.release]
    opt-level = "s"
    lto = true
    strip = true
    codegen-units = 1
    panic = "abort"
    ```

2. **生成绑定并实现 `GuestProxy`**：

    将 `clash-lib/src/proxy/plugin/wit/plugin.wit` 复制到插件项目的 `wit/` 目录，然后实现 `Guest` 与 `GuestProxy`：

    ```rust
    use wit_bindgen::StreamReader;

    wit_bindgen::generate!({
        path: "wit",
        world: "plugin",
        generate_all,
    });

    use exports::oxi_proxy::plugin::outbound::{
        Address, Guest, GuestProxy, Packet, Proxy,
    };
    use oxi_proxy::plugin::host::{Dialer, LogLevel, log};

    struct Component;

    impl Guest for Component {
        type Proxy = MyProxy;
    }

    struct MyProxy {
        // 在 `create` 中由 JSON 配置解析
    }

    impl GuestProxy for MyProxy {
        fn create(options: String) -> Result<Proxy, String> {
            let _val: serde_json::Value =
                serde_json::from_str(&options).map_err(|e| e.to_string())?;
            log(LogLevel::Info, "my-proto plugin initialized");
            Ok(Proxy::new(MyProxy {}))
        }

        fn supports_udp(&self) -> bool {
            false
        }

        async fn connect_stream(
            &self,
            dialer: Dialer,
            target: Address,
            tx: StreamReader<u8>,
        ) -> Result<StreamReader<u8>, String> {
            // 执行协议封包，或直接经 `dialer` 转发
            dialer.connect_tcp(target, tx).await
        }

        async fn connect_datagram(
            &self,
            _dialer: Dialer,
            _tx: StreamReader<Packet>,
        ) -> Result<StreamReader<Packet>, String> {
            Err("UDP is not supported".into())
        }
    }

    export!(Component);
    ```

3. **编译为 `wasm32-wasip2`**：

    ```bash
    rustup target add wasm32-wasip2
    cargo build --release --target wasm32-wasip2
    ```

4. **在 ClashRS 中加载**：

    将生成的 `target/wasm32-wasip2/release/<crate>.wasm` 放入 ClashRS 工作目录，并按 [WebAssembly 出站插件](../config/outbounds/plugin.md) 中的说明在顶层 `plugins:` 下注册。

## 使用 Python 编写插件 { #building-in-python }

Python 插件使用 `componentize-py` 0.26 或更高版本构建，生成的 `.wasm` 内含 CPython 解释器，因此比 Rust 插件体积更大、速度更慢、内存占用更高；供多人使用的插件建议用 Rust 编写。构建步骤与完整示例见 [Python 插件指南](https://github.com/oxi-proxy/plugins/tree/main/python)。
