# 错误处理（Error Handling）

ClashRS 既包含**可复用的库 crate**（`clash-lib`、`clash-dns`、`clash-netstack`），又包含**面向终端用户与宿主的运行入口**（`clash-bin`、`clash-ffi`、REST API）。良好的错误处理应在库边界保持结构化类型、在异步调用链中保留完整根因，并确保任何畸形网络包或失败的配置热重载都不会导致整个代理进程崩溃。

## 按架构分层选用错误类型

根据所在边界选择合适的错误表示方式：

| 层级 / Crate | 错误类型 | 适用场景与仓库实例 |
| --- | --- | --- |
| 核心公共 API（`clash-lib/src/lib.rs`） | `clash_lib::Error`（`thiserror::Error`）与 `clash_lib::Result<T>` | 供调用方按变体匹配的类型化错误（共 9 个变体，见下） |
| 子领域库模块 | 领域 `thiserror` 枚举 | `watfaq_dns::DNSError`（`clash-dns/src/handler.rs`）、`clash_lib::proxy::ProxyError`（`clash-lib/src/proxy/mod.rs`） |
| 协议数据面（`ProxyStream`、`InboundDatagram`、`OutboundDatagram`、传输层） | `std::io::Error` | 直接契合 Tokio `AsyncRead` / `AsyncWrite` 与 `futures::Sink`，同时保留 `io::ErrorKind` |
| 应用入口与内部胶水层（`clash-bin/src/main.rs`、DNS 解析器内部、Provider 解析器） | `anyhow::Result<T>` | 调用方只需展示或记录错误时，配合 `.context(...)` / `.with_context(...)` 快速传播并附加上下文 |
| REST API 处理器（`clash-lib/src/app/api/`） | HTTP `StatusCode` + JSON `{"message": ...}` | 将内部错误映射为合理的客户端状态码（`400`、`404`、`409`、`500`），不泄露内部实现细节 |
| FFI 边界（`clash-ffi/src/lib.rs`） | 错误字符串 / `c_int` 状态码 | 将 `Result` 转换为 C 安全返回值；**严禁让 panic 跨越 `extern "C"` 边界** |

`clash_lib::Error` 变体包括：`Io`、`InvalidConfig`、`ProfileError`、`DNSError`、`DNSServerError`、`Crypto`、`Operation`、`IpNet`（`#[from] ipnet::AddrParseError`）与 `Other(anyhow::Error)`。

## 核心实践原则

### 1. 严禁因不可信输入或运行时错误而 Panic

代理核心持续处理来自本地客户端、远端节点、DNS 上游、远程 Provider 与 REST API 的不可信输入。

- **全面避免 `.unwrap()` 与 `.expect()`**——不仅限于运行期路径（数据包解码、协议握手、YAML 配置解析、文件/网络 I/O），**在 `#[cfg(test)]` 测试代码中也同样遵守**；
- 使用 `?`、`ok_or_else` 或显式 `match` 传播可恢复错误；编写测试时让测试函数返回 `Result` 并用 `?` 替代 `.unwrap()` / `.expect()`；
- 警惕标准库互斥锁中毒（`.lock().unwrap()`）：需要跨 `.await` 持锁时应使用 `tokio::sync`，共享状态应尽量缩短持锁范围并防范锁内 panic。

### 2. 保留 `ErrorKind` 与错误源链（Source Chain）

不要过早把结构化错误扁平化为普通字符串。保留底层类型与 `io::ErrorKind`，上层才能做出准确的恢复决策：

- **`clash-lib/src/proxy/tun/runner.rs`**：显式匹配 `Error::Io(e) if e.kind() == io::ErrorKind::PermissionDenied`，向用户给出明确的权限排查提示，而非笼统报错；
- **`clash-lib/src/proxy/naive/datagram.rs`**：对超长数据包返回 `io::Error::new(io::ErrorKind::InvalidInput, ...)` 而非 `io::Error::other(...)`，将帧格式错误与底层连接故障区分开；
- **`clash-lib/src/app/dispatcher/dispatcher_impl.rs`**：UDP 转发循环通过 `is_sink_closed(&err)` 检查 `io::Error`，在出站永久关闭时立即结束 NAT 会话以触发下个包重连，而不是一直刷发送失败日志直到超时。

=== "推荐：保留错误链"

    ```rust
    // 保留底层错误作为 source
    Message::from_vec(wire).map_err(io::Error::other)?;

    // 补充上下文同时不丢失根因
    let data = tokio::fs::read(&path)
        .await
        .with_context(|| format!("failed to read provider file {}", path.display()))?;
    ```

