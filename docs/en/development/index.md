# Developer Guide

This section documents the engineering conventions used across the [ClashRS](https://github.com/oxi-proxy/clash-rs) workspace (`clash-bin`, `clash-lib`, `clash-doc`, `clash-ffi`, `clash-dns`, and `clash-netstack`). It focuses on the concurrency, lifecycle, and error-handling practices that keep a long-running, multi-protocol async proxy core predictable under high load, hot configuration reloads, and cross-platform shutdowns.

!!! info "Target Toolchain & Runtime"
    ClashRS uses **Rust edition 2024** with Cargo resolver `3` and **Tokio** as its asynchronous runtime. Most core concurrency bugs in a proxy daemon stem from subtle interactions between `tokio::select!`, detached tasks, partial shutdowns during hot reload, and lossy error boundaries.

## Core Topics

| Topic | Primary Primitive / Reference | What It Covers |
| --- | --- | --- |
| [Cancellation Safety](cancellation-safety.md) | [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety) | Avoiding dropped bytes, lost messages, and deadlocks when futures are cancelled mid-poll |
| [Graceful Shutdown](graceful-shutdown.md) | [`CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html) | Coordinating process exit, FFI shutdown, and hot reloads without leaking sockets or routes |
| [Structured Concurrency](structured-concurrency.md) | [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) | Bounding task lifetimes, enforcing backpressure, and preventing orphaned background tasks |
| [Error Handling](error-handling.md) | `thiserror`, `anyhow`, `std::io::Error` | Choosing the right error type per layer, preserving error chains, and handling boundaries cleanly |

## How These Four Practices Fit Together

In ClashRS, a single inbound connection or subsystem lifecycle touches all four areas at once:

1. **Structured concurrency** gives every spawned task a clear owner (a `JoinSet`, an `AbortOnDropHandle`, a `Runner`, or an enclosing `select!`), so background work cannot outlive its subsystem.
2. **Graceful shutdown** propagates a `CancellationToken` hierarchy from `start` (invoked by `start_scaffold_with_overrides`) down to `ApiRunner`, `DnsRunner`, `InboundManager`, `TunRunner`, and provider fetchers so listeners release ports, pipes, and OS routes cleanly before a hot reload or exit completes.
3. **Cancellation safety** ensures that when a `tokio::select!` branch wins—whether it is a cancellation signal, a timer, or a peer message—the losing branches do not silently lose buffered packets, corrupt framing state, or leave locks/permits wedged.
4. **Error handling** keeps failures typed at library and data-plane boundaries, attaches context without duplicating logs, and turns transient peer or upstream errors into isolated session teardown instead of crashing the core.

## Workspace Map

| Crate | Role | Key Lifecycle / Error Surface |
| --- | --- | --- |
| `clash-bin` | CLI executable entry point | Parses CLI flags, installs `SafePaths`, returns `anyhow::Result<()>` |
| `clash-lib` | Core proxy library (`app/`, `proxy/`, `config/`) | Owns `Error`, `Runner`, `RuntimeComponents`, `Dispatcher`, inbounds, and outbounds |
| `clash-doc` | Configuration & API documentation / schema metadata helpers | Supports config doc generation and metadata validation |
| `clash-dns` | Local DNS server listeners (UDP/TCP/DoT/DoH/DoH3) | Exposes `watfaq_dns::DNSError` and listener futures driven by `DnsRunner` |
| `clash-netstack` | Userspace TCP/IP stack (`smoltcp`) for TUN | Provides packet streams/sinks consumed by `TunRunner` |
| `clash-ffi` | C ABI bindings for mobile clients (Android / iOS) | Bridges `start_scaffold` / `shutdown` across FFI without unwinding panics |

## Contribution & AI-Assisted PR Rules

- **PR scope**: Keep each PR focused on a single change. Open an issue to discuss large changes or new features before implementing them. Bug fixes should clearly explain how the issue was reproduced and verified.
- **AI-assisted contributions**: Using AI tools is allowed, but contributors must read and be able to explain every changed line, independently verify both the problem and the fix, and answer review questions directly. Unread or untested PRs may be closed.
- **Coding standards**:
  - Extend existing helpers and abstractions rather than duplicating logic, and remove replaced code in the same PR.
  - Avoid unused parameters and dead code.
  - Prefer a single `new` constructor (using an options struct when a type takes many arguments).
  - Never use `.unwrap()` or `.expect()`—including in tests (return `Result` from test functions and propagate with `?`).

## Local Verification Before Opening a PR

Run formatting, lints, and tests from the `clash-rs` repository root before submitting changes:

```bash
cargo +nightly fmt --all --check
cargo clippy --workspace --all-features --all-targets
cargo test --all --all-features
```

!!! tip "Git Workflow"
    Never commit or push directly to `master`. Create a feature branch and open a pull request with focused tests covering both the happy path and cancellation/error paths.
