# 取消安全性（Cancellation Safety）

在异步 Rust 中，**取消一个 Future 本质上就是在它返回 `Poll::Ready` 之前将其 `drop`**。每当 `tokio::select!` 的其他分支先就绪、`tokio::time::timeout` 超时，或者任务被 `abort` 时，未完成的 Future 都会自动被丢弃。

如果一个 Future 在执行中途被丢弃（并在下一轮循环中重新发起调用）不会导致数据丢失、协议状态错乱或不变量被破坏，它就被称为**取消安全（cancellation safe）**的。

关于 Tokio 的权威定义及各 API 的具体保证，请参阅官方文档：[`tokio::select!` — Cancellation Safety](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety)。

## 为什么在 ClashRS 中格外重要

代理内核的大部分核心逻辑都运行在长生命周期的 `tokio::select!` 循环中：

- 双向转发本地与远端 UDP 数据包（`clash-lib/src/app/dispatcher/dispatcher_impl.rs`）；
- 同时监听本地文件变更 / 定时拉取与关闭信号（`clash-lib/src/app/remote_content_manager/providers/fetcher.rs`）；
- 将入站监听循环与 `CancellationToken` 竞速（`clash-lib/src/app/inbound/manager.rs`、`clash-lib/src/proxy/tun/runner.rs`）；
- 在 TLS、WebSocket、AnyTLS、Shadowsocks、VMess、VLESS 等连接上解析协议帧。

如果把一个**非取消安全**的 Future 直接创建在 `loop { tokio::select! { ... } }` 内部，只要另一个分支率先完成，该 Future 连同它已经读取但尚未交出的字节或内部进度就会一并被丢弃。

## 常见 Tokio 与 Futures 操作速查

| 操作 | 是否取消安全 | 说明与安全替代方案 |
| --- | --- | --- |
| `CancellationToken::cancelled()` | 是 | 可安全放入任意 `select!` 循环 |
| `tokio::sync::mpsc::Receiver::recv()` | 是 | 要么取出一项，要么保留在通道中 |
| `tokio::sync::broadcast::Receiver::recv()` | 是 | 就绪前不会推进读取游标 |
| `tokio::sync::watch::Receiver::changed()` | 是 | 重新调用会继续等待尚未观察到的更新 |
| `tokio::sync::oneshot::Receiver` | 是 | 丢弃后干净取消接收 |
| `tokio::net::TcpListener::accept()` | 是 | 可安全与关闭信号共同 `select!` |
| `tokio::net::UdpSocket::recv_from()` | 是 | 单个数据报要么完整读出，要么留在内核队列 |
| `tokio::io::AsyncReadExt::read()` / `read_buf()` | 是 | 原子地返回 `0..=n` 字节，不会在 Future 内部私藏未交出的数据 |
| `tokio::time::Interval::tick()` | 是 | 计时状态保存在 `Interval` 上而非 tick Future 中 |
| `futures::StreamExt::next()` | **取决于具体 Stream** | 仅当底层 `Stream` 本身取消安全时才安全（如 `mpsc` 封装流、数据报 `SplitStream`） |
| `tokio::io::AsyncReadExt::read_exact()` | **否** | 中途丢弃会永久丢失已读前缀字节；应改用外部 `BytesMut` 配合 `read_buf()` 或 `tokio_util::codec::Framed` |
| `tokio::io::AsyncWriteExt::write_all()` | **否** | 可能已向 socket 写入部分字节；应在 `select!` 外自行维护写入偏移 |
| `tokio::io::AsyncBufReadExt::read_line()` / `read_until()` | **否** | 中途取消可能导致已读取的部分行数据丢失或残留 |
| `tokio::sync::mpsc::Sender::send()` | **否** | 丢弃会丢失待发送元素或破坏队列公平性；应改用 `reserve()` / `try_send()` 或 `tokio_util::sync::PollSender` |
| `futures::SinkExt::send()` | **否** | 在 flush 阶段被取消可能丢失消息或残留未刷出缓冲 |
| 每次迭代重新创建的 `tokio::time::Sleep` | **常见陷阱** | 只要其他分支触发，超时就会被重置；应将单个 `Sleep` 固定（pin）在循环外 |

!!! warning "警惕在 `select!` 内跨 `.await` 持锁"
    避免在 `select!` 分支 Future 内部获取异步 `Mutex` / `RwLock` 并跨 `.await` 执行多步状态变更——一旦其他分支触发取消，半途中断很容易留下不一致的共享状态。

## ClashRS 中的常见模式

### 1. `select!` 分支头仅保留取消安全操作

在 `clash-lib/src/app/remote_content_manager/providers/fetcher.rs` 中，文件监听循环与定时拉取循环均只在 `select!` 分支条件里放入取消安全的 Future（`cancel_token.cancelled()`、`rx.recv()`、`ticker.tick()`）：

```rust
loop {
    tokio::select! {
        _ = cancel_token.cancelled() => break,
        _ = ticker.tick() => {
            Fetcher::<U, P>::run_update(
                inner.clone(),
                vehicle.clone(),
                parser.clone(),
                on_update.clone(),
                &name,
            )
            .await;
        }
    }
}
```

一旦 `ticker.tick()` 或 `rx.recv()` 胜出，处理块就会完整运行，不会被半途取消打断更新状态。若处理块内部的网络 I/O 在关闭时可能耗时过长，应为该 I/O 加上独立超时，或将 `cancel_token` 传入底层操作，而非直接从外部强行取消半变更状态。

### 2. 将长生命周期 Future 固定（`pin!`）在 `select!` 之外

