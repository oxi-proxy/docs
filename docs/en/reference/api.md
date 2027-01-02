# REST API & External Controller

ClashRS exposes a Clash-compatible HTTP/WebSocket control API over TCP and/or local IPC (Unix Domain Socket on Unix, Named Pipe on Windows).

## Transports, Authentication & Security

### TCP Listener (`external-controller`)

- A leading colon such as `:9090` expands to `127.0.0.1:9090`.
- **Non-loopback safety enforcement**: Binding to any non-loopback address (e.g. `0.0.0.0:9090`) **requires both** a non-empty `secret` and explicit CORS origins (`external-controller-cors` or `cors-allow-origins`), or startup fails.
- **Authentication**: When `secret` is non-empty, send `Authorization: Bearer <secret>` on HTTP requests, or `?token=<secret>` on WebSocket upgrades. Secret comparison is constant-time (`aws_lc_rs`), and `?token=` query strings are stripped from debug/trace logs. `/ui`, `/ui/*`, and CORS preflight `OPTIONS` requests (with an `Origin` header) are exempt. With MCP on, `/mcp` also accepts OAuth access tokens from local AI agents, and the OAuth endpoints skip the secret check but answer loopback hosts only; see [MCP & AI Assistant](../guides/mcp.md).
- **CORS**: Allows `GET`, `POST`, `PUT`, `PATCH`, and `DELETE`, headers `Authorization` and `Content-Type`, and `allow-private-network: true` by default.
- **Cross-Site `Origin` & DNS-Rebinding (`Host`) Protection**:
    - Enforced on the TCP listener for all HTTP and WebSocket requests (non-browser clients without an `Origin` header are unaffected by `Origin` checks).
    - **Default `Origin` policy** (when CORS origins are unconfigured): with a non-empty `secret`, allows `*`; without a `secret` (loopback only), allows **only** loopback origins (`localhost`, `*.localhost`, `127.0.0.1`, `[::1]`). Rejected origins receive `403 Forbidden` (`"forbidden origin"`).
    - **DNS-rebinding (`Host`) check**: active on loopback listeners without a `secret` and without a `*` origin—rejects non-loopback `Host` headers that do not match a configured origin authority with `403 Forbidden` (`"forbidden host"`). Disabled when `secret` is set so reverse proxies work.

### IPC Listener (`external-controller-ipc` / `--controller-ipc`)

- **Unix**: Unix Domain Socket (parent directory created automatically; stale socket file removed before bind).
- **Windows**: Named Pipe (e.g. `\\.\pipe\clash-rs`), secured by Windows SDDL (`--controller-pipe-sddl` or `LISTEN_NAMEDPIPE_SDDL`; defaults to `D:(A;;GRGW;;;BU)(A;;GRGW;;;SY)`). Keeps a listening instance available concurrently while serving connected clients.
- **No bearer-token auth**: IPC relies on OS filesystem/pipe ACLs rather than `secret`.
- **Independent lifecycle**: TCP and IPC listeners run independently—one failing does not stop the other.

### MCP (`mcp.enable`)

By default (`mcp.enable: true`), the controller also serves the MCP endpoint `/mcp`, the OAuth endpoints AI agents sign in with, and `/mcp/clients` for managing authorized agents. These routes have their own CORS rules that additionally allow the `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` headers. See [MCP & AI Assistant](../guides/mcp.md).

### Automatic WebSocket Path Rewriting

Any request carrying WebSocket upgrade headers (`Connection: upgrade` and `Upgrade: websocket`) for a path not starting with `/ws` is automatically rewritten internally to `/ws<path>` (preserving query parameters). Both `/connections` and `/ws/connections` work seamlessly for WebSocket clients.

---

## Endpoints Reference

