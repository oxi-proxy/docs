# Mihomo Compatibility & Migration

ClashRS can operate as a drop-in replacement for Mihomo in ClashRS-compatible launchers (such as [Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu), [Clash Macaron](../quick-start/gui.md#clash-macaron), or the [Clash Verge Rev compatible fork](../quick-start/gui.md#clash-verge-rev)) and load most existing Mihomo profiles with minimal adjustments.

!!! note "Safe Paths Apply in Both Modes"
    Both normal and compatibility modes confine configuration-supplied paths to the working directory (`-d`) by default. See [Security Model & Safe Paths](security.md#safe-paths) for `SAFE_PATHS` and symlink rules.

## Mihomo Compatibility Mode

Enable compatibility mode when sharing a data directory and GeoData files with Mihomo:

=== "CLI Flag"

    ```bash
    clash-rs --compatibility -d ./profiles -f config.yaml
    ```

    This loads `./profiles/config.yaml` and sets `./profiles` as the working directory (if `-d` is omitted, the current directory is used).

=== "Environment Variable"

    For launchers with a fixed command line, set:

    ```bash
    CLASH_RS_COMPATIBILITY_MODE=1   # or "true" (case-insensitive)
    ```

    To disable it later, unset the variable and omit `--compatibility`, then restart ClashRS.

### What Compatibility Mode Changes

1. **Default GeoData paths** (applied only when omitted in YAML; preserved across profile reloads; resolved under [Safe Paths](security.md#safe-paths)):

    | YAML Key | Default in Compatibility Mode |
    | --- | --- |
    | `mmdb` | `Country.mmdb` |
    | `geosite` | `geosite.dat` |

2. **Isolated proxy selection cache**:
    - With `profile.store-selected: true`, compatibility mode stores selections in **`clash-rs-cache.db`** instead of `cache.db`, leaving Mihomo's `cache.db` untouched.
    - A hot reload keeps the cache filename selected at startup.

3. **Single-dash IPC flag aliases**:
    - ClashRS automatically rewrites `-ext-ctl-unix` and `-ext-ctl-pipe` to `--ext-ctl-unix` / `--ext-ctl-pipe` before parsing CLI options.

---

## Quick Migration Checklist (Mihomo → ClashRS)

| Mihomo Feature / Key | ClashRS Equivalent or Status |
| --- | --- |
| `fwmark` | Use `routing-mark` |
| `tun.inet4-address` / `tun.inet6-address` | Use `tun.gateway` / `tun.gateway-v6` |
| `tun.auto-redirect: true` (Linux) | Rejected when `tun.enable: true`; use `auto-route: true` (default) with `so-mark` & `route-table` |
| `dns.enhanced-mode: redir-host` | Not supported (no-op); use `fake-ip` or `normal` |
| `dns.nameserver: ["system"]` | **Supported** from v0.14.1, except on iOS and Android (skipped) |
| `dns.nameserver-policy` | **Supported** (single upstream or list, comma-separated domains, `rule-set:` keys, evaluated in config order) |
| `hosts` values | **Supported** (one IP, a list of IPs, or another domain) |
| `mmdb` (`geoip.metadb`) | **Supported** (both MaxMind `geoip2::Country` and Mihomo `geoip.metadb`, including service tags) |
| `proxies[].type: http / snell / ssr` | Not supported (parse error) |
| `hysteria2` (`skip-cert-verify`, `up`/`down`) | `skip-cert-verify` defaults to `false`; `up`/`down` accept Mihomo bandwidth strings and negotiate Brutal CC when `up > 0` with fixed `Hysteria-CC-RX` (else BBR). See [Hysteria2](../config/outbounds/hysteria2.md). |
| `vmess` without `cipher` | Explicitly set `cipher: auto` (or concrete cipher) |
| `http` provider `header` | **Supported** on `proxy-providers`, `rule-providers`, and `inbound-providers` |
| `proxy-groups` `filter` / `include-all` | Not implemented |
| `rules`: `FINAL`, `SUB-RULE`, `UID` | Not supported (use `MATCH` instead of `FINAL`); `IP-ASN` is supported with `asn-mmdb` |
| `rule-providers` `format: mrs` | Supported for `domain` and `ipcidr` (`classical` unsupported) |
| External paths outside `-d` | Confined by default; see [Safe Paths](security.md#safe-paths) to allow extra roots via `SAFE_PATHS` |
