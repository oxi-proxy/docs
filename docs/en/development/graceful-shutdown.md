# Graceful Shutdown

Graceful shutdown in ClashRS is not only about exiting cleanly on `Ctrl+C` or `SIGTERM`. The same machinery drives:

- **Hot configuration reloads** (`PUT /configs` via the REST API), where old listeners, TUN devices, DNS servers, and (when controller settings change) the API server must stop and release their ports/routes before replacements bind.
- **Provider updates**, where dynamically loaded inbound listeners and file watchers are stopped when removed or replaced.
- **Embedded & FFI lifecycles** (`start_scaffold_instance` and `clash_shutdown` in [`clash-ffi`](ffi-integration.md)), where multiple test instances or mobile VPN extensions must tear down cleanly without terminating the host process.

ClashRS standardizes cooperative cancellation around [`tokio_util::sync::CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html).

## The Three-Phase Shutdown Model

Every long-running subsystem should follow three explicit phases:

```text
1. Signal   ──►  cancel_token.cancel()
2. Drain    ──►  await task JoinHandle(s) (with a bounded timeout if needed)
3. Cleanup  ──►  release OS resources (routes, WFP policies, IPC sockets, locks)
```

Skipping phase 2 (returning immediately after calling `cancel()`) is a frequent source of flaky reloads and `EADDRINUSE` errors, because the old listener socket or TUN interface may still be open when the new configuration starts.

## `CancellationToken` Hierarchy

`CancellationToken` supports parent–child trees via `child_token()`:

- Cancelling a **parent** token automatically cancels all descendants.
- Cancelling a **child** token affects only that subsystem and its children, leaving the rest of the process running.

In `clash-lib/src/lib.rs`, `start` (invoked by `start_scaffold_with_overrides`) receives a root `shutdown_token`, derives `stop_token = shutdown_token.child_token()` (cancelled on either shutdown or restart) for the API server and reload loop, while `create_components` creates a **separate root** `components_token` for each `RuntimeComponents` generation (cancelling `stop_token` does not directly cancel component listeners; `start` explicitly stops the active components during cleanup):

```text
shutdown_token  (cancelled by clash-bin signal handler, clash_lib::shutdown(), or caller)
└── stop_token                (cancelled on shutdown OR restart)
    ├── api_runner_token      (cancelled on exit, restart, or controller reload)
    └── reload_token          (stops reload loop; derives replacement ApiRunner tokens)

components_token  (separate root created per RuntimeComponents generation by create_components)
├── inbound_manager_token
└── dns_listener_token

tun_runner_token  (separate root for TUN forwarding, stopped explicitly by start via tun_runner.stop())
```

!!! tip "Use `drop_guard()` on Early-Exit Ownership Paths"
    If a task or guard struct owns a `CancellationToken` that must always be cancelled when the owner exits (including on `?` early returns or panics), store `let _guard = token.clone().drop_guard();`. Dropping the guard calls `cancel()` automatically.

## How ClashRS Components Shut Down

### 1. Entry Points (`clash-lib/src/lib.rs` & `clash-ffi`)

ClashRS exposes two lifecycle styles:

- **Process-global (`start_scaffold` / `start_scaffold_with_overrides`)**: Registers the root `CancellationToken` in the static `SHUTDOWN_TOKEN` registry so `clash_lib::shutdown()` (and FFI `clash_shutdown()`) can cancel it from another thread. `start` itself does **not** install a Ctrl+C / signal listener—the `clash-bin` binary handles OS signals (`Ctrl+C` / `SIGTERM`) and cancels the token, and embedded hosts must handle signals themselves. Inside `start`, the main loop simply awaits either cancellation or a restart request:

    ```rust
    let restarting = tokio::select! {
        () = shutdown_token.cancelled() => false,
        () = process.restart_requested() => true,
    };
    ```

- **Instance-scoped (`start_scaffold_instance`)**: Returns `(std::thread::JoinHandle<()>, CancellationToken)` without touching the global registry. Prefer this in integration tests and multi-instance embedding so instances never interfere with each other.

### 2. The `Runner` Trait

Background services implement `clash_lib::runner::Runner` (`clash-lib/src/runner.rs`):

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

Compare how `ApiRunner` (`clash-lib/src/app/api/runner.rs`) implements the full signal-and-join lifecycle. Notice that `serve_tcp` and `serve_ipc` are combined with `futures::future::join` inside `tokio::select!` alongside `cancellation_token.cancelled()`, so one listener failing leaves the other running rather than tearing down both:

```rust
// Inside run_async():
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
// Store `JoinHandle` in `self.task_handle`.

// On shutdown & join:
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

When `PUT /configs` changes controller settings, `lib.rs` calls `api_runner.shutdown(); let _ = api_runner.join().await;` before starting the new `ApiRunner`, guaranteeing the previous TCP listener or Unix/Named-Pipe IPC endpoint has stopped.

### 3. Ordered OS Resource Teardown (`TunRunner`)

`clash-lib/src/proxy/tun/runner.rs` models the TUN lifecycle as an explicit `TunState` state machine (`Disabled`, `Stopped`, `InstallingPolicy` on Windows, `Forwarding(ForwardingTask)`, `Stopping(ForwardingTask)`, and `CleaningUp`) so waiting for the forwarding task and cleaning up OS routes remain strictly ordered and cancellation-resilient:

```rust
impl TunState {
    async fn stop(&mut self, cfg: &TunConfig) {
        // ... finish any in-flight Windows WFP policy install ...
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

Notice the strict ordering:

1. `task.cancel.cancel()` transitions `Forwarding` → `Stopping` and exits the `tokio::select!` inside `run(...)`, dropping the TUN device handle, netstack loops, and Windows WFP `_policy` guard owned by the task.
2. `task.await` waits until the task has actually dropped those handles.
3. `begin_cleanup` transitions to `CleaningUp` and runs `routes::maybe_routes_clean_up` (plus Wintun adapter removal wait on Windows) inside `tokio::task::spawn_blocking`, keeping the cleanup handle in `TunState` so another `stop()` or `start()` still awaits it even if the caller is cancelled.

### 4. Bounded Best-Effort Close on Data-Plane Sessions

Not every peer closes cleanly on demand. When closing an active proxy stream or UDP session, give protocol-level teardown (such as TLS `close_notify` or TCP `FIN`) a **short, bounded timeout** so a black-holed peer cannot stall shutdown forever.

For example, `clash-lib/src/app/dispatcher/dispatcher_impl.rs` closes the inbound receiver immediately so new packets reconnect right away, and gives the outbound sink a 1-second timeout to send its closing frame:

```rust
drop(remote_forwarder);
tokio::spawn(async move {
    let _ = tokio::time::timeout(Duration::from_secs(1), remote_w.close()).await;
});
```

## Common Pitfalls to Avoid

!!! warning "Empty `join()` Implementations"
    If a `Runner::join()` returns `Ok(())` immediately without awaiting its spawned task(s)—as some legacy runners still do—callers cannot tell when sockets have actually been closed. New runners (and refactors of existing ones) should store their `JoinHandle` or `JoinSet` and await completion in `join()`.

!!! warning "Prefer Cooperative Cancellation Over Blind `abort()`"
    Calling `JoinHandle::abort()` drops a task at its next `.await` point without running explicit post-loop cleanup code. Use `CancellationToken` as the primary shutdown signal so loops can break cleanly, flush or close handles, and exit normally. Reserve `abort()` (or `AbortOnDropHandle`) for:

    - Purely reactive tasks whose `Drop` implementation already performs all required cleanup.
    - A fallback **after** a graceful shutdown timeout expires.

- **Unlinked tokens during reload**: In `start`, verify that newly created `RuntimeComponents` derive their token from the active `stop_token` / `shutdown_token` (or are explicitly stopped when `start` exits) so process shutdown or restart does not leave background watchers or listeners alive.
- **Non-async blockers**: Never block a Tokio worker thread with long synchronous I/O or `std::thread::sleep` in a shutdown-sensitive task; cancelled tokens will never be polled until the blocking call returns.
- **Forgetting `Fetcher` / watcher tasks**: Background tasks holding OS handles (such as `notify` file watchers in `providers/fetcher.rs`) must select on `cancel_token.cancelled()` and drop the watcher on exit.

## Review Checklist

- [ ] Every new long-lived loop accepts a `CancellationToken` (derived via `child_token()` from its parent scope) and breaks cleanly when `cancelled()` resolves.
- [ ] `shutdown()` + `join()` waits for listeners and tasks to release ports, IPC paths, and OS routes before returning.
- [ ] Protocol close / drain steps use a bounded timeout so an unresponsive remote peer cannot hang shutdown or config reload.
- [ ] Process shutdown and hot-reload paths both leave zero leaked tasks or stale OS routes (verify with a targeted start-and-stop or reload test).
