# 常见问题

## 什么是 UDP 全锥形（Full Cone）？ClashRS 支持吗？ { #udp-full-cone }

**全锥形**（Full Cone）说的是 NAT 怎么处理 UDP：

- 应用从同一个本地端口发包时，不管发给谁，对外都是**同一个公网地址和端口**。
- **任何人**只要知道这个地址，就能把包发回来，不限于应用联系过的服务器。

联机游戏、语音和视频通话、P2P 下载靠它让两端直接相连。没有它，这些应用可能仍然能用，但要经过中转服务器，或者提示“NAT 类型严格”。浏览网页、看视频不需要它。

代理要支持全锥形，需要做到两点：把一个应用的所有 UDP 包都从服务器的同一个端口发出去；不管谁发来的包都送回应用，并保留发送方的真实地址。

### 各协议支持情况 { #full-cone-support }

| 出站 | 全锥形 | 说明 |
| --- | --- | --- |
| `direct` | 支持 | 实际结果取决于你自己的路由器和防火墙。 |
| `ss`、`trojan`、`socks5`、`hysteria2`、`tuic`、`shadowquic` | 支持 | |
| `naive` | 支持 | UDP 默认关闭。服务端支持 UDP over TCP v2 时，设置 [`udp: true`](../config/outbounds/naive.md)。 |
| `wireguard` | 支持 | 多数服务器访问外网时还会再做一层 NAT，这时通常只放行应用联系过的地址。 |
| `tailscale` | 支持 | 适用于 tailnet 里的设备和子网路由。 |
| `anytls` | v0.14.1 之后的版本支持 | |
| `vless` | v0.14.1 之后的版本支持 | 默认开启。服务端不支持 XUDP 时，设置 [`packet-encoding: none`](../config/outbounds/vless.md)。 |
| `vmess` | v0.14.1 之后的版本支持 | 默认关闭。服务端支持时，设置 [`packet-encoding: xudp`](../config/outbounds/vmess.md)。 |
| `ssh`、`tor` | 不支持 | 这两种协议不传输 UDP。 |

以上结果适用于通过 SOCKS5 入站或 TUN 接入的应用。HTTP 代理不传输 UDP。节点本身也要开启 UDP：部分出站需要写 [`udp: true`](../config/outbounds/index.md)。

!!! warning "不支持 XUDP 的 VLESS 服务端"
    不认识 XUDP 的旧服务端可能把所有包都发给第一个目标。如果升级后某个 VLESS 节点的 UDP 不通，给它设置 `packet-encoding: none`。

### 为什么测出来仍是别的 NAT 类型？

- **规则把测试流量分到了别处。** 在面板里看测试的 UDP 连接走了哪个出站。
- **应用没有走代理。** 很多应用发 UDP 时不理会系统代理，可以用 [TUN](../config/tun.md) 接管。
- **服务器所在的网络不是全锥形。** 如果服务器在 NAT 后面，或者防火墙会拦截陌生来源，代理无法改变这一点。
- **走 `direct` 时，看的是你自己的网络。** 多数家用路由器只放行应用联系过的地址，系统防火墙也可能拦截其余的包。

### 使用 Fake-IP 时的限制 { #full-cone-fake-ip }

回包里只有 IP 地址，没有域名。为了分清同一台服务器上的两个域名，`vless`、`vmess`、`anytls` 让任意多个 IP 地址共用服务器上的一个端口，但其中只能有一个域名，其余域名各用自己的端口。这一般没有影响，因为应用都是按 IP 地址连接对方的。