### System & Dashboard

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/` | Health check; returns `{"hello": "clash-rs"}`. |
| `GET` | `/version` | Returns `{"version": "<version>", "meta": false}` (and optional `commit` when non-empty). |
| `POST` | `/restart` | Restarts the process after 1s (preserving CLI args, env, and launch cwd). Returns `{"status": "ok"}`, `404` (embedded), or `409` (upgrade in progress). |
| `POST` | `/upgrade` | Downloads and installs a newer release from GitHub Releases, verifies SHA-256 checksum and `-V`, backs up the current binary to `<exe>.old`, and restarts after 1 second. See details below. |
| `GET` | `/ui`, `/ui/`, `/ui/{*path}` | Serves `external-ui` static files or falls back to the embedded dashboard (`dashboard` feature). No auth required. |

!!! note "`POST /restart` & `POST /upgrade` Details"
    - **`POST /restart`**: Preserves the original launch working directory (important under `--compatibility`). Returns `404 Not Found` (JSON) when running embedded, or plain-text `409 Conflict` (`"an upgrade is in progress"`) while an upgrade holds the executable lock.
    - **`POST /upgrade` query parameters**: `channel` (`""`, `"auto"`, or `"release"`) and `force=true` (reinstall even if already on the latest version).
    - **`POST /upgrade` status codes**: `200 OK` (upgrade verified and restart scheduled), `400 Bad Request` (invalid `channel`), `404 Not Found` (running embedded), `409 Conflict` (upgrade already in progress), `500 Internal Server Error` (already on latest without `force=true`, or download/verification/install failure).

### Configuration & GeoData

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/configs` | Returns current runtime summary (ports, `bind-address`, `mode`, `log-level`, `ipv6`, `unified-delay`, `allow-lan`, `listeners`, `lan-ips`, `dns-listen`). |
| `PUT` | `/configs` | Full configuration reload from `payload` YAML, `path` (`SafePaths`-checked), or the startup file (optional `?force=`). Waits and returns `204` or `500`. |
| `PATCH` | `/configs` | Runtime partial update for ports, `bind-address`, `mode`, `log-level`, `ipv6`, `unified-delay`, and `allow-lan`. Returns `202 Accepted`. |
| `POST` | `/configs/geo` | Updates GeoData (Country MMDB, ASN MMDB, GeoSite; 60s timeout, atomic rollback) and flushes DNS cache. Returns `204`, `200`, or `500`. |
| `POST` | `/upgrade/geo` | Mihomo-compatible alias for `POST /configs/geo`. |

- **`PUT /configs`**: Accepts optional `?force=` (Mihomo compatibility) and JSON body `{"path"?: string, "payload"?: string}`—uses `payload` YAML directly if given, else loads `path` (validated by `SafePaths`), else reloads the startup config file. Returns `204 No Content` on success or `500` with `{"message": "..."}` on failure.
- **`PATCH /configs`**: Supported keys are `port`, `socks-port`, `redir-port`, `tproxy-port`, `mixed-port`, `bind-address`, `mode`, `log-level`, `ipv6`, `unified-delay`, and `allow-lan`. `allow-lan` applies live without restarting listeners; port/bind changes restart only affected listeners.
- **`POST /configs/geo`**: Returns `204 No Content` on update, `200 OK` with `{"updated": false}` when no GeoData source is configured, or `500` on error.

### Proxies & Proxy Groups

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/proxies` | Lists all proxies and proxy groups (`{"proxies": {...}}`). Proxy secrets (`password`, `uuid`) are omitted from responses. |
| `GET` | `/proxies/{name}` | Details for a single proxy or group (`404` if missing). Proxy secrets (`password`, `uuid`) are omitted from responses. |
| `PUT` | `/proxies/{name}` | Selects an item in a `select` group (or pins/unpins a `url-test` group). Body: `{"name": "<target>"}`. Persists when `profile.store-selected: true`. Returns `202 Accepted`. |
| `GET` | `/proxies/{name}/delay` | Latency test for a proxy or group. Required query params: `?url=<test_url>&timeout=<ms>`. Returns `{"delay": <ms>, "overall": <ms>}`. |
| `GET` | `/group` | Lists all proxy groups (`{"proxies": [...]}`). |
| `GET` | `/group/{name}` | Details for a single proxy group (`404` if not a group). |
| `GET` | `/group/{name}/delay` | Tests all members in a group (`?url=<test_url>&timeout=<ms>` both required; empty `url=` uses group URL). Returns `{"<group_name>": <ms>}`. |
| `GET` | `/group/{name}/decision` | **ClashRS extension**: shows how a `smart` group scores its members for a target (`400` for other groups). Takes the [target parameters](#target-parameters). |

For `GET /group/{name}/delay`, both `url` and `timeout` query parameters must be present for query parsing; pass an empty `url=` to use the group's configured test URL, or provide a URL as a fallback when the group's configured URL is empty or unset.

### Providers

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/providers/proxies` | Lists all proxy providers (`{"providers": {...}}`). |
| `GET` | `/providers/proxies/{provider}` | Single proxy provider details. |
| `PUT` | `/providers/proxies/{provider}` | Triggers refresh of the proxy provider (`202 Accepted`). |
| `GET` | `/providers/proxies/{provider}/healthcheck` | Triggers health check for the provider (`202 Accepted`). |
| `GET` | `/providers/proxies/{provider}/{proxy}` | Details for a specific proxy inside a provider. |
| `GET` | `/providers/proxies/{provider}/{proxy}/healthcheck` | Tests latency of a specific proxy inside a provider (`?url=...&timeout=...`). |
| `GET` | `/providers/rules` | Lists all rule providers (`{"providers": {...}}`). |
| `GET` | `/providers/rules/{provider}` | Single rule provider details. |
| `PUT` | `/providers/rules/{provider}` | Refreshes the rule provider (`202 Accepted`). |
| `GET` | `/providers/rules/{provider}/rules` | **ClashRS extension**: lists the first 500 rules in the provider (`{"rules": [...]}`). |
| `GET` | `/providers/rules/{provider}/match` | **ClashRS extension**: tests whether `?target=<host:port>` matches the provider (`{"match": <bool>, "rule": "<matching rule>"}`). |