当某个 Future 需要在多次事件之间持续推进，或在另一分支触发后继续等待完成时，应**在 `tokio::select!` 之外 `tokio::pin!`**，并在分支中轮询 `&mut fut`。

`clash-lib/src/app/dispatcher/dispatcher_impl.rs` 的 `dispatch_datagram` 即采用这种手法：当调用方仅丢弃 `close_sender`（而非显式发送关闭字节）时，任务会继续 `.await` 同一个 `forwarding` Future，而不会将其重置或提前取消：

```rust
let forwarding = self.datagram_session(sess, udp_inbound, None);
let (close_sender, close_receiver) = tokio::sync::oneshot::channel();
tokio::spawn(async move {
    tokio::pin!(forwarding);
    tokio::select! {
        () = &mut forwarding => {},
        signal = close_receiver => {
            if signal.is_err() {
                forwarding.await;
            }
        }
    }
});
```

循环内的空闲超时同理：在 `loop` **之前**构造 `let sleep = tokio::time::sleep(timeout); tokio::pin!(sleep);`，在 `select!` 中轮询 `&mut sleep`，仅当真正收到有效流量时调用 `sleep.as_mut().reset(Instant::now() + timeout)`。

### 3. 将读写缓冲外置，替代 `read_exact` / `write_all`

=== "在 `select!` 循环中不安全"

    ```rust
    // BUG：如果在读到 1 个字节后 `keepalive.tick()` 触发，
    // `read_exact` 被丢弃，已读的字节将永久丢失，后续帧全部错位！
    loop {
        let mut header = [0u8; 4];
        tokio::select! {
            res = stream.read_exact(&mut header) => {
                res?;
                handle_frame(header).await?;
            }
            _ = keepalive.tick() => {
                send_ping(&mut writer).await?;
            }
        }
    }
    ```

=== "安全：将状态保存在 Future 外部"

    ```rust
    let mut buf = BytesMut::with_capacity(4096);
    loop {
        tokio::select! {
            res = stream.read_buf(&mut buf) => {
                let n = res?;
                if n == 0 {
                    break; // EOF
                }
                while let Some(frame) = try_decode_frame(&mut buf)? {
                    handle_frame(frame).await?;
                }
            }
            _ = keepalive.tick() => {
                send_ping(&mut writer).await?;
            }
        }
    }
    ```

实现带帧边界的协议（如 Shadowsocks、VMess、VLESS、AnyTLS）时，应优先使用 `tokio_util::codec::Framed`（`Decoder` / `Encoder`）或在循环外持有 `BytesMut`，确保半包数据在取消后完好保留。

### 4. 在背压下不丢消息（`reserve` / `PollSender`）

当需要在接收数据与等待通道容量之间做 `select!` 时：

- **使用 `tokio::sync::mpsc::Sender`**：先等待取消安全的 `tx.reserve().await` 获取 `Permit`，随后用 `permit.send(item)` 同步投递。即便在等待期间被取消，`Permit` 被丢弃只会归还槽位，不会丢失业务消息。
- **基于 `mpsc::Sender` 实现 `futures::Sink`**：使用 `tokio_util::sync::PollSender`，这也是 ClashRS 在共享的 `ChannelDatagram` 适配器（`clash-lib/src/proxy/datagram/channel.rs`，供 `naive` 与 `tailscale` UDP 数据报共用）以及 `clash-lib/src/proxy/plugin/io.rs`、`clash-lib/src/proxy/wg/stack/tcp.rs` 中采用的方式。`PollSender` 在 `poll_ready` 阶段完成容量预留，避免 `start_send` 阻塞或丢包。

### 5. 留意 `select!` 分支体内的阻塞权衡

在 `clash-lib/src/app/dispatcher/dispatcher_impl.rs` 的 UDP NAT 转发循环中，`select!` 仅在分支头调用取消安全的 `remote_forwarder.recv()`（本地 → 远端）与 `remote_r.next()`（远端 → 本地）：

```rust
loop {
    tokio::select! {
        pkt = remote_forwarder.recv() => {
            let Some((mut packet, dest)) = pkt else { break };
            // ... 改写目标地址 ...
            if let Err(err) = remote_w.send(packet).await {
                // ...
            }
        }
        pkt = remote_r.next() => {
            let Some(mut packet) = pkt else { break };
            // ... 还原源地址 ...
            if let Err(err) = remote_receiver_w.send(packet).await {
                break;
            }
        }
    }
}
```

两个分支头都是取消安全的；而分支体内的 `send(packet).await` 不会被另一个分支取消。但需要注意其工程权衡：若某一方的 `Sink` 在背压下长时间阻塞，另一个方向的轮询也会随之暂停。如果业务要求双方向在高背压下完全独立推进，应拆分为两个独立任务，或配合预留槽位 / 非阻塞发送队列处理。

## 代码审查清单

合入包含 `tokio::select!` 或 `tokio::time::timeout` 的代码前，请逐项核对：

- [ ] `loop` 内 `select!` 的每个分支头 Future 都已确认取消安全，或已在循环外 `pin!` 并以 `&mut` 方式轮询。
- [ ] 没有在 `select!` 循环的每次迭代中重新构造 `read_exact`、`write_all`、`read_line` 或 `SinkExt::send`。
- [ ] 用作循环内超时的 `tokio::time::Sleep` 已固定在循环外并显式 `reset`。
- [ ] 参与 `select!` 的通道发送使用了 `reserve()`、`try_send()` 或 `PollSender`，而非直接丢弃未完成的 `send(item)`。
- [ ] 跨 `.await` 变更共享状态的代码，在任意 `.await` 处被丢弃后仍保持合法不变量。
