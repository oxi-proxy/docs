# 开发指南

本节按参与 [ClashRS](https://github.com/oxi-proxy/clash-rs) 开发与集成的方式划分为两条主线：

1. **[扩展与集成](#extensions-and-integration)**：面向希望在不修改内核源码的前提下编写自定义 WebAssembly 出站协议、通过 C FFI 将内核嵌入移动端/原生应用，或对接外部控制接口与 AI 工具的开发者。
2. **[内核贡献](#core-contribution)**：面向在 `clash-rs` 工作区（`clash-bin`、`clash-lib`、`clash-doc`、`clash-dns`、`clash-netstack` 与 `clash-ffi`）内部进行 Rust 开发与提交 PR 的贡献者。

---

## 主线一：扩展与集成 { #extensions-and-integration }

无需改动 ClashRS 内核代码即可扩展协议或集成宿主应用：

| 指南 | 接口 / 集成面 | 涵盖内容 |
| --- | --- | --- |
| [WebAssembly 插件开发](wasm-plugins.md) | `oxi-proxy:plugin@0.1.0` WIT（`Wasmtime`，WASI p2/p3） | 编写自定义 `.wasm` 出站协议、`host` 拨号导入、沙箱边界、惰性实例化、trap 重启、热重载排空语义与资源限制 |
| [FFI 与移动端集成](ffi-integration.md) | `clash-ffi` C ABI（`clash_start`、`clash_shutdown`、`clash_free_string`） | 将 ClashRS 嵌入 Android、iOS / iPadOS / tvOS（Apple XCFramework）、macOS 与 OpenHarmony 应用、`fd://` TUN 接管及指针/panic 安全 |
| [REST API 与外部控制](../reference/api.md) | 基于 TCP、UDS 或 Windows Named Pipe 的 HTTP + WebSocket | 运行时控制、配置热重载（`PUT /configs`）、节点切换、延迟测试、连接管理与实时流量/日志流 |
| [MCP 与 AI 助手](../guides/mcp.md) | Model Context Protocol（OAuth 2.1 + 权限分级工具） | 安全接入 AI 助手与自动化智能体，实现流量诊断、规则建议与运行时管理 |

---

## 主线二：内核贡献 { #core-contribution }

!!! info "工具链与运行时基线"
    ClashRS 使用 **Rust 2024 edition**（Cargo resolver `3`）与 **Tokio** 异步运行时。对于长期运行的多协议代理内核，大多数隐蔽故障都源于 `tokio::select!` 取消、孤儿任务泄漏、热重载半关闭以及丢失根因的错误边界。

### 工作区架构与请求生命周期 { #workspace-architecture }

`clash-rs` 工作区由六个 crate 组成：

| Crate | 职责 | 关键生命周期 / 错误边界 |
| --- | --- | --- |
| `clash-bin` | 命令行可执行文件入口 | 解析 CLI 参数、安装 `SafePaths`、监听系统信号，顶层返回 `anyhow::Result<()>` |
| `clash-lib` | 代理核心库（`app/`、`proxy/`、`config/`） | 定义 `Error`、`Runner`、`RuntimeComponents`、`Dispatcher`、`Router`、`InboundManager`、`OutboundManager` 与协议实现 |
| `clash-doc` | 配置与 API 文档 / 元数据辅助 crate | 支持配置文档生成与结构元数据校验 |
| `clash-dns` | 本地 DNS 监听器（UDP/TCP/DoT/DoH/DoH3） | 暴露 `watfaq_dns::DNSError` 与供 `DnsRunner` 驱动的监听 Future |
| `clash-netstack` | 面向 TUN 的用户态 TCP/IP 协议栈（`smoltcp`） | 提供供 `TunRunner` 消费的数据包流与写入端 |
| `clash-ffi` | 面向移动端与原生宿主的 C ABI 绑定 | 桥接 `start_scaffold` / `shutdown`，确保无 panic 跨越 `extern "C"` 边界 |

运行时，单条 TCP 流或 UDP 会话在 `RuntimeComponents` 中的处理链路如下：

```text
入站监听（HTTP / SOCKS5 / Mixed / TProxy / Redir / 协议入站 / 经 clash-netstack 的 TUN）
  │  构造 Session（来源、目标、网络类型、入站元数据）
  ▼
Dispatcher（clash-lib/src/app/dispatcher/）
  ├──► DNS 解析与 Fake-IP（clash-lib/src/app/dns/、clash-dns）
  ├──► Router（clash-lib/src/app/router/）──► 匹配路由规则与规则提供者
  └──► OutboundManager（clash-lib/src/app/outbound/）
         └──► 代理组 / 内置出站协议 / WebAssembly 插件 ──► 远端目标
```

`ApiRunner`（`clash-lib/src/app/api/`）与 `RuntimeComponents` 并行运行，提供 REST/WebSocket 控制接口、MCP 端点及 `PUT /configs` 配置热重载。

### 核心工程指南 { #engineering-guides }

| 主题 | 核心原语 / 官方参考 | 涵盖内容 |
| --- | --- | --- |
| [取消安全性](cancellation-safety.md) | [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety) | 避免 Future 在中途被丢弃时丢失字节、漏发消息或破坏状态不变量 |
| [优雅关闭](graceful-shutdown.md) | [`CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html) | 协调进程退出、FFI 停止与配置热重载，确保端口、管道与路由安全释放 |
| [结构化并发](structured-concurrency.md) | [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) | 约束后台任务生命周期、实施并发上限与背压，杜绝孤儿任务泄漏 |
| [错误处理](error-handling.md) | `thiserror`、`anyhow`、`std::io::Error` | 按架构分层选用错误类型、保留错误链，以及规范日志与跨边界返回 |

#### 四项约定如何协同工作 { #how-they-fit-together }

在 ClashRS 中，一条连接或一个子系统的完整生命周期会同时涉及这四个方面：

1. **结构化并发**：为每个派生的任务确立明确的所有者（`JoinSet`、`AbortOnDropHandle`、`Runner` 或外层 `select!`），防止后台任务脱离所属子系统继续存活。
2. **优雅关闭**：从 `start`（由 `start_scaffold_with_overrides` 调用）向下派生 `CancellationToken` 树，覆盖 `ApiRunner`、`DnsRunner`、`InboundManager`、`TunRunner` 与 Provider 监控循环，使监听器在热重载或进程退出前有序释放端口、IPC 路径与系统路由。
3. **取消安全性**：确保 `tokio::select!` 的任一分支（无论是关闭信号、定时器还是网络消息）先就绪时，其余被取消的分支不会悄悄丢失已读数据、破坏协议分帧或留下悬空状态。
4. **错误处理**：在库与数据面边界保持类型化错误，沿调用链补充上下文而不重复刷日志，并将单条连接或上游的瞬态故障隔离在会话内部，绝不拖垮整个内核进程。

### 贡献与 AI 辅助 PR 规范 { #contribution-rules }

- **PR 范围**：每个 PR 聚焦单一改动；大型重构或新功能请先提 Issue 讨论；缺陷修复需清楚说明复现步骤与验证方式。
- **AI 辅助贡献**：允许使用 AI 工具，但贡献者必须通读并能够解释每一行改动，自行验证问题与修复效果，并直接回复评审意见；未经阅读或未经测试的 PR 可能会被直接关闭。
- **编码约定**：
    - 优先扩展已有辅助函数与抽象，避免复制粘贴逻辑，并在同一个 PR 中删除被替代的旧代码；
    - 不留未使用参数与死代码；
    - 优先保留单一 `new` 构造函数（参数较多时使用选项结构体）；
    - 禁止使用 `.unwrap()` 与 `.expect()`——**包括测试代码在内**（测试函数应返回 `Result` 并使用 `?` 传播错误）。

### 提交 PR 前的本地校验 { #local-verification }

在 `clash-rs` 仓库根目录提交改动前，请运行格式化、Lint 与测试：

```bash
cargo +nightly fmt --all --check
cargo clippy --workspace --all-features --all-targets
cargo test --all --all-features
```

!!! tip "Git 协作约定"
    切勿直接向 `master` 分支提交或推送代码。请新建特性分支并提交 Pull Request，同时补充覆盖正常路径与取消/错误路径的针对性测试。
