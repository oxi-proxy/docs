# SOCKS5 入站

`socks` 入站实现完整 SOCKS5（`RFC 1928`），支持 TCP `CONNECT`、UDP `UDP_ASSOCIATE` 及可选用户名/密码认证（`RFC 1929`）。

- **平台 / 特性**：全平台内置。
- **认证**：复用顶层 `authentication`（`username:password` 格式）。
- **独有字段**：
    - `udp`（`bool`，可选，默认 `true`）：配置字段兼容；运行时 SOCKS5 握手中的 `UDP_ASSOCIATE` 始终开启（不额外占用固定 UDP 端口）。

=== "顶层端口简写"

    ```yaml
    socks-port: 7891
    bind-address: 127.0.0.1
    allow-lan: false
    authentication:
      - "alice:secret123"
    ```

=== "命名监听器"

    ```yaml
    listeners:
      - name: socks-in
        type: socks
        listen: 127.0.0.1
        port: 7891
        allow-lan: false
        udp: true
    ```

## 规则匹配与验证

可在 `rules` 中使用 `IN-TYPE,SOCKS,<TARGET>`（或 `SOCKS5`）匹配该入站流量：

```yaml
rules:
  - IN-TYPE,SOCKS,PROXY
```

使用 `curl` 验证连通性：

```bash
curl --socks5-hostname 127.0.0.1:7891 https://example.com
```
