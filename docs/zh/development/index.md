# 开发指南

本节记录 [ClashRS](https://github.com/oxi-proxy/clash-rs) 工作区（`clash-bin`、`clash-lib`、`clash-doc`、`clash-ffi`、`clash-dns` 与 `clash-netstack`）遵循的核心工程约定，重点覆盖异步代理内核在高并发、配置热重载与跨平台退出场景下最关键的并发、生命周期与错误处理实践。

!!! info "工具链与运行时基线"
    ClashRS 使用 **Rust 2024 edition**（Cargo resolver `3`）与 **Tokio** 异步运行时。对于长期运行的多协议代理内核，大多数隐蔽故障都源于 `tokio::select!` 取消、孤儿任务泄漏、热重载半关闭以及丢失根因的错误边界。

## 核心主题

| 主题 | 核心原语 / 官方参考 | 涵盖内容 |
| --- | --- | --- |
| [取消安全性](cancellation-safety.md) | [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety) | 避免 Future 在中途被丢弃时丢失字节、漏发消息或破坏状态不变量 |
| [优雅关闭](graceful-shutdown.md) | [`CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html) | 协调进程退出、FFI 停止与配置热重载，确保端口、管道与路由安全释放 |
| [结构化并发](structured-concurrency.md) | [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) | 约束后台任务生命周期、实施并发上限与背压，杜绝孤儿任务泄漏 |
| [错误处理](error-handling.md) | `thiserror`、`anyhow`、`std::io::Error` | 按架构分层选用错误类型、保留错误链，以及规范日志与跨边界返回 |

## 四项约定如何协同工作

在 ClashRS 中，一条连接或一个子系统的完整生命周期会同时涉及这四个方面：

1. **结构化并发**：为每个派生的任务确立明确的所有者（`JoinSet`、`AbortOnDropHandle`、`Runner` 或外层 `select!`），防止后台任务脱离所属子系统继续存活。
2. **优雅关闭**：从 `start`（由 `start_scaffold_with_overrides` 调用）向下派生 `CancellationToken` 树，覆盖 `ApiRunner`、`DnsRunner`、`InboundManager`、`TunRunner` 与 Provider 监控循环，使监听器在热重载或进程退出前有序释放端口、IPC 路径与系统路由。
3. **取消安全性**：确保 `tokio::select!` 的任一分支（无论是关闭信号、定时器还是网络消息）先就绪时，其余被取消的分支不会悄悄丢失已读数据、破坏协议分帧或留下悬空状态。
4. **错误处理**：在库与数据面边界保持类型化错误，沿调用链补充上下文而不重复刷日志，并将单条连接或上游的瞬态故障隔离在会话内部，绝不拖垮整个内核进程。

## 工作区结构

| Crate | 职责 | 关键生命周期 / 错误边界 |
| --- | --- | --- |
| `clash-bin` | 命令行可执行文件入口 | 解析 CLI 参数、安装 `SafePaths`，顶层返回 `anyhow::Result<()>` |
| `clash-lib` | 代理核心库（`app/`、`proxy/`、`config/`） | 定义 `Error`、`Runner`、`RuntimeComponents`、`Dispatcher`、入站与出站 |
| `clash-doc` | 配置与 API 文档 / 元数据辅助 crate | 支持配置文档生成与结构元数据校验 |
| `clash-dns` | 本地 DNS 监听器（UDP/TCP/DoT/DoH/DoH3） | 暴露 `watfaq_dns::DNSError` 与供 `DnsRunner` 驱动的监听 Future |
| `clash-netstack` | 面向 TUN 的用户态 TCP/IP 协议栈（`smoltcp`） | 提供供 `TunRunner` 消费的数据包流与写入端 |
| `clash-ffi` | 面向移动端（Android / iOS）的 C ABI 绑定 | 桥接 `start_scaffold` / `shutdown`，确保无 panic 跨越 FFI 边界 |

## 贡献与 AI 辅助 PR 规范

- **PR 范围**：每个 PR 聚焦单一改动；大型重构或新功能请先提 Issue 讨论；缺陷修复需清楚说明复现步骤与验证方式。
- **AI 辅助贡献**：允许使用 AI 工具，但贡献者必须通读并能够解释每一行改动，自行验证问题与修复效果，并直接回复评审意见；未经阅读或未经测试的 PR 可能会被直接关闭。
- **编码约定**：
  - 优先扩展已有辅助函数与抽象，避免复制粘贴逻辑，并在同一个 PR 中删除被替代的旧代码；
  - 不留未使用参数与死代码；
  - 优先保留单一 `new` 构造函数（参数较多时使用选项结构体）；
  - 禁止使用 `.unwrap()` 与 `.expect()`——**包括测试代码在内**（测试函数应返回 `Result` 并使用 `?` 传播错误）。

## 提交 PR 前的本地校验

在 `clash-rs` 仓库根目录提交改动前，请运行格式化、Lint 与测试：

```bash
cargo +nightly fmt --all --check
cargo clippy --workspace --all-features --all-targets
cargo test --all --all-features
```

!!! tip "Git 协作约定"
    切勿直接向 `master` 分支提交或推送代码。请新建特性分支并提交 Pull Request，同时补充覆盖正常路径与取消/错误路径的针对性测试。
