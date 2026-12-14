# Transparent Proxy & Gateway Deployment

Transparent proxying intercepts TCP and UDP traffic at the network layer so applications or LAN devices do not need per-app HTTP/SOCKS proxy settings. ClashRS supports three transparent proxy mechanisms: **TUN**, **TProxy**, and **Redir**.

## Choosing a Mode: TUN vs. TProxy vs. Redir { #mode-comparison }

| Mechanism | Platforms | Build Feature | Traffic Coverage | DNS Handling | Typical Use Case |
| --- | --- | --- | --- | --- | --- |
| **[TUN](../config/tun.md)** (`tun`) | Linux, Windows, macOS, FreeBSD, Android/iOS/tvOS/OpenHarmony (`fd://`) | `tun` (`standard`) | L3 IP (TCP + UDP via `watfaq_netstack`) | Built-in `dns-hijack` (`["any:53"]` + TUN subnet DNS hosts) and `dns-mode` | Workstations, cross-platform desktops, or Linux gateways without manual `iptables`/`nftables` plumbing |
| **[TProxy](../config/inbounds/transparent.md)** (`type: tproxy`) | Linux, Android | `tproxy` (`standard`) | L4 TCP + UDP (`IP_TRANSPARENT`) | Built-in UDP `dns-hijack: true` (default) or LAN queries to `dns.listen` | Linux routers / LAN gateways with existing `nftables` or `iptables` policy routing |
| **[Redir](../config/inbounds/transparent.md)** (`type: redir`) | Linux | `redir` (`standard`) | TCP only (`SO_ORIGINAL_DST` / `IP6T_SO_ORIGINAL_DST`) | No built-in DNS hijack (use `dns.listen` + NAT redirect) | Legacy Linux hosts where only TCP NAT `REDIRECT` is available |

### Decision Rules

- **Start with TUN** on desktops, workstations, and most Linux gateways. With `auto-route: true` (the default), ClashRS configures Linux policy routing via **rtnetlink directly** (no external `iproute2` binary required) and watches network changes automatically.
- **Choose TProxy** on dedicated Linux LAN routers where you already control packet marking in `nftables`/`iptables` and want kernel-level L4 forwarding for both TCP and UDP without a TUN interface.
- **Avoid Redir** unless UDP proxying is unnecessary and only TCP `REDIRECT` is available.

!!! warning "Linux `tun.auto-redirect` Is Not Supported"
    Setting `tun.auto-redirect: true` on Linux when `tun.enable: true` fails with `InvalidConfig`. Use `auto-route: true` with `so-mark` and `route-table` for TUN, or switch to a `tproxy` listener.

---

## Blueprint A: Linux Workstation or Gateway with TUN { #tun-blueprint }

This blueprint ties together:

