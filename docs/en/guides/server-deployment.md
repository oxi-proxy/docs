# Server & Multi-User Deployment

ClashRS can operate as a multi-protocol, multi-user proxy server using **`shadowsocks`** (including Shadowsocks 2022 EIH), **`anytls`**, and **`hysteria2`** listeners. Pairing these listeners with `inbound-providers`, `IN-USER` rules, and `GET /user-stats` enables zero-downtime user management, per-user routing, and traffic accounting.

## Architecture Overview { #architecture }

| Building Block | Role in a Multi-User Server | Reference |
| --- | --- | --- |
| `shadowsocks` / `anytls` / `hysteria2` listeners | Authenticated proxy inbounds with `users` lists (`name` + `password`) | [Proxy Protocol Inbounds](../config/inbounds/protocols.md) |
| Listener-scoped `allow-lan: true` | Accepts remote client traffic only on public protocol ports while keeping top-level `allow-lan: false` | [Security Model & Safe Paths](security.md#inbound-allow-lan) |
| `certificate` & `private-key` | TLS certificate chain and key for `anytls` and `hysteria2` (file under `SafePaths` or inline PEM) | [TLS Certificates](../config/types.md#tls-certificates) |
| `inbound-providers` | Loads `listeners:` from a local file (OS file watcher) or HTTP endpoint; updates `users` in place without closing sockets | [Inbound Providers](../config/providers.md#inbound-providers) |
| `IN-USER` rules | Routes, restricts, or binds interfaces per authenticated username | [Routing Rules](../config/rules.md) |
| `GET /user-stats` | Reads and resets per-user upload/download byte counters | [REST API & External Controller](../reference/api.md) |

---

## TLS Certificates & `SafePaths` { #tls-and-safe-paths }

`anytls` and `hysteria2` listeners accept `certificate` and `private-key` as either:

1. **File paths** resolved relative to `-d` and validated by [Safe Paths](security.md#safe-paths), or
2. **Inline PEM text** containing `-----BEGIN` (useful when rendering configs from a secret manager).

Both fields must be **set together** or **both omitted** (omitting both generates a self-signed `localhost` certificate intended only for local testing).

!!! tip "Using Let's Encrypt or External ACME Certificates"
    `SafePaths` rejects symlinks **below** an allowed root directory (such as `/etc/letsencrypt/live/<domain>/fullchain.pem` pointing into `../../archive/`). In production, use an ACME deploy hook to copy the renewed PEM files into `/etc/clash/certs/` (inside `-d`) with tight permissions, rather than symlinking into an external directory.

---

## Main Configuration & Zero-Downtime User Reload { #config-blueprint }

Keep the main `config.yaml` focused on routing, security boundaries, and the `inbound-providers` definition, while placing the multi-user listeners in a separate provider file (or an authenticated HTTP endpoint with `header`).

=== "Main Config (`config.yaml`)"

    ```yaml title="/etc/clash/config.yaml"
    mode: rule
    log-level: info
    allow-lan: false
    ipv6: true

    # Bind controller to loopback (or use external-controller-ipc) for local accounting
    external-controller: 127.0.0.1:9090
    secret: "replace-with-a-strong-secret"
    mcp:
      enable: false

    geosite: geosite.dat

    inbound-providers:
      server-users:
        type: file
        path: ./inbounds/users.yaml
        interval: 0 # uses OS file watcher for automatic hot reload

    # Optional upstream egress proxies (for forwarding selected users to another hop)
    proxies:
      - name: egress-jp
        type: anytls
        server: jp.example.net
        port: 443
        password: "replace-with-egress-password"
        sni: jp.example.net
        udp: true

    rules:
      # Block access to loopback and private RFC1918 networks from public clients
      - IP-CIDR,127.0.0.0/8,REJECT,no-resolve
      - IP-CIDR,10.0.0.0/8,REJECT,no-resolve
      - IP-CIDR,172.16.0.0/12,REJECT,no-resolve
      - IP-CIDR,192.168.0.0/16,REJECT,no-resolve

      # Per-user routing with IN-USER and logical combinators
      - IN-USER,alice,egress-jp
      - AND,((IN-USER,bob),(GEOSITE,cn)),DIRECT,interface=eth0
      - MATCH,DIRECT
    ```

=== "Inbound Provider (`inbounds/users.yaml`)"

    ```yaml title="/etc/clash/inbounds/users.yaml"
    listeners:
      # Shadowsocks 2022 multi-user EIH (TCP + UDP)
      - name: ss2022-server
        type: shadowsocks
        listen: "::"
        port: 8388
        allow-lan: true
        cipher: 2022-blake3-aes-128-gcm
        password: "REPLACE_WITH_BASE64_SERVER_PSK"
        udp: true
        users:
          - name: alice
            password: "REPLACE_WITH_BASE64_ALICE_KEY"
          - name: bob
            password: "REPLACE_WITH_BASE64_BOB_KEY"

      # AnyTLS (TCP + UoT v2) with active-probe fallback on port 8443/TCP
      - name: anytls-server
        type: anytls
        listen: "::"
        port: 8443
        allow-lan: true
        password: "fallback-unused-when-users-non-empty"
        certificate: certs/fullchain.pem
        private-key: certs/privkey.pem
        fallback: 127.0.0.1:80
        users:
          - name: alice
            password: "alice-anytls-password"
          - name: bob
            password: "bob-anytls-password"

      # Hysteria2 (QUIC/UDP) sharing port 8443/UDP alongside AnyTLS TCP
      - name: hy2-server
        type: hysteria2
        listen: "::"
        port: 8443
        allow-lan: true
        password: "fallback-unused-when-users-non-empty"
        certificate: certs/fullchain.pem
        private-key: certs/privkey.pem
        users:
          - name: alice
            password: "alice-hy2-password"
          - name: bob
            password: "bob-hy2-password"
    ```

### Important Protocol & Hot-Reload Notes

- **Zero-downtime user updates**: Editing `users` in `./inbounds/users.yaml` (or refreshing an `http` inbound provider) reloads user credentials **in place** for `shadowsocks`, `anytls`, and `hysteria2` without closing the listening socket or dropping unrelated sessions.
- **HTTP inbound providers**: To pull `listeners:` from a central control plane, switch to `type: http` with `url`, optional `header` (e.g. `Authorization`), `interval` (default `86400` seconds), and cache `path`. See [Inbound Providers](../config/providers.md#inbound-providers).
- **Credential semantics**:
    - **`shadowsocks`**: `password` is the server PSK for Shadowsocks 2022 multi-user EIH, and each `users[].password` must be a Base64 user key matching the cipher's key length (16 bytes for `2022-blake3-aes-128-gcm`, 32 bytes for `2022-blake3-aes-256-gcm` / `2022-blake3-chacha20-ietf-poly1305`).
    - **`anytls` & `hysteria2`**: `password` is required in YAML for single-user mode, and is replaced whenever `users` is non-empty. `anytls` rejects duplicate user passwords during validation.
- **Active-probe camouflage (`anytls.fallback`)**: Unauthenticated TLS connections to `anytls` are forwarded to `fallback` (`host:port`) outside the handshake timeout; if unset, unauthenticated connections are dropped.
- **Port sharing**: `anytls` listens on TCP while `hysteria2` listens on UDP (QUIC), so both can share port `8443` (or `443`) on the same host.

---

## Per-User Routing (`IN-USER`) { #per-user-routing }

Each authenticated session records its matched `users[].name` as `inbound_user`. You can match it directly with `IN-USER` or combine it with other rule types using `AND` / `OR` / `NOT` (see [Routing Rules](../config/rules.md)):

```yaml
rules:
  - IN-USER,alice,egress-jp
  - AND,((IN-USER,bob),(DST-PORT,25)),REJECT
  - AND,((IN-USER,bob),(GEOSITE,cn)),DIRECT,interface=eth0
  - MATCH,DIRECT
```

- `IN-USER` performs an **exact match** on `users[].name` and requires a non-empty payload.
- Combine `IN-USER` with `interface=<iface>` on the outermost rule to pin specific users to dedicated egress NICs on multi-homed servers.

---

## Traffic Accounting (`GET /user-stats`) { #traffic-accounting }

ClashRS tracks per-user upload and download bytes for every authenticated `inbound_user` and exposes them via `GET /user-stats` (see [REST API & External Controller](../reference/api.md)):

```bash
curl -sS -H "Authorization: Bearer replace-with-a-strong-secret" \
  http://127.0.0.1:9090/user-stats
```

Example response:

```json
{
  "alice": { "upload": 10485760, "download": 52428800 },
  "bob": { "upload": 2097152, "download": 8388608 }
}
```

!!! warning "Read-and-Reset Semantics"
    `GET /user-stats` **returns and resets** the internal per-user counters on every call. Ensure that only a single accounting collector polls this endpoint and persists the returned deltas to your billing or metrics store.

---

## Validation & Production Hardening Checklist { #hardening-checklist }

1. **Validate the configuration before reload or restart**:

    ```bash
    clash-rs -d /etc/clash -c config.yaml -t --strict-config
    ```

2. **Run under `systemd` with minimal privileges**:
    - Grant `CAP_NET_BIND_SERVICE` if binding privileged ports such as `443`, and raise `LimitNOFILE=1048576` for high concurrency (see the `systemd` unit in [CLI, Environment & Build Features](../reference/cli.md)).
3. **Keep the controller local**:
    - Bind `external-controller` to `127.0.0.1:9090` (with a strong `secret`) or use `external-controller-ipc` over a permission-restricted Unix Domain Socket. If you must expose TCP externally, both `secret` and explicit `external-controller-cors.allow-origins` are required.
4. **Disable unused features on headless servers**:
    - Keep top-level `allow-lan: false` (set `allow-lan: true` only on authenticated protocol listeners).
    - Set `mcp: { enable: false }` if you do not use AI tools on the server.
5. **Tune memory on constrained VPS nodes**:
    - Set `CLASH_RS_MEM_LIMIT_MB` (and optionally `CLASH_RS_MEM_HARD_RATIO`) in the `systemd` unit environment when running on low-memory instances. See [Runtime Environment Variables](../reference/cli.md).
