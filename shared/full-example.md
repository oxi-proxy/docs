```yaml
# General
mixed-port: 7890
allow-lan: false
# disable-keep-alive: false # default false on desktop/server, true on Android & iOS
bind-address: 127.0.0.1
mode: rule
log-level: info
ipv6: true
unified-delay: true

# External controller & Web Dashboard
external-controller: 127.0.0.1:9090
secret: "replace-with-a-strong-secret"
external-ui: ui

# GeoData (optional; auto-defaulted in --compatibility mode)
mmdb: Country.mmdb
geosite: geosite.dat

# Persistent caches
profile:
  store-selected: true
  store-fake-ip: false
  store-smart-stats: true

# Static hosts (active when dns.use-hosts is true; accepts an IP, a list, or another domain)
hosts:
  router.lan: 192.168.1.1
  app.internal:
    - 192.0.2.10
    - 2001:db8::10

# Built-in anti-spoofing DNS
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
  nameserver-policy:
    "+.internal.example.com":
      - 192.168.1.1
      - 192.168.1.2

# TUN (disabled by default; enable as needed)
tun:
  enable: false
  stack: mixed
  auto-route: true
  auto-detect-interface: true
  strict-route: false
  dns-hijack:
    - any:53
  route-exclude-address:
    - 192.168.0.0/16
    - 10.0.0.0/8

# Explicit extra listeners & fixed tunnels
listeners:
  - name: local-socks
    type: socks
    listen: 127.0.0.1
    port: 7891
    allow-lan: false

tunnels:
  - network: [tcp, udp]
    address: 127.0.0.1:1053
    target: 1.1.1.1:53
    proxy: PROXY

# WebAssembly outbound plugins (requires `plugin` feature; see config/outbounds/plugin.md)
# plugins:
#   my-proto:
#     path: plugins/my_proto.wasm

# Outbound proxies
proxies:
  - name: ss-2022
    type: ss
    server: ss.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "REPLACE_WITH_BASE64_PSK"
    udp: true

  - name: vless-reality
    type: vless
    server: reality.example.com
    port: 443
    uuid: "00000000-0000-0000-0000-000000000000"
    udp: true
    tls: true
    flow: xtls-rprx-vision
    servername: www.example.org
    reality-opts:
      public-key: "REPLACE_WITH_32BYTE_URLSAFE_BASE64_KEY"
      short-id: "0123456789abcdef" # optional

  - name: trojan-grpc
    type: trojan
    server: trojan.example.com
    port: 443
    password: "replace-with-password"
    sni: trojan.example.com
    udp: true
    network: grpc
    grpc-opts:
      grpc-service-name: "trojan-grpc"

  - name: vmess-ws
    type: vmess
    server: vmess.example.com
    port: 443
    uuid: "00000000-0000-0000-0000-000000000000"
    alterId: 0
    cipher: auto
    udp: true
    tls: true
    servername: vmess.example.com
    network: ws
    ws-opts:
      path: /ws
      headers:
        Host: vmess.example.com

  - name: tuic-v5
    type: tuic
    server: tuic.example.com
    port: 8443
    uuid: "00000000-0000-0000-0000-000000000000"
    password: "replace-with-password"
    sni: tuic.example.com
    alpn:
      - h3
    udp-relay-mode: native
    congestion-controller: bbr3
    reduce-rtt: true

  - name: hy2-node
    type: hysteria2
    server: hy2.example.com
    port: 443
    password: "replace-with-password"
    up: "50 Mbps"
    down: "200 Mbps"
    sni: hy2.example.com
    skip-cert-verify: false # default

  - name: anytls-node
    type: anytls
    server: anytls.example.com
    port: 443
    password: "replace-with-password"
    sni: anytls.example.com
    udp: true

# Proxy groups
proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - AUTO
      - SMART
      - FALLBACK
      - ss-2022
      - vless-reality
      - trojan-grpc
      - vmess-ws
      - tuic-v5
      - hy2-node
      - anytls-node
      - DIRECT

  - name: AUTO
    type: url-test
    proxies:
      - ss-2022
      - vless-reality
      - tuic-v5
      - hy2-node
    url: http://www.gstatic.com/generate_204
    interval: 300
    tolerance: 50

  - name: SMART
    type: smart
    proxies:
      - ss-2022
      - vless-reality
      - tuic-v5
      - hy2-node
    udp: true
    max-retries: 3

  - name: FALLBACK
    type: fallback
    proxies:
      - vless-reality
      - trojan-grpc
      - ss-2022
      - DIRECT
    url: http://www.gstatic.com/generate_204
    interval: 300

# Rule providers (inline example requires no external files)
rule-providers:
  private-domains:
    type: inline
    behavior: domain
    payload:
      - "+.lan"
      - "+.local"
      - "localhost"

# Routing rules
rules:
  - RULE-SET,private-domains,DIRECT
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,10.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,172.16.0.0/12,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOSITE,cn,DIRECT
  - GEOIP,CN,DIRECT,no-resolve
  - AND,((NETWORK,UDP),(DST-PORT,443)),REJECT
  - MATCH,PROXY
```
