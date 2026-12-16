# WebAssembly Plugin Development

ClashRS lets you implement custom outbound proxy protocols as **WebAssembly Components** (`.wasm`) without forking or recompiling the proxy core. Plugins run inside an embedded **Wasmtime** runtime (`wasmtime` with `component-model`, `component-model-async`, and epoch interruption) with **WASI Preview 2 and Preview 3** linked (`wasmtime-wasi` `p2` + `p3`), supporting languages such as Rust (`wasm32-wasip2`) and Python (`componentize-py`).

For end-user YAML configuration (`--features plugin`, top-level `plugins:`, `proxies:` fields, and `dialer-proxy` / `relay` settings), see [WebAssembly Outbound Plugins](../config/outbounds/plugin.md).

For complete, working plugins, see [oxi-proxy/plugins](https://github.com/oxi-proxy/plugins): it implements the Trojan protocol in both Rust and Python, with a performance comparison against built-in `trojan`.

## WIT Interface Specification (`oxi-proxy:plugin@0.1.0`) { #wit-interface }

Plugins target `package oxi-proxy:plugin@0.1.0;` (`world plugin { import host; export outbound; }`), defined in `clash-lib/src/proxy/plugin/wit/plugin.wit`:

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

## Sandbox Boundaries & Host Imports (`host`) { #sandbox-and-host-imports }

Every plugin instance runs with an **empty `WasiCtx`** (`WasiCtx::builder().build()`): guests have **no host filesystem access** and **no raw OS sockets**. All network I/O must go through the per-connection `host.dialer` resource passed into `connect-stream` or `connect-datagram`, so ClashRS automatically enforces `dialer-proxy` / `connect-via`, outbound interface binding (`interface` / rule `interface=<iface>`), and `routing-mark` (`SO_MARK`).

| Import | Signature / Behavior | Notes |
| --- | --- | --- |
| `host.log` | `log(level: log-level, message: string)` | Emits a ClashRS `tracing` event (`trace`, `debug`, `info`, `warn`, `error`) tagged with the plugin name. Messages longer than `4,096 B` are truncated on a UTF-8 character boundary with `…`. |
| `dialer.connect-tcp` | `async func(addr, tx) -> result<stream<u8>, string>` | Dials a TCP stream to `addr` (`host` max `255 B`). Bytes written to `tx` are sent upstream; the returned stream yields received bytes. |
| `dialer.connect-tls` | `async func(addr, tls, tx) -> result<stream<u8>, string>` | Dials TCP and performs TLS via host `TlsClient`. `tls.sni` defaults to `addr.host`; supports `skip-cert-verify` and `alpn` (see [Resource Limits](#resource-limits)). |
| `dialer.bind-udp` | `async func(remote, tx) -> result<stream<packet>, string>` | Binds a UDP socket for `remote`. Sends `tx` packets to `packet.addr`; returned stream yields replies (`addr` = sender). Ending `tx` closes the socket. |
| `dialer.resolve` | `async func(host) -> result<list<string>, string>` | Resolves `host` through ClashRS's DNS and returns IP literal strings. Uses [`proxy-server-nameserver`](../config/dns.md) when configured, otherwise the regular resolver. |

!!! warning "`dialer.resolve` Is Refused Under `dialer-proxy` / `connect-via`"
    When the proxy entry configures `dialer-proxy` (or `connect-via`), `dialer.resolve(host)` immediately returns an error (`resolve is unavailable with a dialer-proxy: pass the host name to connect-* instead`) so the plugin cannot cause local DNS leaks. Pass domain names directly to `connect-tcp`, `connect-tls`, or `bind-udp` instead of pre-resolving them when chaining through an upstream proxy.

## Guest Exports (`outbound`) { #guest-exports }

| Export | Signature / Behavior | Notes |
| --- | --- | --- |
| `proxy.create` | `static func(options: string) -> result<proxy, string>` | Receives the entire YAML proxy entry serialized as a JSON string. Returning `Err(msg)` fails instance startup with `plugin rejected options: <msg>`. |
| `proxy.supports-udp` | `func() -> bool` | Called once right after `proxy.create` succeeds. Cached by the host handler and checked on every `connect_datagram()` call. |
| `proxy.connect-stream` | `async func(dialer, target, tx) -> result<stream<u8>, string>` | Handles one outbound TCP stream to `target`. `tx` carries client-to-upstream bytes; the returned stream carries upstream-to-client bytes. |
| `proxy.connect-datagram` | `async func(dialer, tx) -> result<stream<packet>, string>` | Handles one outbound UDP session (`tx` = client packets, `addr` = destination; return stream = replies, `addr` = source). Close return stream when `tx` ends. |

## Runtime Lifecycle & Semantics { #runtime-lifecycle }

- **Compile once per config load**: During config loading (`clash-lib/src/proxy/plugin/mod.rs`), each declared `.wasm` file is validated against `SafePaths`, compiled into a Wasmtime `Component`, and pre-instantiated (`instantiate_pre`) to verify imports and exports **without running guest code**. Compilation runs off async worker threads (`block_in_place` / `spawn_blocking`, followed by `malloc_trim(0)` on GNU Linux to return compiler heap pages to the OS). All proxy entries referencing the same plugin share the compiled `LoadedPlugin`.
- **Lazy per-proxy instantiation**: Each configured proxy entry owns one Wasmtime `Store` (`Instance`), created lazily on its first `connect_stream` or `connect_datagram` call.
- **Deferred UDP capability check**: Before a proxy's instance has started, `support_udp()` reports `true` so dashboard queries (`/proxies`) do not eagerly instantiate every `.wasm` store. Once `connect_datagram()` is called, the runtime starts the instance, caches `supports-udp()`, and returns an error if the guest reports `false`.
- **Automatic trap restart**: If guest code traps (panic, out-of-bounds memory access, OOM beyond the memory limit, or orphan epoch interruption), the instance task exits and closes its command channel. In-flight connections on that instance fail, and the **next** connection automatically starts a fresh `Instance`.
- **Graceful hot-reload drainage**: Across `PUT /configs` reloads, active connections hold keep-alive guards (`Guarded` / channel senders) that keep the previous plugin `Store` running until all active streams and datagrams finish, while new connections route to the newly loaded instance.
- **Chaining & `relay` rules**: Plugin proxies support `dialer-proxy` / `connect-via` (returning an error rather than falling back to `DIRECT` if the upstream is unavailable) and can serve as **hop 0** of a `relay` group, but report `ConnectorType::None` and cannot be dialed as a later hop inside a `relay`.

## Resource Limits { #resource-limits }

ClashRS enforces hard per-instance limits in `clash-lib/src/proxy/plugin/engine.rs` and `clash-lib/src/proxy/plugin/io.rs`:

| Limit | Value | Enforcement |
| --- | --- | --- |
| Linear memory per instance | `512 MiB` | Hard ceiling across all linear memories in a Wasmtime `Store` (`MemoryBudget` `ResourceLimiter`). |
| Resource table entries | `65,536` | Maximum simultaneous component resource handles (`ResourceTable::set_max_capacity`) per instance. |
| Epoch interruption tick | `10 ms` | Running guest code yields every `10 ms` so CPU-bound guests cannot starve Tokio workers; an orphaned guest spinning with `0` open connections is interrupted (trapped) after `100` ticks (~`1 s`). |
| Max UDP payload | `65,535 B` | Per-packet payload cap; oversized packets are dropped. |
| Max hostname length | `255 B` | Applied to `address.host` and `dialer.resolve(host)` (oversized UDP packet hostnames are dropped). |
| Max TLS ALPN | `1..=255 B` / entry | Per-entry ALPN length on `dialer.connect-tls`, with total wire length `<= 65,535 B`. |
| Max log line | `4,096 B` | Cap for `host.log` messages (longer strings are truncated with `…`). |
| Stream chunk cap | `64 KiB` | Per-chunk transfer cap on component byte streams (with a 4-chunk write queue). |
| Upstream drain grace | `5 s` | Maximum time queued writes may drain after the client closes the connection before dropping the writer. |

## Building a Plugin in Rust { #building-in-rust }

ClashRS includes a reference plugin at `clash-lib/tests/plugins/direct/` demonstrating both passthrough and byte-pumping modes using `wit-bindgen` with `async-spawn`.

1. **Configure `Cargo.toml`**:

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

2. **Generate bindings and implement `GuestProxy`**:

    Copy `clash-lib/src/proxy/plugin/wit/plugin.wit` into your crate's `wit/` directory, then implement `Guest` and `GuestProxy`:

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
        // parsed from JSON options in `create`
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
            // Perform protocol framing or forward directly through `dialer`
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

3. **Compile to `wasm32-wasip2`**:

    ```bash
    rustup target add wasm32-wasip2
    cargo build --release --target wasm32-wasip2
    ```

4. **Load in ClashRS**:

    Copy `target/wasm32-wasip2/release/<crate>.wasm` into your ClashRS working directory and register it under top-level `plugins:` as documented in [WebAssembly Outbound Plugins](../config/outbounds/plugin.md).

## Building a Plugin in Python { #building-in-python }

Python plugins are built with `componentize-py` 0.26 or newer, which bundles a CPython interpreter into the `.wasm` file. This makes them larger, slower, and more memory-hungry than Rust plugins, so prefer Rust for plugins meant for wide use. Follow the [Python plugin guide](https://github.com/oxi-proxy/plugins/tree/main/python) for build steps and a worked example.
