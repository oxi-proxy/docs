# WireGuard Outbound (`type: wireguard`)

Userspace WireGuard client implemented with BoringTun.

- **Feature**: `wireguard` (enabled in `standard` / default builds).
- **`connect-via` / `dialer-proxy`**: Supported — dials the WireGuard endpoint's UDP tunnel through the configured upstream connector (remains `ConnectorType::None`, so it cannot be dialed as a later hop inside a `relay` group).

## Fields

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | `dialer-proxy` | Common | Yes (except `connect-via`) | — | Peer endpoint hostname/IP, UDP port, and optional upstream connector for the WireGuard UDP tunnel. |
| `private-key` | — | `string` | Yes | — | 32-byte Base64 WireGuard client private key (validated at config load without echoing secret keys in errors). |
| `public-key` | — | `string` | Yes | — | 32-byte Base64 peer public key (validated at config load). |
| `pre-shared-key` | `preshared-key` | `string` | No | `None` | Optional 32-byte Base64 pre-shared key (validated at config load without echoing secret keys in errors). |
| `ip` | — | IPv4 or IPv4 CIDR | Yes | — | Local tunnel IPv4 CIDR (e.g. `10.0.0.2/32`) or bare IPv4 (`10.0.0.2`); address family is validated at load. |
| `ipv6` | — | IPv6 or IPv6 CIDR | No | `None` | Local tunnel IPv6 CIDR (e.g. `fd00::2/128`) or bare IPv6 (`fd00::2`); address family is validated at load. |
| `mtu` | — | `u16` | No | `1420` | WireGuard tunnel MTU. |
| `udp` | — | `bool` | No | `false` | Enable UDP relay over the tunnel. |
| `remote-dns-resolve` | — | `bool` | No | `false` | Resolve destination domains through `dns` servers over the tunnel. |
| `dns` | — | `list[IP]` | No | `None` | DNS server IPs (port 53) used when `remote-dns-resolve: true`. |
| `allowed-ips` | — | `list[CIDR]` | No | `[]` | Allowed peer CIDRs. |
| `reserved-bits` | `reserved` | `list[u8]` \| `string` | No | `[0, 0, 0]` | WireGuard reserved field: exactly 3 bytes, as a list or Base64. |

## Example

```yaml
proxies:
  - name: wg-peer
    type: wireguard
    server: wg.example.com
    port: 51820
    ip: 10.66.66.2/32
    ipv6: fd42:42:42::2/128
    private-key: "BASE64_PRIVATE_KEY"
    public-key: "BASE64_PEER_PUBLIC_KEY"
    mtu: 1280
    udp: true
    remote-dns-resolve: true
    dns:
      - 1.1.1.1
    reserved-bits: [0, 0, 0]
```