=== "避免：抹掉错误结构"

    ```rust
    // 丢失了 ErrorKind 与原始 source 错误链
    let data = tokio::fs::read(&path)
        .await
        .map_err(|e| anyhow::anyhow!("read failed: {e}"))?;
    ```

在运维日志或 API 响应中格式化 `anyhow::Error` 时，优先使用 `format!("{e:#}")`（参见 `clash-lib/src/app/api/handlers/config.rs`），完整输出 `外层上下文: 中间原因: 根因`，避免只打印最外层模糊提示。

### 3. “记录日志”与“返回错误”二选一，避免逐层刷屏

异步网络代码中常见的反模式是在底层函数里打完 `error!("...")` 后再返回 `Err(e)`，导致调用栈上每一层都重复打印同一错误。

- **底层工具函数与协议编解码器**：附加上下文并直接**返回** `Err(...)`，最多按需输出 `trace!` / `debug!` 调试信息；
- **边界处理器**（`Runner` 主循环、连接分发器、API Handler、`main`）：统一承接 `Err`，按错误性质决定日志级别与恢复策略。

### 4. 按故障严重度匹配日志级别与退化行为

| 故障分类 | 典型例子 | 推荐处理方式 |
| --- | --- | --- |
| 正常对端断开 / 网络噪声 | `UnexpectedEof`、`ConnectionReset`、`BrokenPipe`、客户端主动取消 | 干净结束当前会话；记录 `debug!` 或 `trace!` |
| 可恢复的单请求 / 上游故障 | 远端节点超时、DNS 上游无响应、畸形 DNS 查询包 | 隔离在单次流内；返回 `SERVFAIL`（如 `proxy/dns_hijack.rs`）或触发代理组故障转移；记录 `warn!` |
| 启动、重载或系统环境错误 | YAML 语法错误、`SafePaths` 越界、端口被占用、缺少 TUN 权限 | 快速失败（或回滚热重载）；在 `error!` 中输出清晰排障信息并将 `Err` 返回给 CLI / API 调用方 |

### 5. 保证配置热重载在出错时可回滚

配置热重载（`PUT /configs`）在校验或激活失败时，绝不能让内核陷入半失效状态。请参照 `clash-lib/src/lib.rs` 的事务性步骤：

1. **先解析与校验**：在触碰活跃组件前完成 `config.try_parse()`（含 `SafePaths` 校验）；
2. **先构建再切换**：在旧 `old_components` 仍正常服务时构建 `new_components`；
3. **激活失败即回滚**：若新 TUN 启动或运行参数应用失败，立即停止部分启动的 `new_components`、恢复旧 TUN 状态、保持 `shared_components` 仍指向 `old_components`，并通过 `oneshot` 通道将错误返回给 HTTP 请求方。

### 6. REST API 与 FFI 边界规范 { #boundary-rules }

- **REST API**：通常返回结构化 JSON（`{"message": "..."}`）与准确状态码（例如配置无效返回 `400 Bad Request`，嵌入式宿主中调用 `POST /restart` 或 `POST /upgrade` 返回 `404 Not Found`，升级已在进行中时再次调用 `POST /upgrade` 返回 `409 Conflict`，内部异常返回 `500 Internal Server Error`；注意升级持锁时 `POST /restart` 当前返回纯文本 `409 Conflict` `"an upgrade is in progress"` 而非 JSON），避免泄露敏感配置或原始堆栈。
- **FFI（`clash-ffi`）**：解引用外部指针前先判空，将 `Result` 转为明确的 C 字符串或整型状态码，确保任何路径都不在 `extern "C"` 函数内部发生 panic（跨越 FFI 栈展开属于未定义行为；详见 [FFI 与移动端集成](ffi-integration.md)）。

## 代码审查清单

- [ ] 库接口与协议数据面使用 `thiserror` 或带准确 `ErrorKind` 的 `std::io::Error`，避免随意拼接裸字符串。
- [ ] `anyhow` 错误在关键步骤通过 `.context(...)` / `.with_context(...)` 补充了排障上下文，并在面向用户的边界使用 `{e:#}` 展示完整错误链。
- [ ] 生产代码与测试代码中均无新增的 `.unwrap()` / `.expect()`（测试函数返回 `Result` 并使用 `?`）。
- [ ] 每个错误只在合适的边界记录一次，且日志级别符合故障性质（网络噪声用 `trace`/`debug`，瞬态故障用 `warn`，需人工介入的故障用 `error`）。
- [ ] 配置热重载或 Provider 更新失败时，原有运行状态保持完好。
