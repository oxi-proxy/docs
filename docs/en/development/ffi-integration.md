# FFI & Mobile Integration (`clash-ffi`)

ClashRS exposes a minimal C ABI crate (`clash-ffi`) for embedding the proxy core into mobile VPN extensions and native host applications (Android, iOS / iPadOS / tvOS, macOS, and OpenHarmony).

## Crate Output & Feature Selection { #crate-and-features }

In `clash-ffi/Cargo.toml`, the library target is named `clashrs` and builds both a static archive and a dynamic library (`crate-type = ["staticlib", "cdylib"]`):

- Static library: `libclashrs.a` (or `clashrs.lib` on MSVC)
- Shared library: `libclashrs.so` / `libclashrs.dylib` / `clashrs.dll`
- C header: generated with [`cbindgen`](https://github.com/mozilla/cbindgen) using `clash-ffi/cbindgen.toml`:

```bash
cbindgen --config clash-ffi/cbindgen.toml --crate clash-ffi --output clashrs.h
```

!!! note "Default `clash-ffi` Features"
    By default, `clash-ffi/Cargo.toml` depends on `clash-lib` with `default-features = false` and enables `["shadowsocks", "tuic", "ssh", "zero_copy"]` (alongside protocols built into `clash-lib` unconditionally, such as Trojan, VMess, VLESS, AnyTLS, Hysteria2, and SOCKS5). If your mobile or embedded build requires **`tun`** (`fd://` VPN integration), `tproxy`, `wireguard`, `tailscale`, `shadowquic`, `plugin`, or `dashboard`, enable those features on the `clash-lib` dependency in `clash-ffi/Cargo.toml` before compiling.

## Exported C ABI Symbols { #c-abi-symbols }

`clash-ffi/src/lib.rs` and `clash-ffi/cbindgen.toml` export exactly three C functions (no C structs or callback types are exported):

```c
char *clash_start(const char *config, const char *log, const char *cwd, int multithread);
int clash_shutdown(void);
void clash_free_string(char *s);
```

### `clash_start` { #clash-start }

Starts ClashRS using an inline YAML configuration string and **blocks the calling thread** until startup fails or `clash_shutdown()` stops the instance.

| Parameter | C Type | Meaning |
| --- | --- | --- |
| `config` | `const char *` | NUL-terminated UTF-8 YAML configuration string (mapped to `Config::Str`). |
| `log` | `const char *` | NUL-terminated UTF-8 log file path (`Options.log_file`). Relative paths resolve under `cwd`; absolute paths are used directly. |
| `cwd` | `const char *` | NUL-terminated UTF-8 working directory (`Options.cwd`) used for GeoData (`Country.mmdb`, `geosite.dat`), profile cache (`cache.db`), and relative paths. |
| `multithread` | `int` (`c_int`) | Non-zero selects `TokioRuntime::MultiThread`; `0` selects `TokioRuntime::SingleThread` (useful for memory-constrained extensions such as iOS Network Extensions). |

- **Return value**: A heap-allocated, NUL-terminated C string (`*mut c_char`):
    - Empty string `""` when ClashRS exits cleanly (`Ok(())`).
    - `"Error: <message>"` when startup or runtime execution fails (`Err(e)`).
- **Memory ownership**: Always release the returned pointer with `clash_free_string(...)`; never pass it to C `free()`.
- **Embedded overrides**: `clash_start` passes `config_path: None` and `StartupOverrides::default()` (`standalone = false`), so executable self-management endpoints (`POST /restart` and `POST /upgrade`) are disabled in embedded hosts.

### `clash_shutdown` { #clash-shutdown }

Signals any active `start_scaffold` instance registered in the process-global `SHUTDOWN_TOKEN` registry to stop.

- Returns `1` if at least one active token was cancelled.
- Returns `0` if no running instance was registered.
- `clash_shutdown()` is **asynchronous**: it cancels the root `CancellationToken` and returns immediately. Wait for the background thread running `clash_start(...)` to return before destroying the host VPN tunnel or starting a replacement instance. Once `start` exits, `start_scaffold` applies a `1 s` `RUNTIME_SHUTDOWN_TIMEOUT` while shutting down the Tokio runtime.

### `clash_free_string` { #clash-free-string }

Reclaims a `*mut c_char` returned by `clash_start`.

- Safe to call with `NULL` (no-op).
- Must be called at most once per pointer returned by `clash_start`.

## Lifecycle, Pointer & Panic Safety { #lifecycle-and-safety }

1. **Run `clash_start` on a dedicated worker thread**: Because `clash_start` blocks inside `rt.block_on(...)`, invoke it off the host UI or VPN control thread and trigger shutdown from another thread with `clash_shutdown()`.
2. **Non-null pointer contract**: In the current implementation (`clash-ffi/src/lib.rs`), `clash_start` passes `config`, `log`, and `cwd` directly to `CStr::from_ptr` without checking for `NULL`. Callers **must** pass valid, non-null, NUL-terminated strings for all three arguments (invalid UTF-8 bytes degrade to an empty string via `.unwrap_or_default()`).
3. **Panic safety across FFI**: Unwinding across `extern "C"` is undefined behavior in Rust. The workspace `[profile.release]` in `Cargo.toml` sets `panic = "abort"`, which guarantees panics abort rather than unwind in release builds. If you build with a custom profile that enables unwinding (such as `detailed-release`), keep the FFI layer panic-free as required by [Error Handling](error-handling.md#boundary-rules).
4. **Process-global logging & shutdown state**: `clash_lib::start_scaffold` registers into the process-global `SHUTDOWN_TOKEN` and initializes `tracing` logging once per process (`OnceLock`). Calling `clash_start` again after a clean shutdown reuses the already-installed logger.
5. **Control & observability**: Since `clash-ffi` does not export status callbacks, host apps inspect runtime state, switch proxies, stream logs/traffic, and hot-reload YAML via the [REST API & Controller](../reference/api.md) (TCP localhost or Unix Domain Socket via `external-controller-ipc`).

### Minimal C Usage Pattern { #c-example }

```c
#include "clashrs.h"
#include <pthread.h>
#include <stdio.h>

typedef struct {
    const char *yaml;
    const char *log_file;
    const char *cwd;
    int multithread;
} start_args_t;

static void *run_core(void *arg) {
    start_args_t *a = (start_args_t *)arg;
    char *err = clash_start(a->yaml, a->log_file, a->cwd, a->multithread);
    if (err != NULL) {
        if (err[0] != '\0') {
            fprintf(stderr, "clash_start failed: %s\n", err);
        }
        clash_free_string(err);
    }
    return NULL;
}

/* On stop: */
/* clash_shutdown(); */
/* pthread_join(core_thread, NULL); */
```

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

- **Mobile-only enforcement**: In `clash-lib/src/proxy/tun/device.rs`, targets with `ios`, `tvos`, `android`, or `target_env = "ohos"` reject named TUN devices with `InvalidConfig("only fd is supported on mobile platforms")`.
- **Descriptor ownership**: `open_fd(fd)` wraps the raw Unix descriptor via `tun_rs::AsyncDevice::from_fd(fd)`. Do not close the descriptor from the host side while ClashRS is using it (duplicate the fd with `dup(2)` first if the host framework insists on closing its own handle).
- **Hot-reload fd retention**: On Unix, `TunRunner` stores the opened `Arc<tun_rs::AsyncDevice>` in `retained_fd`. During a `PUT /configs` hot reload whose new config references the same `fd://<N>`, ClashRS reuses the existing device handle without closing or reopening the descriptor.
- **No core route manipulation**: On mobile targets, ClashRS's route installer (`clash-lib/src/proxy/tun/routes/other.rs`) is a no-op—routes, DNS server addresses, and split-tunnel exclusions are configured by the host VPN service. On `ios`, `tvos`, and `ohos`, `tun_interface_selection` also disables outbound interface auto-detection automatically so ClashRS does not interfere with system VPN routing.

See [TUN Transparent Proxy](../config/tun.md) for full `tun:` field semantics.

## Platform Targets { #platform-targets }

=== "iOS / iPadOS / tvOS / macOS (Apple XCFramework)"

    ClashRS provides `scripts/build_apple.sh` to package `clash-ffi` as an Apple **XCFramework**:

    1. Reads the pinned Rust toolchain from `rust-toolchain.toml` and installs `cbindgen` if missing.
    2. Generates `build/Headers/clashrs/clashrs.h` and a Clang `module.modulemap` (`module clashrs`).
    3. Builds release static libraries (`libclashrs.a`) for:
        - `aarch64-apple-ios` (iOS device)
        - `x86_64-apple-ios` and `aarch64-apple-ios-sim` (combined via `lipo` into `ios-simulator-universal`)
        - `aarch64-apple-darwin` and `x86_64-apple-darwin` (combined via `lipo` into `macos-universal`)
    4. Runs `xcodebuild -create-xcframework` to emit `build/clashrs.xcframework`.

    **Runtime notes**:

    - Pass the `NEPacketTunnelProvider` tunnel file descriptor via `tun.device-id: "fd://<N>"`.
    - Because Apple's Network Extension isolates its own outbound sockets from its tunnel, ClashRS disables outbound interface auto-detection on `ios` and `tvos` automatically, and does not auto-derive `gateway-v6` from `dns.fake-ip-range6`.
    - Consider `multithread = 0` (`TokioRuntime::SingleThread`) to stay comfortably within the tight iOS Network Extension memory limit.
    - On `target_os = "ios"`, `clash-lib` integrates with `tracing_oslog::OsLogger` for unified system logging.
    - Reference client: [ChocLite](https://apps.apple.com/app/id6467517938).

=== "Android"

    - Cross-compile `clash-ffi` as `cdylib` (`libclashrs.so`) or `staticlib` (`libclashrs.a`) for Android NDK targets (such as `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`) and call the C ABI through a thin JNI or C/C++ wrapper.
    - Obtain the TUN descriptor from Android's `VpnService.Builder.establish()` (`detachFd()` or duplicated fd) and pass it via `tun.device-id: "fd://<N>"`, or use Linux/Android `tproxy` where root is available.
    - Prevent routing loops by excluding your app package in `VpnService.Builder.addDisallowedApplication(...)` (or protecting/marking outbound sockets).
    - Reference client: [Wings](https://github.com/rust-proxy/Wings) (formerly `clash-android`, a cross-platform ClashRS client for Android, Windows, macOS, and Linux).

=== "OpenHarmony (`ohos`)"

    - Build `clash-ffi` for OpenHarmony (`target_env = "ohos"`) and bridge through NAPI / C++.
    - Supply the host VPN file descriptor via `tun.device-id: "fd://<N>"`.
    - ClashRS automatically handles `ohos` differences: `clash-lib` skips `if_index()` queries on the TUN fd (unsupported by `tun-rs` on `ohos`) and disables outbound interface auto-detection.
    - Call `VpnConnection.protectProcessNet()` in the OpenHarmony host application to keep ClashRS's own outbound traffic outside the VPN tunnel.

## Embedding Directly from Rust { #rust-embedding }

If your host application is written in Rust, you can depend on `clash-lib` directly instead of going through C FFI:

- `clash_lib::start_scaffold(options)` / `clash_lib::shutdown()`: same process-global lifecycle used by `clash-ffi`.
- `clash_lib::start_scaffold_instance(options)`: spawns an instance on a background thread and returns `(std::thread::JoinHandle<()>, CancellationToken)` without touching the global `SHUTDOWN_TOKEN`, enabling multiple independent instances in tests or multi-tenant hosts. See [Graceful Shutdown](graceful-shutdown.md).
