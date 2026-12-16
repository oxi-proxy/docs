# WebAssembly Outbound Plugins (`plugins:`)

ClashRS supports loading custom outbound proxy protocols packaged as **WebAssembly Components** (`.wasm`).

- **Feature**: `plugin` (included in `plus` and `perf` builds; **not** enabled in `default` / `standard` builds). Without `--features plugin`, a non-empty top-level `plugins:` map logs a warning and unknown proxy `type` values fail YAML deserialization.
- **`connect-via` / `dialer-proxy` & `relay`**: TCP + UDP chaining is supported via the host dialer. A plugin proxy can serve as **hop 0** of a `relay` group, but cannot be dialed as a later hop inside a `relay` (`ConnectorType::None`).
- **UDP**: Reports `true` before first use (avoiding eager instantiation on `/proxies` queries); the runtime checks the plugin's actual UDP support when the first UDP session opens.

```bash
cargo build --locked --release -p clash-rs --features plugin
```

!!! tip "Building Custom `.wasm` Plugins"
    This page covers YAML configuration only. To implement your own WebAssembly outbound plugin—including the `oxi-proxy:plugin@0.1.0` WIT contract, sandbox rules, runtime lifecycle, and resource limits—see [WebAssembly Plugin Development](../../development/wasm-plugins.md). Example plugins are in [oxi-proxy/plugins](https://github.com/oxi-proxy/plugins).

## Top-Level `plugins:` Map { #top-level-plugins }

Declare each plugin under the top-level `plugins:` map. Each key registers a new outbound `type` name:

| Key | Type | Required | Description |
| --- | --- | --- | --- |
| `<plugin-name>.path` | `string` | Yes | Path to the `.wasm` WebAssembly Component, resolved relative to `-d` (`$CWD`) and confined by `SafePaths`. |

!!! warning "Reserved Names"
    Plugin names cannot shadow built-in proxy types (such as `ss`, `trojan`, `vmess`, `vless`, `direct`, `reject`, etc.). Conflicts are rejected both during config validation (`-t`) and at load time.

## Proxy Entry Fields (`proxies:` / `proxy-providers`) { #proxy-entry-fields }

| Key | Alias | Type | Required | Description |
| --- | --- | --- | --- | --- |
| `name` | — | `string` | Yes | Globally unique proxy name. |
| `type` | — | `string` | Yes | Must match a key declared in top-level `plugins:`. In `proxy-providers`, entries referencing an undeclared plugin are skipped with a warning. |
| `server` | — | `string` | No | Optional server hostname or IP. Keeps the server off fake-IP and populates `/proxies` metadata; non-string values are rejected. |
| `dialer-proxy` | `connect-via` | `string` | No | Upstream proxy or group used to dial connections from this plugin (`dialer-proxy` takes precedence over `connect-via`). If the upstream is unavailable, dialing returns an error and never silently falls back to `DIRECT`. |
| *(other keys)* | — | Any YAML | No | Protocol-specific options. The entire YAML proxy entry is serialized to a JSON string and passed verbatim to the plugin constructor (`proxy.create`). |

## Example { #example }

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
