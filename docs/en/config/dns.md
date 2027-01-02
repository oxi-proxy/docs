# DNS Configuration

ClashRS includes an anti-spoofing DNS resolver and a multi-protocol local DNS server supporting UDP, TCP, DoT, DoH, and DoH3.

When `dns.enable` is `false` (default), ClashRS delegates name resolution to the operating system (`SystemResolver`) and starts no local DNS server.

## All `dns` Fields

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `enable` | `bool` | `false` | Enable the built-in DNS resolver and optional local DNS server. |
| `ipv6` | `bool` | `false` | Resolve `AAAA` records. **Effective value is `config.ipv6 && dns.ipv6`** (both must be `true`). |
| `use-hosts` | `bool` | `true` | Look up top-level `hosts` entries before querying upstreams (`localhost -> 127.0.0.1` is always present). |
| `listen` | `string` or object | `None` | Local DNS server bind address(es). Omit to disable the local DNS listener. See [DNS Listeners](#dns-listeners). |
| `enhanced-mode` | `normal` \| `fake-ip` \| `redir-host` | `normal` | `fake-ip` allocates synthetic IPs from `fake-ip-range` / `fake-ip-range6`. **`redir-host` is accepted for parsing only and is a no-op** (logs a warning). |
| `fake-ip-range` | CIDR string | `"198.18.0.1/16"` | IPv4 address pool used in `fake-ip` mode (minimum host bits `>= 2`, i.e. `<= /30`; set to `""` to disable IPv4 Fake-IP). Validated even when `dns.enable: false`. |
| `fake-ip-range6` | CIDR string | `""` (disabled) | IPv6 address pool for `fake-ip` mode (`<= /125`; `""` disables). Requires `ipv6: true` and `dns.ipv6: true`. See [Fake-IP & `hosts`](#fake-ip-hosts-behavior). |
| `fake-ip-filter` | `list[string]` | `[]` | Domains or `rule-set:` entries that bypass Fake-IP and return real IPs (outbound proxy server hostnames are auto-excluded). See notes below. |
| `default-nameserver` | `list[string]` | `["114.114.114.114", "8.8.8.8"]` | Bootstrap DNS servers used to resolve hostnames of DoH/DoT upstreams and `proxy-server-nameserver`. **Must be non-empty and contain IP addresses only** (no hostnames). Unaffected by `respect-rules`. |
| `nameserver` | `list[string]` | `[]` | Primary upstream DNS servers. Must be non-empty when `dns.enable: true`, except when Mihomo-style TUN is active (in which case empty `nameserver` falls back to `default-nameserver`). |
| `fallback` | `list[string]` | `[]` | Secondary upstream DNS servers used according to `fallback-filter`. |
| `fallback-filter` | object | See below | Rules deciding when to prefer `fallback` results over `nameserver`. |
| `proxy-server-nameserver` | `list[string]` | `[]` | Dedicated upstreams for resolving outbound proxy server hostnames (domain-based DoH/DoT URLs are allowed and bootstrapped via `default-nameserver`). Unaffected by `respect-rules`. |
| `nameserver-policy` | `ordered map[key -> string \| list[string]]` | `{}` | Per-domain / `rule-set:` upstream override evaluated in **configuration order** (first match wins). See notes below. |
| `edns-client-subnet` | object | `None` | Attach ECS to upstream queries (`ipv4` and/or `ipv6` CIDR; at least one must be set). Does not overwrite an existing ECS option on incoming requests. |
| `respect-rules` | `bool` | `false` | Route `nameserver`, `fallback`, and `nameserver-policy` upstream traffic through the rule engine instead of `DIRECT`. |

- **`fake-ip-filter` patterns**: Matches case-insensitive `StringTrie` patterns (such as `*.lan`, `+.example.com`) as well as `rule-set:<name>` or comma-separated `rule-set:a,b` referencing `domain` or `classical` rule providers (`ipcidr` providers are rejected when `enhanced-mode: fake-ip`). Outbound proxy server hostnames are automatically excluded to prevent loops.
- **`nameserver-policy` syntax & caching**: Keys accept a single domain/wildcard, comma-separated domains (`"a.com,+.b.com"`), or `rule-set:a,b` (`domain` or `classical` rule providers; `ipcidr` is rejected). Values accept a single upstream string or a list of upstream strings ([`OneOrMany`](types.md#oneormany); an empty list or all-skipped entries fail with `InvalidConfig`). Cached DNS responses clear automatically when a referenced rule provider loads or updates.

!!! note "Unsupported Mihomo DNS Keys"
    `use-system-hosts`, `cache-algorithm`, `fake-ip-filter-mode`, and `direct-nameserver` are not implemented in ClashRS. Response caching uses a fixed 1,024-entry LRU cache (and a 1,024-entry, 3-second reverse IP→domain cache).

## Fake-IP & `hosts` Behavior { #fake-ip-hosts-behavior }

- **Pool validation (`fake-ip-range` & `fake-ip-range6`)**:
    - An empty string `""` disables that address family; at least one active pool is required when `enhanced-mode: fake-ip`.
    - Multicast ranges are rejected.
    - Minimum host bits are `>= 2` for IPv4 (`<= /30`) and `>= 3` for IPv6 (`<= /125`, reserving `::0..=::3` and the last address); TUN reserved addresses are excluded from leases.
    - When `fake-ip-range6` is enabled alongside TUN (`tun.enable`, `dns.enable`, `dns.ipv6`, `enhanced-mode: fake-ip`), ClashRS automatically derives `tun.gateway-v6` (`<network + 1>/<prefix_len>`) if omitted — except on Apple platforms (macOS, iOS, tvOS) — and rejects an explicit `tun.gateway-v6` inside the leasable range.
- **`HTTPS` / `SVCB` suppression**: `HTTPS` and `SVCB` queries (including service-prefixed labels such as `_8443._https.example.com`) for Fake-IP names return an empty `NOERROR` response so clients do not bypass Fake-IP via `ipv4hint`/`ipv6hint`. Names matched by `hosts` or `fake-ip-filter` resolve normally.
- **Other record types**: Non-`A`/`AAAA` queries (`TXT`, `MX`, `SRV`, etc.) in `fake-ip` mode are forwarded upstream directly.
- **`hosts` precedence**: When `use-hosts: true`, local DNS listeners answer `A`/`AAAA` queries directly from `hosts` even in `normal` mode, and `hosts` takes precedence over Fake-IP.

## Local DNS Listeners (`dns.listen`) { #dns-listeners }

`dns.listen` supports two forms:

=== "Single UDP String"

    ```yaml
    dns:
      enable: true
      listen: 127.0.0.1:5353
    ```

    A leading colon such as `:5353` expands to `0.0.0.0:5353`.

=== "Multi-Protocol Map"

    Expose UDP, TCP, DoT, DoH, and DoH3 simultaneously:

    ```yaml
    dns:
      enable: true
      listen:
        udp: 127.0.0.1:5353
        tcp: 127.0.0.1:5353
        dot:
          addr: 127.0.0.1:853
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
        doh:
          addr: 127.0.0.1:8443
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
          hostname: dns.example.com
        doh3:
          addr: 127.0.0.1:8443
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
          hostname: dns.example.com
    ```

    - `dot`: `addr` (required), optional `ca-cert`, `ca-key`.
    - `doh` & `doh3`: `addr` (required), optional `ca-cert`, `ca-key`, `hostname` (TLS / QUIC SNI).
    - Encrypted listeners (`dot`, `doh`, `doh3`) present X.509 certificate chains and fall back to a built-in self-signed certificate when both `ca-cert` and `ca-key` are omitted. **`ca-cert` and `ca-key` must be set together or both omitted** (specifying only one returns an error).

## Upstream URL Syntax

| Scheme | Default Port | Example |
| --- | --- | --- |
| `udp://` (or omitted) | `53` | `1.1.1.1`, `8.8.8.8:5353#PROXY`, `dns.google:5353`, `[2400:3200::1]:5353`, `2001:db8::1#PROXY` |
| `tcp://` | `53` | `tcp://8.8.8.8:53` |
| `tls://` (DoT) | `853` | `tls://dns.quad9.net:853` |
| `https://` (DoH) | `443` | `https://cloudflare-dns.com/dns-query` |
| `dhcp://` | — | `dhcp://eth0` (queries DNS from the interface's DHCP lease) |
| `system` | — | `system` (v0.14.1+) |
| `rcode://` | — | `rcode://success`, `rcode://name_error`, `rcode://refused` (after v0.14.1) |

Important details verified from source:

- **`system`** uses the operating system's DNS servers. It is skipped with a warning on iOS and Android, and ignores a proxy fragment.
- **`rcode://`** answers with a fixed response code instead of asking a server, mostly for `nameserver-policy`, for example to block a domain. It wins over the other servers in its list.
- **Scheme-less UDP** accepts explicit ports (`8.8.8.8:5353#PROXY`), hostnames with ports (`dns.google:5353`), bracketed IPv6 with ports (`[2400:3200::1]:5353`), and bare IPv6 with fragments (`2001:db8::1#PROXY`).
- **DoH path**: The path and query of an `https://` URL are used as written. Without a path, `/dns-query` is used. Connecting to an IP-literal DoH server disables hostname certificate verification.
- **URL fragment routing modifiers** (separated by `&` after `#`; non-ASCII proxy and interface names are percent-decoded):
    - `#<proxy_name>` or `#proxy=<proxy_name>` — send DNS queries through a specific outbound proxy or group. When `dns.enable: true`, references in `nameserver`, `fallback`, and `nameserver-policy` are validated at load against defined `proxies`, `proxy-groups`, `DIRECT`, `REJECT`, and `GLOBAL` (unknown names fail with `InvalidConfig`). On `default-nameserver` and `proxy-server-nameserver`, non-`DIRECT` proxy fragments log a warning and are ignored (bootstrap always goes `DIRECT`).
    - `#interface=<iface|auto>` — bind upstream queries to a specific interface (`auto` detects the default physical interface; inherited automatically when TUN is active).
- **Resilience**: Domain-based upstreams whose initial bootstrap lookup fails retry on subsequent queries. Truncated UDP replies (`TC=1`) automatically retry over TCP and are never cached.

```yaml
nameserver:
  - https://1.1.1.1/dns-query#PROXY
  - 223.5.5.5#interface=eth0
```

## `fallback-filter`

Decides whether to use the answer from `nameserver` or `fallback`. It has no effect when `fallback` is empty, and it only applies to `A` and `AAAA` queries. Other record types use `nameserver-policy` or `nameserver`.

Write it either as `rules` or with the Mihomo-compatible fields. Setting both is a configuration error.

### `rules` (Recommended) { #fallback-filter-rules }

!!! note "Version"
    `rules` requires v0.12.2 or later. Older versions ignore it and use the defaults of the Mihomo-compatible fields.

Each rule is `TYPE,payload,target`, where the target is `nameserver` or `fallback`. The first matching rule applies, and the last rule must be `MATCH`.

| Type | Matches |
| --- | --- |
| `DOMAIN` | The exact domain. |
| `DOMAIN-SUFFIX` | The domain and its subdomains. |
| `IP-CIDR` / `IP-CIDR6` | The IP returned by `nameserver` is in this range. |
| `GEOIP` | The IP returned by `nameserver` belongs to this country. Requires `mmdb`. |
| `RULE-SET` | The domain or returned IP is in this [rule provider](providers.md). Only `behavior: domain` and `behavior: ipcidr` are accepted. |
| `MATCH` | Everything. Written as `MATCH,target`. |

```yaml
rule-providers:
  cn_ip:
    type: http
    behavior: ipcidr
    format: mrs
    url: "https://fastly.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@meta/geo/geoip/cn.mrs"
    path: ./ruleset/cn_ip.mrs
  private_ip:
    type: http
    behavior: ipcidr
    format: mrs
    url: "https://fastly.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@meta/geo/geoip/private.mrs"
    path: ./ruleset/private_ip.mrs

dns:
  enable: true
  nameserver: [223.5.5.5]
  fallback: [tls://1.1.1.1:853]
  fallback-filter:
    rules:
      - DOMAIN-SUFFIX,google.com,fallback
      - IP-CIDR,240.0.0.0/4,fallback
      - RULE-SET,private_ip,nameserver
      - RULE-SET,cn_ip,nameserver
      - MATCH,fallback
```

- A rule provider used here and in the routing `rules` is loaded only once.
- Put domain rules first. A domain rule reached before any IP rule queries only its target, even if that query fails.
- Once an IP rule or `MATCH,nameserver` is reached, both groups are queried. `fallback` is also used when `nameserver` fails or returns no IP.
- Rules whose provider or MMDB has not loaded yet do not match.
- Rule options such as `no-resolve` are not supported.

### Mihomo-Compatible Fields { #fallback-filter-mihomo }

These fields apply whenever `rules` is not set, including when `fallback-filter` is omitted.

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `geoip` | `bool` | `true` | If `nameserver` returns an IP outside `geoip-code`, prefer `fallback`. If no `mmdb` is configured/loaded, the filter evaluates to `true` (uses `fallback`). |
| `geoip-code` | `string` | `"CN"` | ISO country code (normalized to uppercase). |
| `ipcidr` | `list[CIDR]` | `[]` | Results matching any of these CIDRs trigger `fallback`. |
| `domain` | `list[string]` | `[]` | Queries matching these domains always use `fallback`. |

`geoip` treats private addresses and IPs with no known country as trusted. When replacing it with `rules`, add a rule for private addresses, as in the example above. IPs with no known country then follow `MATCH`.

## Complete DNS Example

```yaml
ipv6: true
mmdb: Country.mmdb

hosts:
  router.lan: 192.168.1.1

dns:
  enable: true
  ipv6: true
  use-hosts: true
  listen:
    udp: 127.0.0.1:5353
    tcp: 127.0.0.1:5353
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
  nameserver-policy:
    "+.internal.example.com":
      - 192.168.1.1
      - 192.168.1.2
  edns-client-subnet:
    ipv4: 198.51.100.0/24
  respect-rules: false
```
