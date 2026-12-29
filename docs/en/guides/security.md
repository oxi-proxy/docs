# Security Model & Safe Paths

ClashRS applies secure-by-default boundaries across filesystem access, the external controller, inbound listeners, and AI agent integration. These protections are active in both normal and `--compatibility` modes.

## Safe Paths { #safe-paths }

By default, ClashRS confines **all configuration-supplied paths** to the working directory (`-d`, or current directory when omitted) in **both** normal and compatibility modes. This applies to:

- GeoData files (`mmdb`, `asn-mmdb`, `geosite`)
- Provider files and local caches (`proxy-providers`, `rule-providers`, `inbound-providers`)
- TLS certificates and keys (`tls-cert`, `tls-key`, `certificate`, `private-key`, `ca-cert`)
- Dashboard directory (`external-ui`)
- WebAssembly plugin files (`plugins.<name>.path`)
- Dynamic Cronet shared library paths (`cronet-lib-path` on `naive` outbounds)
- Explicit profile paths submitted via `PUT /configs`

!!! tip "Startup profile outside `-d`"
    You may still pass a startup profile outside `-d` via `-c` / `-f`. Subsequent `PUT /configs` reloads with an empty `path` and `payload` keep that startup file.

### Allowing Extra Directories (`SAFE_PATHS`)

Set `SAFE_PATHS` in the process environment to allow additional absolute root directories (separated by `:` on Unix or `;` on Windows):

```bash
# Linux / macOS
SAFE_PATHS=/srv/providers:/srv/geodata clash-rs -d /etc/clash -c config.yaml
```

```powershell
# Windows PowerShell
$env:SAFE_PATHS = "C:\clash\providers;C:\clash\geodata"
clash-rs -d C:\clash -c config.yaml
```

- An explicitly listed root directory may be a symlink or Windows junction (resolved once at startup; overlapping roots pick the most specific match).
- Any symlink or Windows reparse point **below** an allowed root is rejected.

### Disabling Safe Paths (`SKIP_SAFE_PATH_CHECK`)

To opt out of safe-path checking, set `SKIP_SAFE_PATH_CHECK` to `1`, `t`, `T`, `true`, `TRUE`, or `True`. Both `SAFE_PATHS` and `SKIP_SAFE_PATH_CHECK` are read once at startup.

---

## External Controller Exposure { #external-controller-security }

The external controller (`external-controller` / `external-controller-ipc`) can inspect traffic, switch proxies, reload configurations, and trigger restarts or upgrades. ClashRS enforces strict exposure guards on both TCP and IPC transports:

- **Non-loopback TCP requires `secret` and CORS**: Binding `external-controller` to any non-loopback address (for example `0.0.0.0:9090`) **fails at startup** unless **both** a non-empty `secret` and explicit CORS origins (`external-controller-cors` or `cors-allow-origins`) are configured.
- **Credential handling**: Bearer tokens (`Authorization: Bearer <secret>` or WebSocket `?token=<secret>`) are verified with constant-time comparison, `?token=` query values are stripped from debug/trace logs, and outbound secrets (`password`, `uuid`) are omitted from `/proxies` responses.
- **Cross-site `Origin` & DNS-rebinding (`Host`) guard**:
    - Enforced on TCP for all HTTP and WebSocket requests (non-browser clients without an `Origin` header are unaffected by `Origin` checks).
    - Without a `secret` (loopback only), the default `Origin` policy permits **only** loopback origins (`localhost`, `*.localhost`, `127.0.0.1`, `[::1]`), and the DNS-rebinding check rejects non-loopback `Host` headers with `403 Forbidden`.
    - When a `secret` is set, the `Host` check is disabled so reverse proxies work as expected; configure explicit `external-controller-cors.allow-origins` rather than `*` when exposing the controller over a network.