- **Loop avoidance**: `routing-mark: 6666` (also inherited by DNS upstreams) paired with `tun.so-mark: 6666` and `tun.route-table: 2468`. On Linux with `auto-route: true`, `so-mark` resolves in order `tun.so-mark` → `routing-mark` → `tun.route-table` (default `2468`).
- **Built-in Fake-IP DNS**: `dns.enhanced-mode: fake-ip` with `fake-ip-filter` for local domains and `fallback-filter` to avoid DNS poisoning (you can also replace the Mihomo-style `fallback-filter` with v0.12.2+ [`fallback-filter.rules`](../config/dns.md#fallback-filter-rules)).
- **TUN capture**: `auto-route: true`, `auto-detect-interface: true`, `dns-hijack: ["any:53"]`, and `route-exclude-address` for local LAN ranges. (`strict-route: true` is accepted cross-platform; its active WFP filtering applies on Windows.)

```yaml title="/etc/clash/config.yaml"
mode: rule
log-level: info
allow-lan: false
ipv6: true
routing-mark: 6666

external-controller: 127.0.0.1:9090
secret: "replace-with-a-strong-secret"

mmdb: Country.mmdb
geosite: geosite.dat

dns:
  enable: true
  ipv6: true
  use-hosts: true
  enhanced-mode: fake-ip
  fake-ip-range: 198.18.0.1/16
  fake-ip-filter:
    - "*.lan"
    - "+.local"
    - "time.windows.com"
  default-nameserver:
    - 223.5.5.5
    - 8.8.8.8
  proxy-server-nameserver:
    - https://dns.alidns.com/dns-query
  nameserver:
    - 223.5.5.5
    - 119.29.29.29
  fallback:
    - tls://1.1.1.1:853
    - https://dns.google/dns-query
  fallback-filter:
    geoip: true
    geoip-code: CN
    ipcidr:
      - 240.0.0.0/4
    domain:
      - "+.google.com"
      - "+.github.com"

tun:
  enable: true
  stack: mixed
  auto-route: true
  auto-detect-interface: true
  strict-route: true
  so-mark: 6666
  route-table: 2468
  dns-hijack:
    - any:53
  route-exclude-address:
    - 192.168.0.0/16
    - 10.0.0.0/8

proxies:
  - name: ss-2022
    type: ss
    server: ss.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "REPLACE_WITH_BASE64_PSK"
    udp: true

proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - ss-2022
      - DIRECT

rules:
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,10.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,172.16.0.0/12,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOSITE,cn,DIRECT
  - GEOIP,CN,DIRECT,no-resolve
  - MATCH,PROXY
```

For full TUN field behavior and platform-specific details (Windows WFP `strict-route`, macOS `utun`, FreeBSD FIBs), see [TUN Transparent Proxy](../config/tun.md).

---

## Blueprint B: Linux LAN Gateway with TProxy { #tproxy-blueprint }

When running ClashRS as a LAN gateway using `tproxy`, keep top-level `allow-lan: false` so local shorthand ports (`mixed-port`, `port`, `socks-port`) are never opened to the LAN, and grant LAN access **only** on the named `tproxy` listener.

!!! warning "Remove `tproxy-port` When Using a Named Listener"
    Do not declare both top-level `tproxy-port: 7893` and a named `tproxy` listener on port `7893`; otherwise the auto-generated `TPROXY-IN` and your named listener will compete for the same port.

```yaml title="/etc/clash/config.yaml"
mode: rule
log-level: info
allow-lan: false
ipv6: true
routing-mark: 6666

external-controller: 127.0.0.1:9090
secret: "replace-with-a-strong-secret"

mmdb: Country.mmdb
geosite: geosite.dat

dns:
  enable: true
  ipv6: true
  use-hosts: true
  listen:
    udp: 0.0.0.0:5353
    tcp: 0.0.0.0:5353
  enhanced-mode: fake-ip
  fake-ip-range: 198.18.0.1/16
  fake-ip-filter:
    - "*.lan"
    - "+.local"
    - "time.windows.com"
  default-nameserver:
    - 223.5.5.5
    - 8.8.8.8
  proxy-server-nameserver:
    - https://dns.alidns.com/dns-query
  nameserver:
    - 223.5.5.5
    - 119.29.29.29
  fallback:
    - tls://1.1.1.1:853
    - https://dns.google/dns-query
  fallback-filter:
    geoip: true
    geoip-code: CN
    ipcidr:
      - 240.0.0.0/4

listeners:
  - name: tproxy-in
    type: tproxy
    listen: "::"
    port: 7893
    allow-lan: true
    udp: true
    dns-hijack: true
    fw-mark: 6666

proxies:
  - name: ss-2022
    type: ss
    server: ss.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "REPLACE_WITH_BASE64_PSK"
    udp: true

proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - ss-2022
      - DIRECT

rules:
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,10.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,172.16.0.0/12,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOSITE,cn,DIRECT
  - GEOIP,CN,DIRECT,no-resolve
  - MATCH,PROXY
```

### Linux Policy Routing & Firewall Requirements for TProxy

ClashRS handles packet reception (`IP_TRANSPARENT`), UDP DNS hijacking (`dns-hijack: true`), and built-in self-loop protection, while the Linux host must forward LAN packets to port `7893`:

1. Enable IP forwarding (`net.ipv4.ip_forward=1`, and `net.ipv6.conf.all.forwarding=1` if routing IPv6).
2. Add a local policy route sending packets marked for TProxy (for example fwmark `1`) to `lo` in a dedicated routing table.
3. In your `nftables` or `iptables` `PREROUTING` rules, bypass loopback/private/multicast destinations and **bypass packets carrying `routing-mark` (`6666`)**, then redirect remaining LAN TCP/UDP traffic with `TPROXY` to port `7893`.
4. Point LAN DHCP DNS either at the gateway's `dns.listen` port (`5353`, or `53` if bound with `CAP_NET_BIND_SERVICE`) or let `tproxy`'s `dns-hijack: true` intercept UDP port 53 directly.

See [Transparent Proxy Inbounds](../config/inbounds/transparent.md) and [DNS Configuration](../config/dns.md) for all listener and resolver options.

---

## Running Under `systemd` (Linux) { #systemd }

Both TUN (rtnetlink route management) and TProxy (`IP_TRANSPARENT`) require `CAP_NET_ADMIN`. If `dns.listen` binds directly to port `53`, also grant `CAP_NET_BIND_SERVICE`.

- Keep `config.yaml`, `Country.mmdb`, `geosite.dat`, and any providers inside `/etc/clash` (or allow extra roots via `SAFE_PATHS`; see [Safe Paths](security.md#safe-paths)).
- Use the reference `systemd` unit in [CLI, Environment & Build Features](../reference/cli.md), which configures `AmbientCapabilities=CAP_NET_ADMIN CAP_NET_BIND_SERVICE`, `CapabilityBoundingSet`, and `LimitNOFILE=1048576`.

---

## Verification Checklist { #verification }

Run these checks before switching production traffic onto the gateway:

1. **Validate syntax and catch unknown keys**:

    ```bash
    clash-rs -d /etc/clash -c config.yaml -t --strict-config
    ```

    Fix any unknown YAML keys (such as `fwmark`, `tun.inet4-address`, or `tun.auto-redirect: true`) reported under `--strict-config`.

2. **Check built-in DNS & Fake-IP mapping** (via [REST API](../reference/api.md)):

    ```bash
    curl -H "Authorization: Bearer replace-with-a-strong-secret" \
      "http://127.0.0.1:9090/dns/query?name=example.com&type=A"
    ```

    With `enhanced-mode: fake-ip`, proxied domains should resolve inside `198.18.0.0/16`, while domains listed in `fake-ip-filter` should return real IPs.

3. **Verify active routing and absence of loops**:
   - Inspect live connections via `GET /connections` or the embedded dashboard at `http://127.0.0.1:9090/ui/`.
   - Confirm that outbound proxy traffic leaves via the physical interface (and carries `routing-mark: 6666` on Linux) without re-entering TUN or `tproxy-in`.

4. **Run automated config and leak checks (optional)**:
   - If [MCP & AI Assistant](mcp.md) is enabled on the controller, run `audit_config` (checks DNS/TUN alignment, `strict-route`, rule shadowing, and open LAN listeners) and `check_leaks` (checks `GEOIP`/`IP-CIDR` rules missing `no-resolve`, plain-text DNS leaks, and IPv6/TUN bypass; pass `probe: true` to compare public IPs and authoritative DNS resolvers).
