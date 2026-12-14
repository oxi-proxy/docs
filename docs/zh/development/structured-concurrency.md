# 结构化并发（Structured Concurrency）

**结构化并发**要求每一个并发任务都有清晰的所有者与受控的生命周期：当所属作用域或宿主对象结束时，其派生的子任务要么已经汇合完成，要么已被确定性地取消。

如果随意使用“发后不管（fire-and-forget）”的 `tokio::spawn(...)` 并直接丢弃返回的 `JoinHandle`，极易引发一系列顽疾：配置热重载后旧任务继续在后台空转、子任务 panic 被悄无声息地吞掉、突发流量下缺少并发上限导致内存暴涨，以及被释放的子系统仍然被孤儿任务持有着 `Arc<Dispatcher>`、`Arc<Router>`、DNS 解析器或套接字引用。

在 Tokio 中，管理动态数量子任务的核心结构化并发原语是 [`tokio::task::JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html)。

## 并发原语选型指南

| 使用场景 | 推荐原语 | 生命周期特征 |
| --- | --- | --- |
| 单个函数内固定数量的并发 Future | `tokio::join!`、`tokio::try_join!` 或 `tokio::select!` | 所有分支位于当前任务栈上，函数返回前全部结束 |
| 归属某个结构体或循环、数量动态变化的子任务（如每查询工作协程、监听池） | `tokio::task::JoinSet<T>` | `JoinSet` 被 `drop` 时**自动 abort** 所有剩余任务；便于限制在途并发数 |
| 与某个流 / 会话句柄一对一绑定的单个辅助任务 | `tokio_util::task::AbortOnDropHandle<T>` | 句柄被 `drop` 时立即 abort 该辅助任务 |
| 需要等待全部已派生任务优雅完成（而非 `drop` 时强行 abort） | `tokio_util::task::TaskTracker` + `CancellationToken` | 先取消令牌、关闭 tracker，再 `tracker.wait().await` |
| 有意独立于 accept 循环存活的长连接会话 | 受追踪的 `tokio::spawn`（注册至 `StatisticsManager` 连接表） | 受空闲超时、对端关闭与显式关闭 API 约束 |

## ClashRS 中的典型实践

### 1. 用 `JoinSet` 管理带并发上限的动态任务（`DnsHijacker`）

`clash-lib/src/proxy/dns_hijack.rs` 是 ClashRS 中使用 `JoinSet` 管理动态后台任务的标准范例。当 TUN 或 TPROXY 劫持到 DNS 查询时，如果直接在数据包循环里同步 `.await` 上游解析，一个慢上游就会阻塞整条数据面；但如果无限制地 `tokio::spawn`，DNS 突发流量就会耗尽内存。

`DnsHijacker` 通过 `JoinSet<()>` 搭配显式并发上限同时解决了这两个问题：

```rust
const MAX_IN_FLIGHT: usize = 256;

pub(crate) struct DnsHijacker {
    resolver: ThreadSafeDNSResolver,
    tasks: JoinSet<()>,
    saturated: bool,
}

impl DnsHijacker {
    pub(crate) fn spawn<F, Fut>(&mut self, query: Vec<u8>, reply: F) -> bool
    where
        F: FnOnce(Vec<u8>) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send,
    {
        // 1. 先回收已完成的任务，防止 JoinSet 内部结果无限累积。
        while self.tasks.try_join_next().is_some() {}

        // 2. 实施并发上限与过载丢弃（背压）。
        if self.tasks.len() >= MAX_IN_FLIGHT {
            if !self.saturated {
                self.saturated = true;
                warn!("{MAX_IN_FLIGHT} hijacked dns queries in flight, dropping new queries");
            }
            return false;
        }
        self.saturated = false;

        // 3. 在 JoinSet 所有权下派生新任务。
        let resolver = self.resolver.clone();
        self.tasks.spawn(async move {
            match exchange(&resolver, &query).await {
                Ok(data) => reply(data).await,
                Err(e) => warn!("dropping hijacked dns query: {e}"),
            }
        });
        true
    }
}
```

这一模式同时提供三项保证：

1. **并发有界**：同时在途的劫持 DNS 查询绝不超过 `MAX_IN_FLIGHT`；
2. **随宿主自动清理**：当 `handle_inbound_datagram` 退出（如 TUN 停机或热重载）时，`DnsHijacker` 被 `drop`，内部的 `JoinSet` 自动 abort 所有未完成查询，释放每一个被克隆的 `Arc<dyn ClashResolver>`；
3. **零孤儿任务**：无需为每个单次查询额外传递和登记取消令牌。

!!! warning "长期存活的 `JoinSet` 必须持续回收已完成任务"
    `JoinSet` 会保留每个已完成任务的返回结果，直到调用方通过 `join_next().await` 或 `try_join_next()` 将其取出。如果长期循环只 `spawn` 而不回收，`tasks.len()` 与内存占用都会持续增长！

    - 在事件触发的派生入口中：检查 `self.tasks.len()` 前先执行 `while self.tasks.try_join_next().is_some() {}`；
    - 在 `tokio::select!` 事件循环中：添加带守卫条件的分支：

    ```rust
    tokio::select! {
        Some(res) = tasks.join_next(), if !tasks.is_empty() => {
            if let Err(err) = res && err.is_panic() {
                error!("worker task panicked: {err}");
            }
        }
        // ... 其他分支 ...
    }
    ```

    `if !tasks.is_empty()` 守卫至关重要——若省略它，`JoinSet` 为空时 `join_next()` 会立刻返回 `None` 导致循环空转。

### 2. 用 `AbortOnDropHandle` 绑定单个伴随任务

当某个流或数据报适配器需要一个后台驱动任务（例如把异步协议引擎桥接到 `AsyncRead`/`AsyncWrite` 或 `Stream`/`Sink`）时，应将 `JoinHandle` 包装为 `tokio_util::task::AbortOnDropHandle`。

`clash-lib/src/proxy/naive/stream.rs`（持有 `task: Option<AbortOnDropHandle<io::Result<()>>>`）与 `clash-lib/src/proxy/naive/datagram.rs` 均采用这种写法。在 `naive/datagram.rs` 中，UDP 后台任务通过 `.with_guard(task)` 绑定到 `ChannelDatagram<WindPacket, WindPacket>` 上：

```rust
let task = AbortOnDropHandle::new(tokio::spawn(async move {
    // ... 驱动 engine.outbound.handle_udp_with_deadline(...) 直至取消 ...
}));
ChannelDatagram::with_codec(tx, rx, encode, decode).with_guard(task)
```

只要上层丢弃返回的 `ChannelDatagram`（无论是正常结束、错误提前返回还是父任务取消），绑定的 `AbortOnDropHandle` 都会自动终止后台 UDP 转发任务。若该后台任务还需要响应共享出站关闭信号，可再配合 `CancellationToken` 使用。

### 3. 用 `tokio::select!` 绑定同作用域并发循环

当某个子系统包含固定数量的协作循环、且任意一个退出时其余都必须一起停止时，应把它们作为兄弟 Future 放进同一个 `tokio::select!`，而不是各自 `tokio::spawn` 成脱管任务。

例如 `clash-lib/src/proxy/tun/runner.rs` 将 `stack_to_tun`、`tun_to_stack`、`accept_tcp`、`handle_inbound_datagram` 以及 `cancellation_token.cancelled()` 置于同一个 `select!` 中：任一循环报错或收到停止信号，其余循环（包括嵌套在 `handle_inbound_datagram` 内的 `DnsHijacker`）都会在同一作用域内一并被丢弃清理。

## 观测子任务的 Panic 与错误

直接丢弃裸 `JoinHandle` 会掩盖子任务 panic。使用 `JoinSet` 时：

- `join_next()` / `try_join_next()` 返回 `Option<Result<T, JoinError>>`；
- 对 `Err(join_err)` 显式检查 `join_err.is_panic()`，在运行期记录错误或在测试中直接暴露故障，同时在正常停机时忽略 `join_err.is_cancelled()`；
- 需要优雅收尾 `JoinSet` 时，先取消共享的 `CancellationToken`，再循环 `while let Some(res) = tasks.join_next().await { ... }` 排空（必要时加总超时，超时后调用 `tasks.shutdown().await`）。

## 编写确定性的任务清理单元测试

验证结构化并发是否生效的一个高效技巧，是用 `Arc::downgrade` 断言：当宿主对象被 `drop` 后，在途子任务持有的所有引用都会被及时释放。`clash-lib/src/proxy/dns_hijack.rs` 给出了完整示范：

```rust
#[tokio::test]
async fn dropping_hijacker_releases_in_flight_queries() {
    let resolver = txt_resolver();
    let weak = Arc::downgrade(&resolver);
    let mut hijacker = DnsHijacker::new(resolver);
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();

    assert!(hijacker.spawn(query_bytes, move |_| async move {
        let _ = rx.await;
    }));
    tokio::task::yield_now().await;

    drop(hijacker);

    // 被 abort 的任务会在运行时下一次轮询时 drop 其 Future。
    for _ in 0..16 {
        if weak.upgrade().is_none() {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert!(weak.upgrade().is_none());
    assert!(tx.is_closed());
}
```

## 代码审查清单

- [ ] 新增代码没有直接丢弃裸 `tokio::spawn` 的 `JoinHandle`（除非属于受连接表追踪且生命周期有界的独立转发会话）。
- [ ] 每个长期存活的 `JoinSet` 都通过 `try_join_next()` 或带 `if !tasks.is_empty()` 守卫的 `join_next()` 持续回收已完成任务。
- [ ] 动态派生子任务的地方设置了并发上限或背压机制，防止突发流量引发无界内存增长。
- [ ] 流或数据报对象持有的后台伴随任务使用 `AbortOnDropHandle`（或显式 `JoinSet` / `CancellationToken` 清理），丢弃对象不会泄漏任务。
- [ ] 单元测试验证了丢弃或关闭宿主组件时，在途子任务及其持有的引用会被释放。
