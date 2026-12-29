# TUN Transparent Proxy

ClashRS provides a built-in userspace network stack (`smoltcp` / `watfaq_netstack`) for L3 TUN transparent proxying across Windows, Linux, macOS, FreeBSD, Android, iOS, tvOS, and OpenHarmony (`ohos`).

Requires the `tun` Cargo feature (enabled in `standard` / default builds).

## Native Mode vs. Mihomo-Compatible Mode

ClashRS automatically enters **Mihomo-compatible (shared-profile) TUN translation** whenever any of the following fields is set:

- `stack`, `dns-mode`, `auto-detect-interface`, or `auto-route` is present
- `route-address` or `route-exclude-address` is non-empty

Setting `strict-route: true` alone does **not** trigger shared-profile defaults.

Defaults compare as follows:

| Field | Native Default | Mihomo-Mode Default |
| --- | --- | --- |
| `gateway` | `198.18.0.1/24` | `<fake-ip-range network + 1>/30` when `tun.enable: true`, `tun.stack` is set, and `dns.fake-ip-range` is non-empty; otherwise `198.18.0.1/24` |
| `gateway-v6` | Derived from `dns.fake-ip-range6` when active (except Apple platforms); otherwise `None` | Derived from `dns.fake-ip-range6` when active (except Apple platforms); otherwise `fdfe:dcba:9876::1/126` when top-level `ipv6: true` |
| `auto-route` | `true` | `true` |
| `auto-detect-interface` | `true` (when omitted) | `true` |
| `dns-hijack` | Disabled | `["any:53"]` (only when `dns.enable: true`) + TUN subnet DNS hosts |
| `dns-mode` | `None` | `""` (`Auto`: `hijack` when automatic routing and DNS interception are both enabled outside macOS, else `disabled`) |

## All `tun` Fields

