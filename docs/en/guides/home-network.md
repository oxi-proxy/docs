# Reach Your Home Network with Tailscale

Open your NAS, router page, or development machine while you are away, without a public IP address or port forwarding on your router.

ClashRS has a built-in [Tailscale outbound](../config/outbounds/tailscale.md). Traffic to your home goes through Tailscale, and everything else stays direct or uses your existing proxies. Phones usually allow only one active VPN, so this saves you from switching between a proxy client and the Tailscale app.

```text
Phone / PC ── ClashRS ─┬─ home addresses and names ──> Tailscale ──> devices at home
                       └─ everything else ──────────> direct or other proxies
```

!!! warning "Tailscale support is at an early stage"
    ClashRS uses [tailscale-rs](https://github.com/tailscale/tailscale-rs), which is still in development. Its documentation lists subnet routers as unsupported. Reaching a home network through one worked in our tests, but it may not work in every environment. When a direct connection is not possible, traffic goes through Tailscale's relay servers and is slower.

## Find your situation { #choose }

| Your home | What you need | Section |
| --- | --- | --- |
| You only need one or two devices, and they can run Tailscale | Tailscale on those devices | [Case 1](#direct-device) |
| You also need printers, cameras, a router, or other devices that cannot run Tailscale | An always-on device at home as a subnet router | [Case 2](#subnet-router) |
| You run your own DNS server and use names for your devices | A subnet router and your home DNS | [Case 3](#home-dns) |
| You have two or more places, such as your home and your parents' home | A subnet router in each place | [Case 4](#multiple-sites) |
| You already use ClashRS with other proxies | The home rules added to your configuration | [Case 5](#with-proxies) |

This guide uses the example values below. Replace them with your own:

| Example value | Meaning | Where to find it |
| --- | --- | --- |
| `192.168.50.0/24` | Your home subnet | The LAN settings of your router. If your computer has the address `192.168.50.23` and the mask `255.255.255.0`, the subnet is `192.168.50.0/24` |
| `192.168.50.2` | Your home DNS server | The DNS address in your router's DHCP settings |
| `home.arpa` | Your home domain | The domain suffix you set in your home DNS server |
| `tskey-auth-REPLACE_ME` | A Tailscale auth key | Created in the [next section](#auth-key) |

## Preparation { #prepare }

### Create an auth key { #auth-key }

Generate an **auth key** on the [Keys page](https://login.tailscale.com/admin/settings/keys) of the Tailscale admin console:

- Turn on **Reusable**. The configuration below registers again on every start, and a one-time key works only once.
- You can leave **Ephemeral** off. The configuration below already registers a temporary device.
- If your Tailscale network uses device approval, also turn on **Pre-approved**. Otherwise you have to approve the device in the console after every start.
- A key lasts 90 days at most. Replace it when it expires.

!!! danger "Treat the auth key like a password"
    Anyone who has the key can add their own device to your Tailscale network. Do not post a configuration with your real key in a chat, a forum, or a public repository, and check logs and screenshots before you share them. If a key leaks, revoke it on the same page right away.

### Set up a subnet router (cases 2 to 4) { #set-up-subnet-router }

A subnet router is an always-on device at home that runs Tailscale, such as a small Linux box. It passes traffic on to the other devices in the same subnet. On Linux:

```bash
echo 'net.ipv4.ip_forward = 1' | sudo tee /etc/sysctl.d/99-tailscale.conf
sudo sysctl -p /etc/sysctl.d/99-tailscale.conf
sudo tailscale up --advertise-routes=192.168.50.0/24
```

If the device already uses Tailscale, replace the last line with `sudo tailscale set --advertise-routes=192.168.50.0/24`, which keeps its other settings.

Then find the device on the **Machines** page of the admin console, open **Edit route settings**, and select the subnet. The route does not work until you approve it there. For other systems, see the [Tailscale documentation](https://tailscale.com/kb/1019/subnets).

## Full example { #full-example }

This configuration is for a home with a subnet router and its own DNS server. All other traffic is direct. The other cases add to it or remove from it.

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

## What each setting does { #explained }

### General settings { #explained-general }

| Setting | What it does |
| --- | --- |
| `mixed-port: 7890` | Serves an HTTP and SOCKS5 proxy on local port 7890. |
| `bind-address: 127.0.0.1` | Lets only this device use the port, so other people on the same Wi-Fi cannot enter your home network through it. |
| `mode: rule` | Sends traffic according to `rules`. **Rule mode is required**: the direct and global modes skip the rules. |
| `log-level: info` | Logs which rule each connection matched, which helps with troubleshooting. |

### `proxies`: connect to Tailscale { #explained-proxies }

| Setting | What it does |
| --- | --- |
| `name: home` | The name of the proxy. You can choose another one, but `rules` and `nameserver-policy` refer to it, so change it there too. |
| `type: tailscale` | Makes ClashRS join your Tailscale network as a device of its own. The Tailscale app is not needed on this device. |
| `auth-key` | The key used to join the network. |
| `hostname` | The device name shown in the Tailscale admin console. |
| `ephemeral: true` | Registers a temporary device that disappears from the console some time after it goes offline. Several devices can share this configuration, but the Tailscale IP address may change on each start. |

To keep a fixed identity, replace `ephemeral` with `state-dir: tailscale-state`, which stores the identity in that directory. **Each device then needs its own directory.** Do not sync it through cloud storage, or several devices will compete for the same identity. Use an auth key with **Ephemeral** off as well, or the device is still removed when it goes offline.

### `dns`: resolve home names { #explained-dns }

| Setting | What it does |
| --- | --- |
| `enable: true` | Uses the DNS resolver built into ClashRS. |
| `enhanced-mode: fake-ip` | Gives each name a virtual IP address and turns it back into the name when a connection arrives, so domain rules also match in TUN or VPN mode. `*.ts.net` names need this, because the Tailscale outbound looks them up by name. |
| `nameserver` | Public DNS servers for ordinary names. Use the ones you prefer. |
| `default-nameserver` | Resolves the names of the DNS servers themselves. Only IP addresses are allowed. |
| `nameserver-policy` | Chooses a DNS server for certain names. `"+.home.arpa"` covers `home.arpa` and all its subdomains. `192.168.50.2#home` asks your home DNS server **and sends the query itself through the `home` proxy**. Without `#home`, the server cannot be reached from outside. |

### `rules`: choose what goes home { #explained-rules }

Rules are checked from top to bottom and the first match wins, so keep the home rules at the top.

| Rule | What it matches |
| --- | --- |
| `DOMAIN-SUFFIX,home.arpa,home` | Your home names, such as `nas.home.arpa`. |
| `DOMAIN-SUFFIX,ts.net,home` | Tailscale MagicDNS names, such as `nas.your-tailnet.ts.net`. |
| `IP-CIDR,192.168.50.0/24,home,no-resolve` | Home devices opened by IP address. |
| `IP-CIDR,100.64.0.0/10,home,no-resolve` | IPv4 addresses of devices that run Tailscale. Every Tailscale network uses this range, so leave it as it is. |
| `IP-CIDR6,fd7a:115c:a1e0::/48,home,no-resolve` | The same for IPv6. Leave it as it is. It is optional if you only use IPv4, so the examples below leave it out. In TUN mode it also needs a top-level `ipv6: true`. |
| `MATCH,DIRECT` | Everything else is direct. |

With `no-resolve`, a rule only checks destinations that are already IP addresses. ClashRS does not resolve every name just to test the rule, which avoids extra DNS queries.

## Adjust it to your network { #scenarios }

### Case 1: the device itself runs Tailscale { #direct-device }

This is the simplest case. You need neither a subnet router nor a home DNS server. Remove `nameserver-policy` from the full example and keep three rules:

```yaml
rules:
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - MATCH,DIRECT
```

Open the device by its full name, `nas.your-tailnet.ts.net`, or by its `100.x.x.x` address. The Tailscale admin console shows both. A short name such as `nas` does not match these rules.

### Case 2: reach the whole network through a subnet router { #subnet-router }

[Set up the subnet router](#set-up-subnet-router) first, then add your home subnet:

```yaml
rules:
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - MATCH,DIRECT
```

If you have no home DNS server, remove `nameserver-policy` here too and use IP addresses such as `192.168.50.10`.

To use names instead, list your devices under a top-level `hosts` and add `DOMAIN-SUFFIX,home.arpa,home` at the top of `rules`:

```yaml
hosts:
  nas.home.arpa: 192.168.50.10
  printer.home.arpa: 192.168.50.11
```

!!! note "Version requirement"
    The Tailscale outbound uses the addresses in `hosts` from v0.12.2 on. Older versions report that the name has no record.

### Case 3: you have a home DNS server { #home-dns }

If AdGuard Home, Pi-hole, dnsmasq, or your router gives names to your devices, use the [full example](#full-example) as it is. The DNS server must be inside a subnet that the subnet router advertises, or queries cannot reach it.

If the DNS server runs Tailscale itself, you can also use its `100.x.x.x` address, for example `"+.home.arpa": "100.100.10.2#home"`.

### Case 4: you have several places { #multiple-sites }

Put a subnet router in each place and advertise the subnet of that place. ClashRS still needs only one `home` proxy, because Tailscale picks the subnet router by destination IP address. In the rules from case 2, write one subnet rule for each place:

```yaml
rules:
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve   # Your home
  - IP-CIDR,192.168.60.0/24,home,no-resolve   # Your parents' home
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  - MATCH,DIRECT
```

The subnets must not overlap. If both places use `192.168.1.0/24`, change one of them first.

### Case 5: use it with your existing proxies { #with-proxies }

Add the `home` proxy to the `proxies` in your configuration. Then put the home rules at the top of `rules`, before the rules you already have:

```yaml
rules:
  - DOMAIN-SUFFIX,home.arpa,home
  - DOMAIN-SUFFIX,ts.net,home
  - IP-CIDR,192.168.50.0/24,home,no-resolve
  - IP-CIDR,100.64.0.0/10,home,no-resolve
  # Your existing rules follow
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOIP,CN,DIRECT
  - MATCH,PROXY
```

Also check these parts of your existing configuration:

- **Rules for private addresses**: many configurations have `IP-CIDR,192.168.0.0/16,DIRECT` or `GEOIP,PRIVATE,DIRECT`. The home rules must come before them, or they never match.
- **DNS**: if you use home names, add `nameserver-policy` (or `hosts`) to your configuration too. With TUN, `enhanced-mode` must be `fake-ip`, and `fake-ip-filter` must not contain `*.ts.net`.
- **Subnets excluded from TUN**: if `tun.route-exclude-address` has a range that covers your home subnet, such as `192.168.0.0/16`, the traffic never enters ClashRS and no rule can match it. Remove the range, or use ranges that leave out your home subnet.
- **Tailscale's own traffic**: with TUN, Tailscale's connections to its servers also go through your rules, and `MATCH,PROXY` may send them to a proxy. To keep them direct, add `DOMAIN-SUFFIX,tailscale.com,DIRECT` before `MATCH`. Devices connect to each other over UDP, so a proxy without UDP support makes them fall back to the slower relays.

### Use your own Headscale server { #headscale }

Add the address of your control server to the `home` proxy, and use a key generated by Headscale as `auth-key`:

```yaml
    control-url: "https://headscale.example.com"
```

The domain and IP address in `control-url` must not match a rule that uses `home`. Otherwise ClashRS would need Headscale to reach Headscale, and it never connects.

If MagicDNS on your Headscale server does not use the `ts.net` suffix, use `100.x.x.x` addresses or your home DNS server instead.

## Use it on different devices { #clients }

| Device | How to use it |
| --- | --- |
| Phone or tablet | Import the configuration into a client that uses the ClashRS core, and switch the client to **rule mode**. The mode chosen in the client may override `mode` in the file. The core in the client must include Tailscale support, as in [ChocLite](https://apps.apple.com/app/id6467517938) on iOS. Without it, the import fails. tailscale-rs officially supports only desktop systems for now, so reconnect if it stops working after the phone changes networks. |
| Computer, only some apps need your home | Run `clash-rs -c config.yaml` and set the browser or system proxy to `127.0.0.1:7890`. |
| Computer, every app needs your home | Turn on [TUN](../config/tun.md), so programs that ignore the system proxy also work, such as SSH and file sharing. This needs administrator rights. |

To turn on TUN on a computer, add:

```yaml
tun:
  enable: true
  auto-route: true
  dns-hijack:
    - any:53
```

!!! note "Set the DNS server yourself on macOS"
    ClashRS does not change the system DNS on macOS. If it is the LAN address of your router, queries do not pass through TUN, and neither home names nor `*.ts.net` names resolve. Change the system DNS to a public address such as `1.1.1.1`. Queries then enter TUN and ClashRS answers them.

## Use it on different networks { #networks }

- **Mobile data**: nothing else to set up.
- **Wi-Fi at work, in a hotel, or in a café**: if it uses the same subnet as your home, such as `192.168.1.0/24`, an address in that subnet may lead to a local device instead of your home. `192.168.0.0/24` and `192.168.1.0/24` conflict most often, so a less common subnet at home is a good idea. Until you change it, use `100.x.x.x` addresses or `*.ts.net` names, which are not affected.
- **At home**: the configuration works unchanged. Traffic that matches the home rules may take a detour through Tailscale. If that is too slow, turn ClashRS off while you are at home.

## Check the connection { #verify }

The Tailscale outbound **starts on demand**. ClashRS does not log in when it starts, but when the first connection matches `home`. A status of `idle` or "Not Started" right after launch is normal.

1. Open an address at home in your browser, such as `http://192.168.50.10`. The first connection may fail. Wait a few seconds and try again.
2. Check the log for `matched ... to target home[...]`.
3. Check the status of `home` in your client or dashboard. If `external-controller` is set, you can also use the [REST API](../reference/api.md):

    ```bash
    curl -H "Authorization: Bearer YOUR_SECRET" http://127.0.0.1:9090/proxies/home
    ```

The first request only starts the status check and may return `connecting`. Send it again after a few seconds.

| `status.state` | Meaning | What to do |
| --- | --- | --- |
| `idle` | No traffic has used `home` yet | Check that rule mode is on and that the subnet and domain in the rules are correct |
| `starting` / `connecting` | Connecting to Tailscale | Wait a few seconds. If it does not change, your current network may be blocking the Tailscale control server |
| `needs-login` | The login failed | The key expired, was revoked, or was a one-time key that is already used. Create a new one |
| `running` | Connected | If pages still do not open, see the next section |
| `error` | The start failed or the control server returned an error | Check the log |

## Troubleshooting { #troubleshooting }

**The status is `running`, but `192.168.50.x` does not open**
:   Check that the subnet router is online, that the subnet is approved in the admin console, and that your Tailscale access controls (ACLs) allow the connection. Try the subnet router's own `100.x.x.x` address: if it works and other devices do not, the problem is in the subnet route.

**IP addresses work, but names do not**
:   Check the domain suffix in `nameserver-policy`, the `#home` at the end, and whether the DNS server is inside a subnet that the subnet router advertises.

**The log has no `matched` lines**
:   Check that the client is in rule mode, that `log-level` is `info` (`warning` hides these lines), and that the app really uses the `127.0.0.1:7890` proxy or TUN.

**It worked for a while and then stopped**
:   The auth key has probably expired. Create a new one and replace `auth-key`.

**The admin console shows many devices with the same name**
:   `ephemeral: true` registers a new device on every start. Old ones are removed some time after they go offline.
