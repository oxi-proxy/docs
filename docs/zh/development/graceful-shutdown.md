# 优雅关闭（Graceful Shutdown）

在 ClashRS 中，优雅关闭不仅仅用于响应 `Ctrl+C` 或 `SIGTERM` 退出进程，同一套机制还直接支撑着：

- **配置热重载（`PUT /configs`）**：旧监听器、TUN 虚拟网卡、DNS 服务，以及（控制器配置变化时的）REST API 服务必须先停止并释放端口与系统路由，新实例才能无冲突地接管；
- **Provider 动态更新**：被移除或替换的动态入站监听器与本地文件监视器需要即时停止；
- **嵌入式与 FFI 生命周期**：`start_scaffold_instance` 与 [`clash-ffi`](ffi-integration.md) 的 `clash_shutdown()` 允许集成测试或移动端 VPN 扩展在不终止宿主进程的前提下干净停机。

ClashRS 以 [`tokio_util::sync::CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html) 作为协作式取消的核心原语。

## 三阶段关闭模型

每个长生命周期子系统都应遵循明确的三阶段关闭流程：

```text
1. 发信号（Signal） ──►  cancel_token.cancel()
2. 等排空（Drain）  ──►  await 任务 JoinHandle（必要时附带有限超时）
3. 清资源（Cleanup）──►  释放操作系统资源（路由表、WFP 策略、IPC 套接字、锁）
```

跳过第 2 阶段（调用 `cancel()` 后立即返回）是热重载偶发失败和 `EADDRINUSE` 端口冲突的常见根源——旧监听套接字或 TUN 网卡可能尚未真正关闭，新配置就已经尝试绑定。

## `CancellationToken` 层级树

`CancellationToken` 支持通过 `child_token()` 构成父子树：

- 取消**父令牌**会自动级联取消所有子令牌；
- 取消**子令牌**仅影响该子系统及其下属任务，不影响进程其他部分。

在 `clash-lib/src/lib.rs` 的 `start`（由 `start_scaffold_with_overrides` 调用）中，根 `shutdown_token` 会派生出 `stop_token = shutdown_token.child_token()`（在停机或重启时触发取消）用于控制 API 服务与重载循环；而 `create_components` 会为每代 `RuntimeComponents` 创建一个**独立的根令牌** `components_token`（取消 `stop_token` 不会直接级联取消组件监听器，而是由 `start` 在清理阶段显式停止当前组件）：

```text
shutdown_token（由 clash-bin 信号处理器、clash_lib::shutdown() 或调用方触发）
└── stop_token                （停机或重启时取消）
    ├── api_runner_token      （进程退出、重启或控制器配置变更时取消）
    └── reload_token          （停止重载循环，并为重载后的新 ApiRunner 派生子令牌）

components_token（每代 RuntimeComponents 由 create_components 独立创建的根令牌）
├── inbound_manager_token
└── dns_listener_token

tun_runner_token（TUN 转发的独立根令牌，由 start 显式调用 tun_runner.stop() 停止转发）
```

!!! tip "在早退路径上使用 `drop_guard()`"
    当某个任务或守卫结构体拥有一个“无论正常返回、提前 `?` 出错还是发生 panic 都必须取消”的 `CancellationToken` 时，可保存 `let _guard = token.clone().drop_guard();`，利用 `Drop` 自动触发 `cancel()`。

## ClashRS 组件关闭机制剖析

### 1. 顶层入口（`clash-lib/src/lib.rs` 与 `clash-ffi`）

ClashRS 提供两种生命周期接入方式：

- **进程全局模式（`start_scaffold` / `start_scaffold_with_overrides`）**：将根 `CancellationToken` 注册到全局静态 `SHUTDOWN_TOKEN`，从而支持其他线程通过 `clash_lib::shutdown()`（及 FFI `clash_shutdown()`）触发停机。`start` 本身**不会**注册 Ctrl+C / 信号监听——由 `clash-bin` 可执行程序监听系统信号（`Ctrl+C` / `SIGTERM`）并取消令牌，嵌入式宿主需要自行处理信号。`start` 内部仅等待令牌取消或重启请求：

    ```rust
    let restarting = tokio::select! {
        () = shutdown_token.cancelled() => false,
        () = process.restart_requested() => true,
    };
    ```

- **独立实例模式（`start_scaffold_instance`）**：直接返回 `(std::thread::JoinHandle<()>, CancellationToken)`，不接触全局注册表。编写集成测试或在单进程内嵌入多个实例时应优先采用该接口，避免实例间相互干扰。

### 2. `Runner` Trait

后台服务统一实现 `clash_lib::runner::Runner`（`clash-lib/src/runner.rs`）：

```rust
pub trait Runner: Send + Sync {
    /// Start running the runner in background.
    fn run_async(&self);
    /// Signal the runner to shutdown.
    fn shutdown(&self);
    /// Wait for the runner to finish.
    fn join(&self) -> BoxFuture<'_, Result<(), crate::Error>>;
}
```

以 `ApiRunner`（`clash-lib/src/app/api/runner.rs`）为例，它完整实现了“取消信号 + 等待任务退出”的闭环。注意 `run_async()` 通过 `futures::future::join(serve_tcp, serve_ipc)` 与 `cancellation_token.cancelled()` 共同 `select!`，避免某一个监听器失败时拖垮另一个监听器：

```rust
// 在 run_async() 内部：
let serve_tcp = async {
    if let Some(Err(e)) = OptionFuture::from(tcp_fut).await {
        error!("TCP API server failed: {e}");
    }
};
let serve_ipc = async {
    if let Some(Err(e)) = OptionFuture::from(ipc_fut).await {
        error!("IPC API server failed: {e}");
    }
};
tokio::select! {
    _ = futures::future::join(serve_tcp, serve_ipc) => {}
    _ = cancellation_token.cancelled() => info!("API server closed"),
}
// 将生成的 JoinHandle 存入 self.task_handle。

// 关闭与等待：
fn shutdown(&self) {
    info!("Shutting down API server");
    self.cancellation_token.cancel();
}

fn join(&self) -> BoxFuture<'_, Result<(), crate::Error>> {
    Box::pin(async move {
        let handle = self.task_handle.lock().unwrap().take();
        if let Some(h) = handle {
            let _ = h.await;
        }
        Ok(())
    })
}
```

当 `PUT /configs` 修改了控制器监听地址时，`lib.rs` 会先执行 `api_runner.shutdown(); let _ = api_runner.join().await;`，确保旧 TCP 端口或 Unix Domain Socket / Windows Named Pipe 彻底释放后再启动新实例。

### 3. 有序释放系统资源（`TunRunner`）

`clash-lib/src/proxy/tun/runner.rs` 将 TUN 生命周期建模为显式状态机 `TunState`（`Disabled`、`Stopped`、Windows 下的 `InstallingPolicy`、`Forwarding(ForwardingTask)`、`Stopping(ForwardingTask)` 与 `CleaningUp`），保证等待转发任务结束与清理系统路由严格有序且可抵御取消：

```rust
impl TunState {
    async fn stop(&mut self, cfg: &TunConfig) {
        // ... 若 Windows 正在安装 WFP 策略，先等待其完成 ...
        *self = match std::mem::replace(self, Self::Stopped) {
            Self::Forwarding(task) => {
                task.cancel.cancel();
                Self::Stopping(task)
            }
            state => state,
        };
        if let Self::Stopping(ForwardingTask {
            task,
            created,
            receiving,
            ..
        }) = self
        {
            let created = *created;
            if let Err(e) = task.await {
                error!("TUN task failed: {e}");
            }
            let receiving = receiving.take();
            self.begin_cleanup(cfg, created, receiving);
        }
        if let Self::CleaningUp(cleanup) = self {
            let _ = cleanup.await;
            *self = Self::Stopped;
        }
    }
}
```

其严格顺序如下：

1. `task.cancel.cancel()` 将状态从 `Forwarding` 推进到 `Stopping`，使 `run(...)` 中的 `tokio::select!` 退出，进而丢弃任务持有的 TUN 设备句柄、协议栈循环以及 Windows 下的 WFP `_policy` 守卫；
2. `task.await` 确保转发任务已经彻底释放上述句柄；
3. `begin_cleanup` 转入 `CleaningUp` 状态，并在 `tokio::task::spawn_blocking` 中执行 `routes::maybe_routes_clean_up`（以及 Windows 下的 Wintun 适配器移除等待）；清理句柄保存在 `TunState` 内，即便调用方中途被取消，后续 `stop()` 或 `start()` 仍会等待该清理完成。

### 4. 数据面会话的限时尽最大努力关闭

网络对端并不会总是及时响应关闭。关闭活跃代理流或 UDP 会话时，应为协议层收尾（如 TLS `close_notify` 或 TCP `FIN`）设置**较短的超时上限**，避免无响应的对端拖死停机或重载流程。

例如 `clash-lib/src/app/dispatcher/dispatcher_impl.rs` 在结束 UDP 出站会话时，会先立即丢弃 `remote_forwarder`（让后续数据包立刻触发重连），再给 `remote_w.close()` 一个 1 秒超时窗口：

```rust
drop(remote_forwarder);
tokio::spawn(async move {
    let _ = tokio::time::timeout(Duration::from_secs(1), remote_w.close()).await;
});
```

## 常见陷阱

!!! warning "避免空的 `join()` 实现"
    若某个 `Runner::join()` 不等待后台任务就直接返回 `Ok(())`（部分历史代码仍存在此类写法），调用方就无法确认监听端口是否已真正关闭。新增 `Runner` 或重构旧实现时，应保存 `JoinHandle` 或 `JoinSet`，并在 `join()` 中真正 `.await` 其完成。

!!! warning "优先使用协作式取消，而非盲目 `abort()`"
    调用 `JoinHandle::abort()` 会在下一个 `.await` 处直接丢弃任务，跳过循环之后的显式清理步骤。应始终以 `CancellationToken` 作为首选关闭信号，让循环自然退出并完成资源释放；仅在以下情况使用 `abort()`（或 `AbortOnDropHandle`）：

    - 纯响应式子任务，其 `Drop` 实现已覆盖全部必要清理；
    - 优雅关闭超时后的兜底措施。

- **热重载后未挂接父令牌**：在 `start` 或子系统构造中，需确认每代 `RuntimeComponents` 的令牌都正确派生自 `stop_token` / `shutdown_token`（或在主循环退出时显式调用 `stop_listeners()` / `tun_runner.stop()`），避免进程退出或重启时遗留后台监视器或监听器。
- **阻塞 Tokio 工作线程**：切勿在需要响应取消的任务中执行长耗时同步 I/O 或 `std::thread::sleep`，否则在阻塞返回前 `cancelled()` 永远不会被轮询。
- **遗漏文件监视器与定时轮询**：持有操作系统句柄的后台任务（如 `providers/fetcher.rs` 中的 `notify` 文件监视器）必须在 `select!` 中监听 `cancel_token.cancelled()`，并在退出时释放 watcher。

## 代码审查清单

- [ ] 新增的长生命周期循环都接收由父作用域 `child_token()` 派生的 `CancellationToken`，并在 `cancelled()` 触发时有序退出。
- [ ] `shutdown()` 与 `join()` 配合等待监听器与后台任务彻底退出，确保端口、IPC 路径与系统路由已经释放。
- [ ] 协议关闭 / 排空逻辑带有明确超时上限，不会被无响应的远端对端卡死。
- [ ] 进程退出与配置热重载两条路径均无任务泄漏或残留路由（尽量补充启动-停止或重载测试验证）。