- **Local IPC permissions**: `external-controller-ipc` (`--controller-ipc`) does not use `secret` and relies on OS access controls instead—Unix file permissions on the Domain Socket or a Windows SDDL descriptor (`--controller-pipe-sddl` / `LISTEN_NAMEDPIPE_SDDL`, defaulting to `D:(A;;GRGW;;;BU)(A;;GRGW;;;SY)`).

For full controller configuration and endpoint authentication details, see [REST API & External Controller](../reference/api.md).

---

## Inbound `allow-lan` Isolation { #inbound-allow-lan }

Every inbound type (`http`, `socks`, `mixed`, `redir`, `tproxy`, `tunnel`, `shadowsocks`, `anytls`, `hysteria2`) enforces `allow-lan` uniformly:

- **Default host-local boundary**: Top-level `allow-lan` defaults to `false`, allowing connections only from loopback or any local interface address of the host (local interface addresses are cached for 5 seconds; IPv6 link-local addresses match `scope_id`).
- **Listener-scoped isolation (recommended)**: Keep top-level `allow-lan: false` so port shorthands (`port`, `socks-port`, `mixed-port`) never open to the LAN, and set `allow-lan: true` **only** on the specific named listeners in `listeners[]` that must accept remote peers (such as a LAN gateway `tproxy` listener or authenticated `shadowsocks` / `anytls` / `hysteria2` server listeners).
- **Live inheritance vs. explicit pinning**: Listeners that omit `allow-lan` dynamically follow top-level `allow-lan` (including live updates via `PATCH /configs`), whereas listeners with an explicit `allow-lan: true` or `false` stay fixed. (Top-level `tunnels` shorthands are the only exception: they derive `allow-lan` explicitly from their listen address.)
- **Authentication & self-loop protection**: If you ever expose `http`, `socks`, or `mixed` inbounds to a LAN, configure top-level `authentication` (`["user:pass"]`) first. Both `tproxy` and `redir` also enforce built-in self-loop protection, dropping traffic targeting the listener's own bound port on local, loopback, or IPv4 broadcast addresses.

See [Inbounds Overview](../config/inbounds/index.md) and [Transparent Proxy Inbounds](../config/inbounds/transparent.md) for field details.

---

## MCP & OAuth 2.1 Boundaries { #mcp-boundaries }

When `external-controller` or `external-controller-ipc` is configured, the built-in MCP server is enabled by default (`mcp.enable: true`). On headless servers that do not use AI tools, set `mcp: { enable: false }` to disable it.

- **Loopback-only OAuth 2.1**: OAuth discovery/authorization/token endpoints and OAuth-authenticated `/mcp` requests require both a loopback peer and a loopback `Host` (`localhost`, `127.0.0.1`, or `[::1]`), and reject non-loopback browser `Origin` headers. Authorized agent records and the signing key are stored in `mcp.yaml` under `-d` (mode `0600` on Unix).
- **Set a `secret` to gate local agents**: Without a controller `secret`, local agents connect to `/mcp` with full access (including write and admin tools) without browser approval. Setting `secret` forces first-time agents through the browser consent page (`/oauth/authorize`, rate-limited after five wrong secrets per minute).
- **Scope separation**:
    - `clash:read` — read-only diagnostics (`get_status`, `explain_route`, `audit_config`, `check_leaks`, etc.)
    - `clash:write` — reversible runtime actions (selecting proxies, changing mode, closing connections, flushing DNS, updating providers)
    - `clash:admin` — disruptive operations (`reload_config`, `restart`, `update_geo_databases`; unchecked by default in the consent UI)
- **Local process metadata redaction**: To avoid leaking local application details to AI models, MCP read tools omit `metadata.process` and `metadata.processPath` from `list_connections` and redact `PROCESS-NAME` / `PROCESS-PATH` rule payloads (including inside `AND`/`OR`/`NOT`) to `""`.

For complete OAuth, client revocation, and `audit_config` details, see [MCP & AI Assistant](mcp.md).
