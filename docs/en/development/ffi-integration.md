# Embedding & Mobile Integration

Apps written in Rust can run ClashRS in their own process by depending on `clash-lib`. ClashRS has no C API of its own: the `clash-ffi` crate was removed in v0.13.0. An app in another language needs a small Rust wrapper that calls the functions below and exports what it needs, for example with UniFFI or `extern "C"`.

## Add `clash-lib` { #crate-and-features }

Depend on `clash-lib` from the [ClashRS repository](https://github.com/oxi-proxy/clash-rs), pinned to a release tag. Its default features are `zero_copy` and `dashboard`. Enable the others you need, such as **`tun`** (required for `fd://`), `shadowsocks`, `tuic`, `wireguard`, `tailscale`, or `shadowquic`.

## Start and Stop { #lifecycle-and-safety }

| Function | Use |
| --- | --- |
| `clash_lib::start_scaffold(options)` | Runs an instance and **blocks the calling thread** until it stops. `clash_lib::shutdown()` stops it from another thread. |
| `clash_lib::start_scaffold_instance(options)` | Runs an instance on a new thread and returns `(JoinHandle<()>, CancellationToken)`. Cancel the token to stop this instance only. |

- **Configuration**: `Options.config` takes YAML text (`Config::Str`) or a file (`Config::File`). `Options.cwd` is the directory for GeoData, the cache, and relative paths.
- **Runtime**: `TokioRuntime::SingleThread` uses less memory than `MultiThread`, which helps in an iOS Network Extension.
- **Wait before restarting**: `shutdown()` and cancelling the token only send the signal. Wait for `start_scaffold` to return, or for the thread to end, before you close the VPN tunnel or start another instance.
- **Panics**: ClashRS's own release profile aborts on panic. Your app's profile applies when you embed it, so do not let a panic unwind across an FFI boundary.
- **Logging**: The `tracing` subscriber is installed once per process, and later instances reuse it.
- **Control**: Use the [REST API](../reference/api.md) over TCP or `external-controller-ipc` to read state, switch nodes, stream logs, and reload. `POST /restart` and `POST /upgrade` are not available in an embedded instance.

## `fd://` TUN Integration { #fd-tun-integration }

Mobile operating systems do not allow unprivileged apps to create named TUN interfaces directly; instead, the OS VPN framework creates the interface and hands a raw file descriptor to the extension.

- **Required format**: Configure `tun.device-id` (or alias `device` / `device-url`) as `fd://<N>` (requires `clash-lib` compiled with the `tun` feature):

    ```yaml
    tun:
      enable: true
      device-id: "fd://42"
      gateway: 198.18.0.1/24
      mtu: 1500
      dns-hijack:
        - any:53
    ```

- **Mobile-only enforcement**: In `oxi-tun/src/device.rs`, targets with `ios`, `tvos`, `android`, or `target_env = "ohos"` reject named TUN devices with `only fd is supported on mobile platforms`.
- **Descriptor ownership**: `open_fd(fd)` wraps the raw Unix descriptor via `tun_rs::AsyncDevice::from_fd(fd)`. Do not close the descriptor from the host side while ClashRS is using it (duplicate the fd with `dup(2)` first if the host framework insists on closing its own handle).
- **Hot-reload fd retention**: On Unix, `oxi_tun::Tun` stores the opened `ExternalDevice` in `retained_fd`. During a `PUT /configs` hot reload whose new config references the same `fd://<N>`, ClashRS reuses the existing device handle without closing or reopening the descriptor.
- **No core route manipulation**: On mobile targets, ClashRS's route installer (`oxi-tun/src/routes/other.rs`) is a no-op—routes, DNS server addresses, and split-tunnel exclusions are configured by the host VPN service. On `ios`, `tvos`, and `ohos`, `tun_interface_selection` also disables outbound interface auto-detection automatically so ClashRS does not interfere with system VPN routing.

See [TUN Transparent Proxy](../config/tun.md) for full `tun:` field semantics.

## Platform Notes { #platform-targets }

=== "iOS / iPadOS / tvOS"

    - Pass the tunnel's file descriptor from `NEPacketTunnelProvider` as `tun.device-id: "fd://<N>"`.
    - ClashRS turns off outbound interface detection on `ios` and `tvos`, because a Network Extension already keeps its own sockets out of its tunnel.
    - Reference client: [ChocLite](https://apps.apple.com/app/id6467517938).

=== "Android"

    - Get the descriptor from `VpnService.Builder.establish()` (`detachFd()` or a duplicate) and pass it as `tun.device-id: "fd://<N>"`.
    - Prevent routing loops by excluding your app with `VpnService.Builder.addDisallowedApplication(...)`, or by protecting outbound sockets.
    - Reference client: [Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`).

=== "OpenHarmony (`ohos`)"

    - Pass the system VPN's file descriptor as `tun.device-id: "fd://<N>"`.
    - Call `VpnConnection.protectProcessNet()` in the app to keep ClashRS's own traffic out of the tunnel. ClashRS turns off outbound interface detection on this platform.
