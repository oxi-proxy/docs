# 用 Tailscale 访问家里内网

人在外面，也能直接打开家里的 NAS、路由器后台或开发机，不需要公网 IP，也不用在路由器上做端口映射。

ClashRS 内置 [Tailscale 出站](../config/outbounds/tailscale.md)：访问家里的流量走 Tailscale，其余流量照常直连或走你原来的代理。手机上通常只能同时开一个 VPN，用这种方式就不必在代理客户端和 Tailscale 之间来回切换。

```text
手机 / 电脑 ── ClashRS ─┬─ 家里的地址和域名 ──> Tailscale ──> 家里的设备
                       └─ 其他流量 ──────────> 直连或其他代理
```

!!! warning "Tailscale 支持仍处于早期阶段"
    ClashRS 使用的 [tailscale-rs](https://github.com/tailscale/tailscale-rs) 还在开发中。它的文档仍把子网路由列为不支持；我们实测通过子网路由访问内网可用，但不保证所有环境都正常。直连打不通时会经 Tailscale 的中继服务器转发，速度会慢一些。

## 先看你属于哪种情况 { #choose }

| 家里的环境 | 需要什么 | 看哪一节 |
| --- | --- | --- |
| 只访问一两台设备，而且它们都能装 Tailscale | 在这些设备上装 Tailscale | [情况一](#direct-device) |
| 还要访问打印机、摄像头、路由器等装不了 Tailscale 的设备 | 家里一台常开的设备做子网路由器 | [情况二](#subnet-router) |
| 家里有自己的 DNS，平时用域名访问设备 | 子网路由器 + 内网 DNS | [情况三](#home-dns) |
| 有两个以上的地点，比如自己家和父母家 | 每个地点一台子网路由器 | [情况四](#multiple-sites) |
| 已经在用 ClashRS 代理上网 | 把家里的规则加到现有配置 | [情况五](#with-proxies) |

下文统一用这些示例值，请换成你自己的：

| 示例值 | 含义 | 在哪里查 |
| --- | --- | --- |
| `192.168.50.0/24` | 家里的网段 | 路由器后台的 LAN 设置。电脑 IP 是 `192.168.50.23`、子网掩码是 `255.255.255.0`，网段就是 `192.168.50.0/24` |
| `192.168.50.2` | 家里的 DNS 服务器 | 路由器 DHCP 设置里的 DNS 地址 |
| `home.arpa` | 家里的内网域名 | 你在内网 DNS 里设置的域名后缀 |
| `tskey-auth-REPLACE_ME` | Tailscale 授权密钥 | [下一节](#auth-key)创建 |

## 准备工作 { #prepare }

### 创建授权密钥 { #auth-key }

在 Tailscale 管理后台的 [Keys 页面](https://login.tailscale.com/admin/settings/keys)生成一个 **auth key**：

- 打开 **Reusable**（可重复使用）。下面的配置每次启动都会重新注册，一次性密钥只能用一次。
- **Ephemeral**（临时）可以不开，下面的配置已经指定注册为临时设备。
- 如果你的 Tailscale 网络开启了设备审批（Device Approval），还要打开 **Pre-approved**，否则每次启动都要到后台批准。
- 有效期最长 90 天，到期后要换新密钥。

!!! danger "授权密钥等同于密码"
    拿到密钥的人可以把自己的设备加入你的 Tailscale 网络。不要把填了真实密钥的配置发到群里、论坛或公开仓库；分享日志和截图前也请检查一遍。一旦泄露，立即在同一页面撤销。

### 设置子网路由器（情况二至四需要） { #set-up-subnet-router }

子网路由器是家里一台装了 Tailscale 的常开设备，比如 Linux 小主机，由它把流量转给同一网段的其他设备。以 Linux 为例：

```bash
echo 'net.ipv4.ip_forward = 1' | sudo tee /etc/sysctl.d/99-tailscale.conf
sudo sysctl -p /etc/sysctl.d/99-tailscale.conf
sudo tailscale up --advertise-routes=192.168.50.0/24
```

如果这台设备已经在用 Tailscale，把最后一行换成 `sudo tailscale set --advertise-routes=192.168.50.0/24`，这样不会影响原有设置。

然后在管理后台的 **Machines** 页面找到这台设备，在 **Edit route settings** 里勾选这个网段。只运行命令、不在后台批准，路由不会生效。其他系统见 [Tailscale 官方文档](https://tailscale.com/kb/1019/subnets)。

## 完整示例 { #full-example }

这份配置适用于「子网路由器 + 内网 DNS」，其余流量直连。其他情况都可以在它的基础上增减。

```yaml title="config.yaml"
mixed-port: 7890
bind-address: 127.0.0.1
mode: rule
log-level: info

dns:
  enable: true
  enhanced-mode: fake-ip
  default-nameserver: [1.1.1.1, 8.8.8.8]
  nameserver: [1.1.1.1, 8.8.8.8]
  nameserver-policy:
    "+.home.arpa": "192.168.50.2#home"

proxies:
  - name: home
    type: tailscale
    auth-key: "tskey-auth-REPLACE_ME"
    hostname: clash-rs
    ephemeral: true

rules:
  - DOMAIN-SUFFIX,home.arpa,home
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - IP-CIDR6,fd7a:115c:a1e0::/48,home,no-resolve
  - MATCH,DIRECT
```

## 每一项是做什么的 { #explained }

### 基础设置 { #explained-general }

| 配置 | 作用 |
| --- | --- |
| `mixed-port: 7890` | 在本机 7890 端口提供 HTTP 和 SOCKS5 代理。 |
| `bind-address: 127.0.0.1` | 只允许本机使用这个端口，避免同一 Wi-Fi 下的其他人借它进入你家内网。 |
| `mode: rule` | 按 `rules` 决定流量去向。**必须是规则模式**：「直连」和「全局」模式都会跳过规则。 |
| `log-level: info` | 日志会记录每个连接命中了哪条规则，方便排查。 |

### `proxies`：连接 Tailscale { #explained-proxies }

| 配置 | 作用 |
| --- | --- |
| `name: home` | 节点名，可以自己取。`rules` 和 `nameserver-policy` 里的 `home` 指的就是它，改名时要一起改。 |
| `type: tailscale` | 让 ClashRS 自己作为一台设备加入你的 Tailscale 网络，本机不需要安装 Tailscale 客户端。 |
| `auth-key` | 加入网络时使用的授权密钥。 |
| `hostname` | 这台设备在 Tailscale 后台显示的名字。 |
| `ephemeral: true` | 注册为临时设备，离线一段时间后自动从后台消失。多台设备可以共用这份配置，代价是每次启动的 Tailscale IP 可能不同。 |

想让设备保持固定身份，可以去掉 `ephemeral`，改用 `state-dir: tailscale-state`，身份会保存在这个目录里。此时**每台设备要有自己的目录**，不要通过网盘同步，否则多台设备会抢用同一个身份。授权密钥也要用没有开启 **Ephemeral** 的，否则设备离线后仍会被移除。

### `dns`：解析内网域名 { #explained-dns }

| 配置 | 作用 |
| --- | --- |
| `enable: true` | 使用 ClashRS 内置的 DNS。 |
| `enhanced-mode: fake-ip` | 先给域名分配一个虚拟 IP，连接时再还原成域名，这样 TUN / VPN 模式下域名规则也能命中。`*.ts.net` 需要它，因为这些名字由 Tailscale 出站按域名查找。 |
| `nameserver` | 解析普通域名的公共 DNS，可以换成你常用的。 |
| `default-nameserver` | 用来解析 DNS 服务器自身域名的地址，只能填 IP。 |
| `nameserver-policy` | 指定某些域名用哪个 DNS。`"+.home.arpa"` 表示 `home.arpa` 及其所有子域名；`192.168.50.2#home` 表示向家里的 DNS 查询，**并且查询本身也走 `home` 节点**。少了 `#home`，在外面就连不到这台 DNS。 |

### `rules`：决定哪些流量回家 { #explained-rules }

规则从上往下匹配，命中第一条就停止，所以家里的规则要放在最前面。

| 规则 | 匹配什么 |
| --- | --- |
| `DOMAIN-SUFFIX,home.arpa,home` | 你的内网域名，例如 `nas.home.arpa`。 |
| `DOMAIN-SUFFIX,ts.net,home` | Tailscale 的 MagicDNS 域名，例如 `nas.your-tailnet.ts.net`。 |
| `IP-CIDR,192.168.50.0/24,home,no-resolve` | 直接用 IP 访问家里设备。 |
| `IP-CIDR,100.64.0.0/10,home,no-resolve` | 装了 Tailscale 的设备的 IPv4 地址，所有 Tailscale 网络都用这个范围，不用改。 |
| `IP-CIDR6,fd7a:115c:a1e0::/48,home,no-resolve` | 同上，IPv6 地址，也不用改。只用 IPv4 时可以省略，下文的例子就没有写；在 TUN 模式下使用还需要顶层设置 `ipv6: true`。 |
| `MATCH,DIRECT` | 其余流量全部直连。 |

`no-resolve` 表示这条规则只看本来就是 IP 的目标，不为了匹配它去解析每个域名，可以省掉多余的 DNS 查询。

## 按你的环境调整 { #scenarios }

### 情况一：目标设备自己装了 Tailscale { #direct-device }

这是最简单的情况，不需要子网路由器，也不需要内网 DNS。从完整示例中删掉 `nameserver-policy`，规则只留三条：

```yaml
rules:
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - MATCH,DIRECT
```

用设备的完整名称 `nas.your-tailnet.ts.net` 或 `100.x.x.x` 地址访问，两者都能在 Tailscale 后台查到。只写 `nas` 这样的短名字不会命中上面的规则。

### 情况二：通过子网路由器访问整个内网 { #subnet-router }

先[设置子网路由器](#set-up-subnet-router)，再加上家里的网段：

```yaml
rules:
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - MATCH,DIRECT
```

没有内网 DNS 时，同样删掉 `nameserver-policy`，直接用 `192.168.50.10` 这样的 IP 访问。

不想记 IP，可以在配置顶层用 `hosts` 给设备起名字，并在 `rules` 最前面加上 `DOMAIN-SUFFIX,home.arpa,home`：

```yaml
hosts:
  nas.home.arpa: 192.168.50.10
  printer.home.arpa: 192.168.50.11
```

!!! note "版本要求"
    Tailscale 出站从 v0.12.2 起才会使用 `hosts` 里的地址，旧版本会提示找不到域名。

### 情况三：家里有自己的 DNS { #home-dns }

如果你用 AdGuard Home、Pi-hole、dnsmasq 或路由器给设备设置了域名，直接用上面的[完整示例](#full-example)。DNS 服务器要在子网路由器通告的网段内，否则查询到不了它。

DNS 服务器自己装了 Tailscale 时，也可以填它的 `100.x.x.x` 地址，例如 `"+.home.arpa": "100.100.10.2#home"`。

### 情况四：有多个地点 { #multiple-sites }

每个地点各放一台子网路由器，通告各自的网段。ClashRS 里仍然只需要一个 `home` 节点，Tailscale 会按目标 IP 选择对应的子网路由器。在情况二的规则里，为每个地点各写一条网段规则：

```yaml
rules:
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve   # 自己家
  - IP-CIDR,192.168.60.0/24,home,no-resolve   # 父母家
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - MATCH,DIRECT
```

各地点的网段不能重叠。如果两边都是 `192.168.1.0/24`，需要先改掉其中一边。

### 情况五：和现有代理一起用 { #with-proxies }

在现有配置的 `proxies` 里加上 `home` 节点，再把家里的规则放到 `rules` 最前面，原来的规则接在后面：

```yaml
rules:
  - DOMAIN-SUFFIX,home.arpa,home
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  # 以下是你原来的规则
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOIP,CN,DIRECT
  - MATCH,PROXY
```

还要检查现有配置里的这几处：

- **局域网直连规则**：很多配置带有 `IP-CIDR,192.168.0.0/16,DIRECT` 或 `GEOIP,PRIVATE,DIRECT`。家里的规则必须排在它们前面，否则永远轮不到。
- **DNS**：使用内网域名时，把 `nameserver-policy`（或 `hosts`）也合并到现有配置里。使用 TUN 时，`enhanced-mode` 要设为 `fake-ip`，并且 `fake-ip-filter` 不能包含 `*.ts.net`。
- **TUN 排除网段**：如果 `tun.route-exclude-address` 包含 `192.168.0.0/16` 这类覆盖家里网段的范围，流量根本不会进入 ClashRS，规则写得再对也没用。请把它去掉，或改成不包含家里网段的范围。
- **Tailscale 自身的流量**：使用 TUN 时，Tailscale 连接服务器的流量也会经过你的规则，可能被 `MATCH,PROXY` 送进代理。想让它直连，在 `MATCH` 前加上 `DOMAIN-SUFFIX,tailscale.com,DIRECT`。设备之间的直连使用 UDP，代理节点不支持 UDP 时会退回较慢的中继。

### 使用自建的 Headscale { #headscale }

在 `home` 节点里加上控制服务器地址，`auth-key` 换成 Headscale 生成的密钥：

```yaml
    control-url: "https://headscale.example.com"
```

`control-url` 的域名和 IP 不能命中走 `home` 的规则，否则连接 Headscale 本身就要先连上 Headscale，永远连不通。

如果 Headscale 的 MagicDNS 不使用 `ts.net` 后缀，请改用 `100.x.x.x` 地址或内网 DNS。

## 在不同设备上使用 { #clients }

| 设备 | 怎么用 |
| --- | --- |
| 手机、平板 | 把配置导入使用 ClashRS 内核的客户端，并把客户端切到**规则模式**。客户端里选的模式可能会覆盖配置文件中的 `mode`。客户端的内核需要包含 Tailscale 支持，例如 iOS 上的 [ChocLite](https://apps.apple.com/app/id6467517938)；不包含时导入会报错。tailscale-rs 官方目前只支持桌面系统，手机上切换网络后如果连不上，重连一次。 |
| 电脑，只有部分应用要访问家里 | 运行 `clash-rs -c config.yaml`，再把浏览器或系统代理设为 `127.0.0.1:7890`。 |
| 电脑，所有应用都要能访问 | 启用 [TUN](../config/tun.md)，SSH、文件共享等不读取系统代理的程序也能用。需要管理员权限。 |

电脑上启用 TUN 时，在配置里加上：

```yaml
tun:
  enable: true
  auto-route: true
  dns-hijack:
    - any:53
```

!!! note "macOS 需要手动设置 DNS"
    ClashRS 在 macOS 上不会修改系统 DNS。如果系统 DNS 是路由器的局域网地址，查询不会经过 TUN，内网域名和 `*.ts.net` 都解析不了。请把系统 DNS 改成一个公网地址，例如 `1.1.1.1`，查询就会进入 TUN 并由 ClashRS 处理。

## 在不同网络下使用 { #networks }

- **蜂窝网络**：不需要额外设置。
- **公司、酒店或咖啡馆的 Wi-Fi**：如果它的网段和你家相同（例如都是 `192.168.1.0/24`），访问这个网段时可能连到当地的设备，而不是家里。`192.168.0.0/24` 和 `192.168.1.0/24` 最容易冲突，建议家里换一个不常见的网段；暂时换不了，就用不受影响的 `100.x.x.x` 地址或 `*.ts.net` 域名。
- **在家里**：配置不用改。命中规则的流量可能会从 Tailscale 绕一圈；觉得慢，在家时可以关掉 ClashRS。

## 检查是否连通 { #verify }

Tailscale 出站是**按需启动**的：ClashRS 启动时不会登录，等第一个命中 `home` 的连接出现才开始。所以刚启动时显示「未启动」（`idle` / Not Started）是正常的。

1. 在浏览器打开家里的一个地址，例如 `http://192.168.50.10`。第一次连接可能失败，等几秒再试。
2. 查看日志，应该能看到 `matched ... to target home[...]`。
3. 在客户端或面板里查看 `home` 节点的状态。配置了 `external-controller` 的话，也可以用 [REST API](../reference/api.md) 查询：

    ```bash
    curl -H "Authorization: Bearer YOUR_SECRET" http://127.0.0.1:9090/proxies/home
    ```

第一次查询只会触发状态检查，可能返回 `connecting`，过几秒再查一次。

| `status.state` | 含义 | 怎么办 |
| --- | --- | --- |
| `idle` | 还没有流量走 `home` | 检查是不是规则模式，以及规则里的网段、域名是否正确 |
| `starting` / `connecting` | 正在连接 Tailscale | 等几秒；一直不变，说明当前网络可能连不上 Tailscale 控制服务器 |
| `needs-login` | 没有登录成功 | 密钥过期、被撤销，或一次性密钥已经用过，换一个新的 |
| `running` | 已连接 | 仍打不开网页，看下面的常见问题 |
| `error` | 启动失败或控制服务器报错 | 查看日志 |

## 常见问题 { #troubleshooting }

**状态是 `running`，但 `192.168.50.x` 打不开**
:   确认子网路由器在线、后台已批准这个网段，并且 Tailscale 的访问控制（ACL）允许访问。可以先试子网路由器自己的 `100.x.x.x` 地址：它能通而其他设备不通，问题就在子网路由这一步。

**用 IP 能访问，用域名不行**
:   检查 `nameserver-policy` 的域名后缀是否正确、末尾有没有 `#home`，以及 DNS 服务器是否在子网路由器通告的网段内。

**日志里没有 `matched`**
:   依次检查：客户端是不是规则模式；`log-level` 是不是 `info`，设为 `warning` 时不会显示；应用有没有真正使用 `127.0.0.1:7890` 代理或 TUN。

**用了一段时间后突然连不上**
:   多半是授权密钥过期了，生成新的并替换 `auth-key`。

**后台出现很多同名设备**
:   `ephemeral: true` 每次启动都会注册一个新设备，旧的离线一段时间后会自动移除。