| Key | Alias | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `enable` | — | `bool` | `false` | Enable the TUN inbound. |
| `device-id` | `device-url`, `device` | `string` | `"utun1989"` | Device specifier: `fd://<N>` (Unix pre-opened fd), `dev://<NAME>` (Windows also supports `dev://NAME?guid=<uuid>`), or bare `<NAME>`. |
| `stack` | — | `mips` \| `system` \| `gvisor` \| `mixed` | `None` | Mihomo compatibility field. All values use the same native Rust `watfaq_netstack` stack. |
| `dns-mode` | — | `""` (`Auto`) \| `disabled` \| `native` \| `hijack` | `None` (`Auto` in Mihomo mode) | Controls TUN adapter DNS setup and WFP DNS blocking (notably on Windows). `native`/`hijack` require DNS and TUN DNS interception when enabled (see notes below). |
| `auto-detect-interface` | — | `bool` | `true` (when omitted) | Omitted or `true` enables outbound physical interface detection and network-change watching (when `interface` is unset); `false` disables both (see notes below). |
| `strict-route` | — | `bool` | `false` | Strict anti-leak routing (effective only when `auto-route` resolves to `true`). Currently implemented via Windows Filtering Platform (WFP). Does not by itself trigger shared-profile defaults. |
| `auto-redirect` | — | `bool` | `false` | Mihomo compatibility field. **Fails with `InvalidConfig` on Linux when `tun.enable: true` and `auto-redirect: true`** (no Linux redirect backend); ignored elsewhere. |
| `exclude-interface` | — | `list[string]` | `[]` | **Windows-only compiled field** accepted for shared-profile compatibility (no-op). Not defined on non-Windows platforms. |
| `gateway` | — | IPv4 CIDR | `198.18.0.1/24` (`<fake-ip-range network + 1>/30` when `tun.enable` + `stack` + non-empty `fake-ip-range`) | TUN IPv4 address and subnet. |
| `gateway-v6` | — | IPv6 CIDR | Derived from `dns.fake-ip-range6` (non-Apple), or `fdfe:dcba:9876::1/126` (Mihomo mode + `ipv6: true`), else `None` | TUN IPv6 address and subnet (setting this enables TUN IPv6). Auto-derived when omitted; must not fall inside `fake-ip-range6` leases (see notes below). |
| `routes` | — | `list[CIDR]` | `None` | Custom routes installed in native mode. When `auto-route: true`, `routes` are merged into the included prefixes before subtracting `route-exclude-address`. |
| `route-all` | — | `bool` | `false` | Route all traffic through TUN in native mode (used only when `auto-route: false`). |
| `auto-route` | — | `bool` | **`true`** (in both native and Mihomo modes) | Automatic route installation. Set `auto-route: false` to use native `route-all` / `routes` alone (still triggers shared-profile defaults; see notes below). |
| `route-address` | — | `list[CIDR]` | `[]` | Subnets routed into TUN (requires `auto-route: true`). Defaults to `0.0.0.0/0` (and `::/0` with IPv6) when empty and `route-exclude-address` is set. |
| `route-exclude-address` | — | `list[CIDR]` | `[]` | Subnets carved out from `route-address` / full routes (requires `auto-route: true`). |
| `mtu` | — | `u16` | `65535` (Windows), `1500` (other platforms) | TUN interface MTU. |
| `so-mark` | — | [`SocketMark`](types.md#socketmark) | Fallback: `tun.so-mark` -> `routing-mark` -> `route-table` (`2468`) on Linux | Linux/Android `SO_MARK` for policy-routing loop avoidance (fallback applies on Linux full routing with `auto-route: true`). |
| `route-table` | — | `u32` | `2468` | Linux policy routing table ID (also final `so-mark` fallback); bypass FIB number on FreeBSD. |
| `dns-hijack` | — | `bool` or `list[string]` | Disabled (native) / `["any:53"]` (Mihomo when `dns.enable: true`) | DNS interception rules inside TUN. See below. |

### Key Field Interactions

- **`gateway-v6` derivation**: When omitted, ClashRS (1) derives `<fake-ip-range6 network + 1>/<prefix_len>` if `tun.enable`, `dns.enable`, `dns.ipv6`, `enhanced-mode: fake-ip`, and `fake-ip-range6` are all set (except on Apple platforms), or (2) falls back to `fdfe:dcba:9876::1/126` in shared-profile mode when top-level `ipv6: true`. Configuring an explicit `gateway-v6` inside `fake-ip-range6`'s leasable range fails with `InvalidConfig`.
- **`auto-route: false` with `dns-hijack` & `dns-mode`**: Setting `auto-route: false` still triggers shared-profile defaults—with `dns.enable: true`, omitting `dns-hijack` still enables `any:53` interception unless you explicitly set `dns-hijack: false`. Whenever `tun.enable: true` and either DNS or TUN DNS interception is disabled, setting `dns-mode: native` or `hijack` returns `InvalidConfig` (set `dns-mode: disabled` if opting out of DNS interception).
- **Network-change watching (`auto-detect-interface`)**: When enabled in all modes (and top-level `interface` is unset), macOS, Windows (event-driven `NotifyRouteChange2` / `NotifyIpInterfaceChange` / `NotifyUnicastIpAddressChange`), and Linux (rtnetlink) watch default-route and network changes, reselect the outbound interface, rebuild the TUN stack, and reconnect DNS upstreams.

### `dns-hijack` Formats

- **Boolean (`true` / `false`)**: `true` intercepts **UDP port 53 only** (not TCP 53).
- **List (e.g. `["any:53", "tcp://1.1.1.1:53"]`)**: Strips any optional `scheme://` prefix and matches **both TCP and UDP**. Accepts `any:<port>` or `IP:port` (bracketed `[::1]:53` for IPv6). ClashRS also automatically appends the TUN subnet DNS host addresses for both IPv4 (e.g. `198.18.0.2:53`) and IPv6 (when `gateway-v6` is set).

!!! note "Unsupported Mihomo TUN Keys"
    `inet4-address` and `inet6-address` are not defined — use `gateway` and `gateway-v6` instead. `endpoint-independent-nat`, `gso`, `udp-timeout`, `include-uid`, `exclude-uid`, `include-package`, and `exclude-package` are also not defined.

## Platform Notes

=== "Windows"

    - Run as **Administrator**.
    - **Wintun** is **embedded automatically** in Windows MSVC (`x86`, `x64`, `ARM64`) TUN builds; non-MSVC Windows builds load `wintun.dll` via `tun-rs`.
    - Default MTU is `65535`. Adapter GUID can be pinned with `dev://ClashRS?guid=<uuid>` (otherwise deterministically derived via UUIDv5 from the adapter name).
    - Full routing installs split `/1` routes (`0.0.0.0/1`, `128.0.0.0/1`, plus `::/1` and `8000::/1` when IPv6 is enabled) and sets **interface metric `0`** on auto-routed TUN adapters so Windows prefers TUN for DNS.
    - Watches network changes via event-driven IP Helper APIs (`NotifyRouteChange2`, `NotifyIpInterfaceChange`, `NotifyUnicastIpAddressChange`) to reselect the outbound interface, rebuild the TUN stack, and reconnect DNS upstreams.
    - With `strict-route: true` and `auto-route: true`, ClashRS installs session-scoped **WFP (Windows Filtering Platform)** filters that:
        - Permit ClashRS and TUN traffic;
        - Block off-TUN **TCP and UDP port 53** whenever **TUN DNS interception is enabled** (`native`, `hijack`, or legacy `dns-hijack`, even for LAN / route-excluded destinations, while keeping loopback DNS reachable);
        - When `gateway-v6` is unset, block off-TUN IPv6 while still permitting loopback (`::1`), link-local, unique-local, explicit IPv6 `route-exclude-address` prefixes, and local protocols (ICMPv6 NDP, DHCPv6, MLD, mDNS).

=== "Linux"

    - Requires root or `CAP_NET_ADMIN`. TUN routing and network-change watching use **rtnetlink directly** (no external `ip` / `iproute2` binary required at runtime).
    - Full routing (`auto-route: true`) uses policy routing with `route-table` (default `2468`) and `so-mark` resolved in order: `tun.so-mark` -> top-level `routing-mark` -> `tun.route-table` (default `2468`).
    - Attempts `IFF_VNET_HDR` TUN offload (TSO/USO) on newly created devices and falls back cleanly if unsupported.
    - **`auto-redirect: true` is rejected with `InvalidConfig` when `tun.enable: true`.**

=== "macOS"

    - Named devices **must start with `utun`** (e.g. `utun1989`).
    - Full routing installs `/1` routes plus `-ifscope <default_iface>` bypass routes to prevent loops, and watches default-route/network changes to reselect the outbound interface, rebuild the TUN stack, and reconnect DNS upstreams.
    - `dns-mode: ""` (Auto) resolves to `disabled` on macOS (system DNS is not automatically rewritten).
    - `gateway-v6` is not automatically derived from `dns.fake-ip-range6` on Apple platforms.

=== "FreeBSD"

    - Uses multiple FIBs (`setfib(2)` + `net.fibs`): FIB 0 routes through TUN while the ClashRS process moves into the bypass FIB (`route-table`). State is saved to a temp state file for crash recovery.

=== "Android, iOS, tvOS & OpenHarmony"

    - **Only `fd://<N>` is supported** (passing a named device fails).
    - Routes are managed by the host VPN service (`VpnService`, `NEPacketTunnelProvider`, or OpenHarmony `VpnConnection.protectProcessNet()`).
    - **iOS, tvOS, and OpenHarmony (`ohos`)** never auto-detect outbound interfaces or watch network changes — the host VPN service / OpenHarmony `VpnConnection.protectProcessNet()` handles loop avoidance.
    - For embedding ClashRS via C ABI and passing `fd://<N>` from mobile VPN extensions, see [FFI & Mobile Integration](../development/ffi-integration.md).

## Examples

=== "Mihomo-Style (Recommended for Desktop)"

    ```yaml
    ipv6: true

    dns:
      enable: true
      ipv6: true
      enhanced-mode: fake-ip
      fake-ip-range: 198.18.0.1/16
      default-nameserver:
        - 223.5.5.5
        - 8.8.8.8
      nameserver:
        - https://1.1.1.1/dns-query

    tun:
      enable: true
      stack: mixed
      auto-route: true
      auto-detect-interface: true
      strict-route: true
      dns-hijack:
        - any:53
      route-exclude-address:
        - 192.168.0.0/16
        - 10.0.0.0/8
    ```

=== "Native Linux Gateway Style"

    ```yaml
    routing-mark: 6666

    tun:
      enable: true
      device-id: "dev://utun1989"
      gateway: 198.18.0.1/24
      auto-route: false # opt out of default auto-route: true to use native route-all/routes alone
      route-all: true
      route-table: 2468
      so-mark: 6666
      dns-hijack:
        - any:53
    ```