### Rules, Connections, Flows & Telemetry

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/rules` | Lists active routing rules (`{"rules": [...]}`). |
| `GET` | `/rules/preview` | **ClashRS extension**: shows which rule and outbound a target gets, without connecting. Takes the [target parameters](#target-parameters). |
| `POST` | `/rules/preview` | The same for a candidate rule list. Body: `{"host": ..., "port": ..., "network": ..., "rules": ["DOMAIN,example.com,DIRECT", ...]}`. |
| `GET` | `/connections` | HTTP snapshot of active connections; WebSocket upgrade streams snapshots (optional `?interval=<secs>`, default `1`). |
| `DELETE` | `/connections` | Closes all active connections. |
| `DELETE` | `/connections/{id}` | Closes a single connection by UUID. |
| `GET` | `/flows` | **ClashRS extension**: flow stats grouped by `(dst_host, dst_port, protocol)`. Supports `?top`, `?include_closed`, and WebSocket `?interval` (see below). |
| `GET` | `/memory` | HTTP returns `{"inuse": <bytes>, "oslimit": <bytes>}`; WebSocket streams updates with the same `oslimit` (`?interval=<secs>`, default `1`, `0` clamped to `1`). |
| `GET` (WS) | `/traffic` (or `/ws/traffic`) | WebSocket stream emitting `{"up": <B/s>, "down": <B/s>}` every second. |
| `GET` (WS) | `/logs` (or `/ws/logs`) | WebSocket stream emitting `LogEvent` JSON messages (skips lagged entries instead of closing the socket). |
| `GET` (WS) | `/ws/events` | **ClashRS extension**: WebSocket stream of core events as JSON (`runId`, `id`, `timestamp`, `type`, `severity`, `source`, `data`). Recent events are replayed first; pass `?run_id=<runId>&since=<id>` to resume. |
| `GET` | `/user-stats` | **ClashRS extension**: returns and resets per-`inboundUser` traffic counters (`{"<user>": {"upload": <bytes>, "download": <bytes>}}`). |

- **`GET /flows` parameters**: `?top=<1..=500>` (default `20`), `?include_closed=<bool>` (default `true`), and WebSocket `?interval=<secs>` (default `5`).

### Cache & DNS

| Method | Path | Description |
| --- | --- | --- |
| `POST` | `/cache/fakeip/flush` | Flushes the Fake-IP mapping table (`400` if Fake-IP is disabled; `204` on success). |
| `POST` | `/cache/dns/flush` | Flushes the DNS response cache (`204 No Content`). |
| `GET` | `/dns/query` | Queries the built-in DNS resolver (`400` in system-resolver mode). Required query params: `?name=<domain>&type=<RRType>` (case-insensitive; an unknown `type` returns `400`, and is treated as `A` up to v0.14.1). Returns DoH-JSON (`Status`, `Question`, `Answer`, etc.). |
| `GET` | `/dns/stats` | **ClashRS extension**: resolver statistics, including the cache hit rate (`501` with the system resolver). |

### Diagnostics

All of these are **ClashRS extensions**.

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/diagnostics/network` | Connects to a target the way a client's connection would (5-second limit), and returns the matched rule, the proxies used, and the time of each stage. Takes the [target parameters](#target-parameters). |
| `GET` | `/diagnostics/proxies/quality` | Connection quality and traffic totals for each proxy, since the last restart or statistics reset. |
| `GET` | `/diagnostics/proxies/quality/{id}` | Recent samples of one proxy, by the `proxyId` from the list. |

#### Target parameters { #target-parameters }

`?host=<domain or IP>` is required. `port` defaults to `443`, and `network` is `tcp` (default) or `udp`.

## Quick `curl` Examples

```bash
# Check version
curl -H "Authorization: Bearer change-me" http://127.0.0.1:9090/version

# Switch routing mode at runtime
curl -X PATCH http://127.0.0.1:9090/configs \
  -H "Authorization: Bearer change-me" \
  -H "Content-Type: application/json" \
  -d '{"mode": "global"}'

# Switch selected node in group PROXY
curl -X PUT http://127.0.0.1:9090/proxies/PROXY \
  -H "Authorization: Bearer change-me" \
  -H "Content-Type: application/json" \
  -d '{"name": "vless-reality"}'

# Query built-in DNS over Unix Domain Socket
curl --unix-socket /tmp/clash-rs.sock \
  "http://localhost/dns/query?name=example.com&type=A"
```
