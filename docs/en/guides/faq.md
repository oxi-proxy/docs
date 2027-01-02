# Frequently Asked Questions

## What is full cone UDP, and does ClashRS support it? { #udp-full-cone }

**Full cone** describes how a NAT treats UDP:

- An app that sends from one local port keeps **one public address and port**, whatever it sends to.
- **Anyone** who knows that address can send packets back, not only the servers the app has contacted.

Games, voice and video calls, and P2P downloads use this to connect two players or peers directly. Without it they may still work, but through a relay server or with a "strict NAT" warning. Browsing and streaming do not need it.

A proxy has to do two things for this: send all of an app's UDP packets from one port on the server, and pass back packets from any sender with the sender's real address.

### Supported protocols { #full-cone-support }

| Outbound | Full cone | Notes |
| --- | --- | --- |
| `direct` | Yes | The result depends on your own router and firewall. |
| `ss`, `trojan`, `socks5`, `hysteria2`, `tuic`, `shadowquic` | Yes | |
| `naive` | Yes | UDP is off by default. Set [`udp: true`](../config/outbounds/naive.md) if the server supports UDP over TCP v2. |
| `wireguard` | Yes | A server that forwards to the internet through its own NAT, as most do, usually only lets in the addresses that the app has contacted. |
| `tailscale` | Yes | For devices and subnet routes in your tailnet. |
| `anytls` | After v0.14.1 | |
| `vless` | After v0.14.1 | On by default. Set [`packet-encoding: none`](../config/outbounds/vless.md) if the server does not support XUDP. |
| `vmess` | After v0.14.1 | Off by default. Set [`packet-encoding: xudp`](../config/outbounds/vmess.md) if the server supports it. |
| `ssh`, `tor` | No | These do not carry UDP. |

These results are for apps that use the SOCKS5 inbound or TUN. An HTTP proxy does not carry UDP. UDP must also be on for the node: some outbounds need [`udp: true`](../config/outbounds/index.md).

!!! warning "VLESS servers without XUDP"
    An old server that does not know XUDP may send every packet to the first destination. If UDP stops working on a VLESS node after an upgrade, set `packet-encoding: none` on it.

### Why does a NAT test still show another type?

- **The rules sent the test elsewhere.** Check in the dashboard which outbound the test's UDP connections use.
- **The app bypasses the proxy.** Many apps ignore the system proxy for UDP. Use [TUN](../config/tun.md) to capture them.
- **The server's network is not full cone.** If the server is behind a NAT or a firewall that blocks unknown senders, the proxy cannot change that.
- **With `direct`, it is your own network.** Most home routers only let in the addresses that the app has contacted, and a system firewall may block the rest.

### Limit with Fake-IP { #full-cone-fake-ip }

Replies carry an IP address, not a domain name. To tell apart two domains on one server, `vless`, `vmess`, and `anytls` share a server port among any number of IP addresses, but only one domain. Further domains each get a port of their own. This rarely matters, because apps connect to peers by IP address.
