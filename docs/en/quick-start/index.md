# Quick Start

This guide helps you install ClashRS, write a minimal working configuration, and verify that traffic is flowing.

## Installation

=== "Prebuilt Binary"

    Download the release archive for your operating system and architecture from [GitHub Releases](https://github.com/oxi-proxy/clash-rs/releases).

    On Linux/macOS, make the binary executable:

    ```bash
    chmod +x clash-rs
    ./clash-rs -v
    ```

    !!! note "Windows TUN requirement"
        Run `clash-rs.exe` as Administrator to use TUN on Windows. On Windows MSVC (`x86`, `x64`, `ARM64`), Wintun is **embedded automatically** in TUN builds—no external DLL is needed. Non-MSVC Windows builds load an architecture-matching [`wintun.dll`](https://wintun.net/) placed in the same directory as `clash-rs.exe`.

=== "Docker"

    Official container images are published to GitHub Container Registry:

    ```bash
    docker run -d \
      --name clash-rs \
      --restart unless-stopped \
      -p 7890:7890 \
      -p 9090:9090 \
      -v /path/to/clash-config:/etc/clash \
      ghcr.io/oxi-proxy/clash-rs:latest \
      -d /etc/clash -c config.yaml
    ```

    The distroless Debian 13 image defaults to `CMD ["-d", "/root/.config/clash/"]` and bundles `/usr/bin/yq`. If you enable TUN inside Docker on Linux, also pass `--cap-add NET_ADMIN --device /dev/net/tun`.

=== "Build from Source"

    ### Prerequisites

    - Rust toolchain (Edition 2024)
    - `cmake` (3.29 or newer)
    - `libclang` (LLVM)
    - Node.js / `npm` (required when building with the default `dashboard` feature; pass `--no-default-features --features standard` to build without Node.js)
    - `nasm` (Windows only)

    ### Compile

    ```bash
    git clone https://github.com/oxi-proxy/clash-rs.git
    cd clash-rs

    # Standard release build (default features: standard, dashboard)
    cargo build --release

    # Plus build (includes Tor / onion and WebAssembly outbound plugins)
    cargo build --release --features plus

    # Build with static Naive/Cronet support
    cargo build --locked --release -p clash-rs --features naive-static,naive-download
    ```

### Cargo Feature Bundles

| Feature | Included Capabilities |
| --- | --- |
| `default` (`clash-bin`) | `standard`, `dashboard` (`aws-lc-rs` is unconditionally the sole crypto backend) |
| `standard` | `shadowsocks`, `tuic`, `ssh`, `shadowquic`, `wireguard`, `tailscale`, `zero_copy`, `tproxy`, `tun`, `redir`, `mcp` |
| `plus` | Everything in `standard` plus `onion` (Tor) and `plugin` (WebAssembly outbound plugins) |
| `plugin` | WebAssembly outbound protocol plugins via Wasmtime |
| `perf` | Everything in `plus` plus `jemallocator` (`jemallocator` is automatically skipped on Windows MSVC) |
| `naive` / `naive-static` / `naive-download` | Most [official binaries](../config/outbounds/naive.md) include Naive with static Cronet. Cargo’s default features omit Naive. |
| `telemetry` | OpenTelemetry / Jaeger tracing export |

## Minimal Configuration

Create a working directory and save `config.yaml`:

```yaml
mixed-port: 7890
allow-lan: false
mode: rule
log-level: info
external-controller: 127.0.0.1:9090

proxies:
  - name: demo-ss
    type: ss
    server: proxy.example.com
    port: 8388
    cipher: 2022-blake3-aes-128-gcm
    password: "YOUR_BASE64_PASSWORD"
    udp: true

proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - demo-ss
      - DIRECT

rules:
  - DOMAIN-SUFFIX,example.com,PROXY
  - MATCH,DIRECT
```

!!! tip "Auto-generated bootstrap config"
    If the specified config file does not exist during normal startup, ClashRS automatically creates a starter file containing `port: 7890`. Note that `-t` / `--test-config` does **not** create a starter file and fails with exit code `1` if the config file is missing.

## Validate and Run

1. **Test your configuration** before starting:

    ```bash
    clash-rs -d ./clash-data -c config.yaml -t
    ```

    Use `--strict-config` alongside `-t` if you want unknown YAML keys rejected instead of silently ignored:

    ```bash
    clash-rs -d ./clash-data -c config.yaml -t --strict-config
    ```

2. **Start ClashRS**:

    ```bash
    clash-rs -d ./clash-data -c config.yaml
    ```

3. **Verify proxy connectivity**:

    ```bash
    curl -x http://127.0.0.1:7890 https://example.com
    ```

4. **Open the built-in Web Dashboard**:

    When `external-controller` is set and the binary is compiled with the default `dashboard` feature, open `http://127.0.0.1:9090/ui/` in your browser.

## Next Steps

- Learn all flags and environment variables in [CLI & Environment](cli.md).
- Pair ClashRS with a desktop or mobile client in [GUI & Clients](gui.md).
- Explore full configuration options in [Configuration Overview](../config/index.md).
