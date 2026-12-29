# HTTP 与 Mixed 入站

ClashRS 支持独立的 HTTP 代理（`http`）以及在单个 TCP 端口上同时兼容 HTTP 与 SOCKS5 的混合代理（`mixed`）。

## HTTP 入站（`type: http`）

- **传输层**：仅支持 TCP（支持普通 HTTP 代理请求及 HTTPS `CONNECT` 隧道）。
- **协议升级与 IPv6**：
    - 支持 HTTP `101 Switching Protocols` 升级（如 `ws://`，默认端口 `80`），双向透传并应用 10 秒升级/空闲超时。
    - 带方括号的 IPv6 `CONNECT` 目标（如 `[2001:db8::1]:443`）会按 IP 字面量而非域名解析。
- **认证**：复用顶层 `authentication`，通过 HTTP Basic `Proxy-Authorization` 请求头校验。
- **独有字段**：除 [通用监听器字段](index.md#listeners) 外无额外字段。

=== "顶层端口简写"

    ```yaml
    port: 7890
    bind-address: 127.0.0.1
    allow-lan: false
    authentication:
      - "alice:secret123"
    ```

=== "命名监听器"

    ```yaml
    listeners:
      - name: http-in
        type: http
        listen: 127.0.0.1
        port: 7890
        allow-lan: false
    ```

## Mixed 入站（`type: mixed`）

`mixed` 监听器会预读每个新 TCP 连接的首字节：

- 首字节为 `0x05` 时按 **SOCKS5**（含 `UDP_ASSOCIATE`）处理，会话入站类型标记为 `SOCKS5`（匹配 `IN-TYPE,SOCKS` / `SOCKS5` 规则，并在 API 元数据中显示为 `SOCKS5`）；
- 否则按 **HTTP** 代理处理。

- **认证**：HTTP 与 SOCKS5 客户端共用顶层 `authentication`。
- **独有字段**：
    - `udp`（`bool`，可选，默认 `true`）：保留配置兼容；运行时 SOCKS5 握手中的 `UDP_ASSOCIATE` 命令始终启用。

=== "顶层端口简写"

    ```yaml
    mixed-port: 7890
    bind-address: 127.0.0.1
    allow-lan: false
    ```

=== "命名监听器"

    ```yaml
    listeners:
      - name: mixed-in
        type: mixed
        listen: 0.0.0.0
        port: 7890
        allow-lan: true
        udp: true
    ```
