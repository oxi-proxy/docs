# WebAssembly Outbound Plugins (`plugins:`)

ClashRS supports custom outbound proxy protocols packaged as **WebAssembly Components** (`.wasm`), powered by Wasmtime (component-model async / WASI p2 + p3).

- **Feature**: `plugin` (included in `plus` and `perf` builds; **not** enabled in `default` / `standard` builds). Without `--features plugin`, a non-empty top-level `plugins:` map logs a warning and unknown proxy `type` values fail YAML deserialization.
- **`connect-via` / `dialer-proxy`**: TCP + UDP supported via `host.dialer`. Can also serve as hop 0 of a `relay` group, but cannot be dialed as a later hop inside a `relay` (`ConnectorType::None`).
- **UDP**: Reports `true` before first use (avoids eager instantiation on dashboard listing); `connect_datagram()` checks the guest's `supports-udp()` once started.

```bash
cargo build --locked --release -p clash-rs --features plugin
```

## Configuration

### Top-Level `plugins:` Map

Declare each plugin under the top-level `plugins:` map. Each key defines a new outbound `type` name:

| Key | Type | Required | Description |
| --- | --- | --- | --- |
| `<plugin-name>.path` | `string` | Yes | Path to the `.wasm` WebAssembly Component, resolved relative to `-d` (`$CWD`) and confined by `SafePaths`. |

!!! warning "Reserved Names"
    Plugin names cannot shadow built-in proxy types (such as `ss`, `trojan`, `vmess`, `vless`, `direct`, `reject`, etc.). Conflicts are rejected both during config validation (`-t`) and at load time.

### Proxy Entry Fields (`proxies:` / `proxy-providers`)

| Key | Alias | Type | Required | Description |
| --- | --- | --- | --- | --- |
| `name` | — | `string` | Yes | Globally unique proxy name. |
| `type` | — | `string` | Yes | Must match a key declared in top-level `plugins:`. In `proxy-providers`, entries referencing an undeclared plugin are skipped with a warning. |
| `server` | — | `string` | No | Optional server hostname or IP. Keeps the server off fake-IP and populates `/proxies` metadata; non-string values are rejected. |
| `dialer-proxy` | `connect-via` | `string` | No | Upstream proxy or group used to dial connections from this plugin (`dialer-proxy` takes precedence over `connect-via`). If the upstream is unavailable, dialing returns an error and never silently falls back to `DIRECT`. |
| *(other keys)* | — | Any YAML | No | Protocol-specific options. The entire YAML proxy entry is serialized to a JSON string and passed verbatim to `proxy.create(options: string)`. |

### Example

```yaml
plugins:
  my-proto:
    path: plugins/my-proto.wasm

proxies:
  - name: custom-node
    type: my-proto
    server: proxy.example.com
    # dialer-proxy: jump-box # optional: must reference a defined proxy or group
    port: 443
    token: "secret-token"
    udp: true
```

## WIT Interface Overview

Plugins target `package oxi-proxy:plugin@0.1.0;` (`world plugin { import host; export outbound; }`), defined in `clash-lib/src/proxy/plugin/wit/plugin.wit`:

```wit
package oxi-proxy:plugin@0.1.0;

world plugin {
    import host;
    export outbound;
}
```

### Host Imports (`host`)

Guests run with an empty `WasiCtx` (no host filesystem access and no raw OS sockets). All network I/O goes exclusively through `host.dialer`, automatically inheriting `dialer-proxy`, outbound interface binding, and `routing-mark`:

| Import | Description |
| --- | --- |
| `log(level, message)` | Emits a log entry into ClashRS logging (`trace`, `debug`, `info`, `warn`, `error`). |
| `dialer.connect-tcp(addr, tx)` | Opens a TCP stream to `addr`; bytes written to `tx` are sent upstream and the returned stream yields received bytes. |
| `dialer.connect-tls(addr, tls, tx)` | Opens a TLS stream where TLS is performed by the host (`tls.sni` defaults to `addr.host`; supports `alpn` and `skip-cert-verify`). |
| `dialer.bind-udp(remote, tx)` | Binds a UDP socket associated with `remote`; packets written to `tx` are sent to `packet.addr` and the returned stream yields incoming packets. |
| `dialer.resolve(host)` | Resolves `host` through the core DNS resolver and returns IP literals. **Refused when `dialer-proxy` / `connect-via` is configured** to prevent local DNS leaks. |

### Guest Exports (`outbound`)

| Export | Description |
| --- | --- |
| `proxy.create(options: string)` | Static constructor receiving the full YAML proxy entry serialized as a JSON string. |
| `proxy.supports-udp()` | Returns whether this proxy instance supports UDP relay. |
| `proxy.connect-stream(dialer, target, tx)` | Handles an outbound TCP stream toward `target`, returning the downstream byte stream. |
| `proxy.connect-datagram(dialer, tx)` | Handles an outbound UDP session; ending `tx` signals client disconnect so the plugin can close the returned stream. |

## Runtime Semantics & Resource Limits

- **Lifecycle & reloads**: Each `.wasm` component is compiled once per config load. Each configured proxy owns one Wasmtime `Store` that starts lazily on its first connection and automatically restarts after a WebAssembly trap. Across config reloads, active connections keep the previous plugin instance alive until they finish.
- **Chaining & relay**: Plugin proxies support `dialer-proxy` / `connect-via` and can serve as hop 0 of a `relay` group, but cannot be dialed as a later hop inside a `relay` (`ConnectorType::None`).
- **UDP capability probing**: Before a plugin proxy has been started, `support_udp()` reports `true` so dashboard queries (`/proxies`) do not eagerly instantiate every `.wasm` store. Once `connect_datagram()` is called, the runtime starts the instance and enforces the guest's `supports-udp()` result.

### Resource Limits

| Limit | Value | Notes |
| --- | --- | --- |
| Linear memory per instance | `512 MiB` | Hard cap per Wasmtime `Store`. |
| Resource table entries | `65,536` | Maximum live component resource handles per instance. |
| Epoch interruption tick | `10 ms` | An orphaned guest spinning with `0` open connections is trapped after ~1 s (100 ticks). |
| Max UDP payload | `65,535 B` | Per-packet payload ceiling. |
| Max hostname length | `255 B` | Applied to addresses passed across the host/guest boundary. |
| Max log line | `4,096 B` | Cap for `host.log` messages. |
| Stream chunk cap | `64 KiB` | Per-chunk transfer limit on byte streams. |
| Upstream drain grace | `5 s` | Grace period for draining upstream connections on close. |
