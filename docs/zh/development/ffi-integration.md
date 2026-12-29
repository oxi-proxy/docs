# FFI 与移动端集成（`clash-ffi`）

ClashRS 提供精简的 C ABI crate（`clash-ffi`），用于将代理内核嵌入移动端 VPN 扩展及原生宿主应用（Android、iOS / iPadOS / tvOS、macOS 与 OpenHarmony）。

## Crate 产物与特性选择 { #crate-and-features }

在 `clash-ffi/Cargo.toml` 中，库目标名称为 `clashrs`，同时生成静态库与动态库（`crate-type = ["staticlib", "cdylib"]`）：

- 静态库：`libclashrs.a`（MSVC 下为 `clashrs.lib`）
- 动态库：`libclashrs.so` / `libclashrs.dylib` / `clashrs.dll`
- C 头文件：通过 [`cbindgen`](https://github.com/mozilla/cbindgen) 配合 `clash-ffi/cbindgen.toml` 生成：

```bash
cbindgen --config clash-ffi/cbindgen.toml --crate clash-ffi --output clashrs.h
```

!!! note "`clash-ffi` 默认编译特性"
    默认情况下，`clash-ffi/Cargo.toml` 以 `default-features = false` 依赖 `clash-lib`，仅启用 `["shadowsocks", "tuic", "ssh", "zero_copy"]`（外加 `clash-lib` 无条件内置的 Trojan、VMess、VLESS、AnyTLS、Hysteria2、SOCKS5 等协议）。如果移动端或嵌入式构建需要 **`tun`**（`fd://` VPN 集成）、`tproxy`、`wireguard`、`tailscale`、`shadowquic`、`plugin` 或 `dashboard`，请在编译前于 `clash-ffi/Cargo.toml` 的 `clash-lib` 依赖中补充对应特性。

## 导出的 C ABI 符号 { #c-abi-symbols }

`clash-ffi/src/lib.rs` 与 `clash-ffi/cbindgen.toml` 仅导出以下三个 C 函数（无导出的 C 结构体或回调类型）：

```c
char *clash_start(const char *config, const char *log, const char *cwd, int multithread);
int clash_shutdown(void);
void clash_free_string(char *s);
```

### `clash_start` { #clash-start }

使用内联 YAML 配置字符串启动 ClashRS，并**阻塞当前调用线程**，直到启动失败或由 `clash_shutdown()` 触发退出。

| 参数 | C 类型 | 说明 |
| --- | --- | --- |
| `config` | `const char *` | 以 NUL 结尾的 UTF-8 YAML 配置字符串（映射为 `Config::Str`）。 |
| `log` | `const char *` | 以 NUL 结尾的 UTF-8 日志文件路径（`Options.log_file`）。相对路径会基于 `cwd` 解析，绝对路径直接使用。 |
| `cwd` | `const char *` | 以 NUL 结尾的 UTF-8 工作目录（`Options.cwd`），用于解析 GeoData（`Country.mmdb`、`geosite.dat`）、配置缓存（`cache.db`）及其他相对路径。 |
| `multithread` | `int`（`c_int`） | 非零选择 `TokioRuntime::MultiThread`；`0` 选择 `TokioRuntime::SingleThread`（适合 iOS Network Extension 等内存受限环境）。 |

- **返回值**：在堆上分配、以 NUL 结尾的 C 字符串（`*mut c_char`）：
    - 正常退出（`Ok(())`）时返回空字符串 `""`。
    - 启动或运行出错（`Err(e)`）时返回 `"Error: <message>"`。
- **内存所有权**：调用方必须通过 `clash_free_string(...)` 释放返回的指针，切勿直接调用标准库 `free()`。
- **嵌入式覆写**：`clash_start` 传入 `config_path: None` 与 `StartupOverrides::default()`（`standalone = false`），因此自管理端点（`POST /restart` 与 `POST /upgrade`）在嵌入式宿主中默认禁用。

### `clash_shutdown` { #clash-shutdown }

向进程全局 `SHUTDOWN_TOKEN` 注册表中所有活跃的 `start_scaffold` 实例发送关闭信号。

- 若至少取消了一个活跃令牌，返回 `1`。
- 若当前无运行实例注册，返回 `0`。
- `clash_shutdown()` 为**异步触发**：取消根 `CancellationToken` 后立即返回。宿主应在后台运行 `clash_start(...)` 的线程真正返回后再销毁 VPN 隧道或重启新实例。`start` 退出后，`start_scaffold` 会以 `1 s` 的 `RUNTIME_SHUTDOWN_TIMEOUT` 关闭 Tokio 运行时。

### `clash_free_string` { #clash-free-string }

释放由 `clash_start` 返回的 `*mut c_char`。

- 传入 `NULL` 安全无副作用（直接返回）。
- 每个由 `clash_start` 返回的指针只能释放一次。

## 生命周期、指针与 Panic 安全 { #lifecycle-and-safety }

1. **在专用后台线程运行 `clash_start`**：由于 `clash_start` 内部会在 `rt.block_on(...)` 上阻塞，请勿在宿主 UI 线程或 VPN 控制线程直接调用；停机时从另一线程调用 `clash_shutdown()` 并等待工作线程退出。
2. **非空指针前置契约**：在当前实现（`clash-ffi/src/lib.rs`）中，`clash_start` 直接将 `config`、`log`、`cwd` 传入 `CStr::from_ptr` 而未做空指针判空。调用方**必须**为这三个参数提供有效的、非空的、以 NUL 结尾的字符串（非合法 UTF-8 字节会经 `.unwrap_or_default()` 退化为空字符串）。
3. **跨 FFI 边界的 Panic 安全**：在 Rust 中让 panic 栈展开跨越 `extern "C"` 属于未定义行为。工作区 `Cargo.toml` 的 `[profile.release]` 已设置 `panic = "abort"`，确保发布构建不会跨 FFI 展开；若使用自定义 profile（如开启 `panic = "unwind"` 的 `detailed-release`），同样需遵循 [错误处理](error-handling.md#boundary-rules) 中的边界约束，避免任何路径触发 panic。
4. **进程全局日志与关闭状态**：`clash_lib::start_scaffold` 使用进程全局的 `SHUTDOWN_TOKEN`，且 `tracing` 日志系统每进程仅初始化一次（`OnceLock`）。优雅停机后再次调用 `clash_start` 会沿用已安装的日志订阅器。
5. **运行时控制与观测**：`clash-ffi` 本身不导出状态回调接口，宿主应用通过 [REST API 与外部控制](../reference/api.md)（本地回环 TCP 或 `external-controller-ipc` Unix Domain Socket）查询状态、切换节点、订阅日志/流量流以及热重载 YAML 配置。

### 最小 C 调用示例 { #c-example }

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

/* 停止时： */
/* clash_shutdown(); */
/* pthread_join(core_thread, NULL); */
```

## `fd://` TUN 集成 { #fd-tun-integration }

移动端操作系统不允许普通应用直接创建命名 TUN 网卡，而是由系统 VPN 框架创建接口并将文件描述符交给扩展进程。

- **配置写法**：将 `tun.device-id`（别名 `device` / `device-url`）设为 `fd://<N>`（需要 `clash-lib` 启用 `tun` 编译特性）：

    ```yaml
    tun:
      enable: true
      device-id: "fd://42"
      gateway: 198.18.0.1/24
      mtu: 1500
      dns-hijack:
        - any:53
    ```

- **移动端强校验**：在 `clash-lib/src/proxy/tun/device.rs` 中，`ios`、`tvos`、`android` 与 `target_env = "ohos"` 目标会拒绝命名 TUN 设备，直接返回 `InvalidConfig("only fd is supported on mobile platforms")`。
- **描述符所有权**：`open_fd(fd)` 通过 `tun_rs::AsyncDevice::from_fd(fd)`（仅 Unix）接管原始描述符。ClashRS 运行期间宿主切勿提前关闭该 fd（若宿主框架必须保留并自行关闭原句柄，请先使用 `dup(2)` 复制一份再传入）。
- **热重载期间保留 fd**：在 Unix 上，`TunRunner` 将已打开的 `Arc<tun_rs::AsyncDevice>` 保存在 `retained_fd` 中。执行 `PUT /configs` 热重载且新配置仍指向同一个 `fd://<N>` 时，ClashRS 会直接复用已有设备句柄，不会关闭或重新打开该文件描述符。
- **不改写系统路由**：移动端上内核路由安装器（`clash-lib/src/proxy/tun/routes/other.rs`）为空操作，路由表、DNS 地址与分流排除网段均由宿主 VPN 服务配置。此外，在 `ios`、`tvos` 与 `ohos` 上，`tun_interface_selection` 会自动关闭出站网卡自动探测，避免干扰系统 VPN 路由。

完整的 `tun:` 字段说明请参阅 [TUN 虚拟网卡透明代理](../config/tun.md)。

## 目标平台与构建方式 { #platform-targets }

=== "iOS / iPadOS / tvOS / macOS（Apple XCFramework）"

    ClashRS 提供 `scripts/build_apple.sh` 脚本，可将 `clash-ffi` 打包为 Apple **XCFramework**：

    1. 读取 `rust-toolchain.toml` 中锁定的工具链，并在缺失时自动安装 `cbindgen`。
    2. 生成 `build/Headers/clashrs/clashrs.h` 与 Clang `module.modulemap`（`module clashrs`）。
    3. 为以下目标编译 release 静态库（`libclashrs.a`）：
        - `aarch64-apple-ios`（iOS 真机）
        - `x86_64-apple-ios` 与 `aarch64-apple-ios-sim`（通过 `lipo` 合并为 `ios-simulator-universal`）
        - `aarch64-apple-darwin` 与 `x86_64-apple-darwin`（通过 `lipo` 合并为 `macos-universal`）
    4. 调用 `xcodebuild -create-xcframework` 输出 `build/clashrs.xcframework`。

    **运行时注意事项**：

    - 将 `NEPacketTunnelProvider` 提供的隧道文件描述符填入 `tun.device-id: "fd://<N>"`。
    - 由于 Apple Network Extension 自身发起的外发连接天然绕过隧道，ClashRS 在 `ios` 与 `tvos` 上会自动禁用出站网卡自动探测，且不会根据 `dns.fake-ip-range6` 自动推导 `gateway-v6`。
    - iOS Network Extension 内存上限严格，建议将 `multithread` 设为 `0`（`TokioRuntime::SingleThread`）以控制内存占用。
    - 在 `target_os = "ios"` 上，`clash-lib` 额外集成了 `tracing_oslog::OsLogger` 以对接系统统一日志。
    - 参考客户端：[ChocLite](https://apps.apple.com/app/id6467517938)。

=== "Android"

    - 将 `clash-ffi` 交叉编译为 `cdylib`（`libclashrs.so`）或 `staticlib`（`libclashrs.a`），覆盖目标 Android NDK ABI（如 `aarch64-linux-android`、`armv7-linux-androideabi`、`x86_64-linux-android`），通过轻量 JNI 或 C/C++ 封装调用 C ABI。
    - 从 Android `VpnService.Builder.establish()` 获取 TUN 文件描述符（`detachFd()` 或复制 fd）并以 `tun.device-id: "fd://<N>"` 传入；有 root 权限时也可使用 Linux/Android `tproxy`。
    - 通过 `VpnService.Builder.addDisallowedApplication(...)` 排除宿主应用包名（或保护/标记出站套接字）防止路由回环。
    - 参考客户端：[Wings](https://github.com/rust-proxy/Wings)（原 `clash-android`，支持 Android、Windows、macOS 与 Linux 的跨平台 ClashRS 客户端）。

=== "OpenHarmony（`ohos`）"

    - 为 OpenHarmony 目标（`target_env = "ohos"`）交叉编译 `clash-ffi`，并通过 NAPI / C++ 桥接调用。
    - 将宿主 VPN 服务提供的文件描述符以 `tun.device-id: "fd://<N>"` 传入。
    - ClashRS 会自动适配 `ohos` 平台差异：`clash-lib` 会跳过对 TUN fd 的 `if_index()` 查询（`tun-rs` 在 `ohos` 上不支持该调用），并关闭出站网卡自动探测。
    - 在 OpenHarmony 宿主应用中调用 `VpnConnection.protectProcessNet()`，使 ClashRS 自身外发流量绕过 VPN 隧道以防环。

## 在 Rust 宿主中直接嵌入 { #rust-embedding }

如果宿主应用本身使用 Rust 编写，可直接依赖 `clash-lib` 而不必经过 C FFI：

- `clash_lib::start_scaffold(options)` / `clash_lib::shutdown()`：与 `clash-ffi` 相同的进程全局生命周期模型。
- `clash_lib::start_scaffold_instance(options)`：在后台线程启动独立实例并返回 `(std::thread::JoinHandle<()>, CancellationToken)`，不触碰全局 `SHUTDOWN_TOKEN`，适合集成测试或多实例宿主场景。详见 [优雅关闭](graceful-shutdown.md)。
