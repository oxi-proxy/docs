# Developer Guide

This section is organized into two tracks depending on how you work with [ClashRS](https://github.com/oxi-proxy/clash-rs):

1. **[Extensions & Integration](#extensions-and-integration)** — for developers extending ClashRS with custom WebAssembly outbound protocols, embedding the core into mobile/native apps via C FFI, or integrating external controllers and AI tools.
2. **[Core Contribution](#core-contribution)** — for Rust contributors working inside the `clash-rs` workspace (`clash-bin`, `clash-lib`, `clash-doc`, `clash-dns`, `clash-netstack`, and `clash-ffi`).

---

## Track 1: Extensions & Integration { #extensions-and-integration }

Build on top of ClashRS without modifying the core Rust codebase:

| Guide | Interface / Surface | What It Covers |
| --- | --- | --- |
| [WebAssembly Plugin Development](wasm-plugins.md) | `oxi-proxy:plugin@0.1.0` WIT (`Wasmtime`, WASI p2/p3) | Writing custom `.wasm` outbound protocols, `host` dialer imports, sandbox boundaries, lazy instantiation, trap restart, hot-reload semantics, and resource limits |
| [FFI & Mobile Integration](ffi-integration.md) | `clash-ffi` C ABI (`clash_start`, `clash_shutdown`, `clash_free_string`) | Embedding ClashRS in Android, iOS / iPadOS / tvOS (Apple XCFramework), macOS, and OpenHarmony apps, `fd://` TUN handoff, and pointer/panic safety |
| [REST API & Controller](../reference/api.md) | HTTP + WebSocket over TCP, UDS, or Windows Named Pipe | Runtime control, config hot reload (`PUT /configs`), proxy selection, latency tests, connection management, and live traffic/log streams |
| [MCP & AI Assistant](../guides/mcp.md) | Model Context Protocol (OAuth 2.1 + scoped tools) | Connecting AI assistants and automation agents safely to inspect traffic, diagnose rules, and manage ClashRS |

---

## Track 2: Core Contribution { #core-contribution }

!!! info "Target Toolchain & Runtime"
    ClashRS uses **Rust edition 2024** with Cargo resolver `3` and **Tokio** as its asynchronous runtime. Most core concurrency bugs in a proxy daemon stem from subtle interactions between `tokio::select!`, detached tasks, partial shutdowns during hot reload, and lossy error boundaries.

### Workspace Architecture & Request Lifecycle { #workspace-architecture }

The `clash-rs` workspace is split into six crates:

| Crate | Role | Key Lifecycle / Error Surface |
| --- | --- | --- |
| `clash-bin` | CLI executable entry point | Parses CLI flags, installs `SafePaths`, listens for OS signals, returns `anyhow::Result<()>` |
| `clash-lib` | Core proxy library (`app/`, `proxy/`, `config/`) | Owns `Error`, `Runner`, `RuntimeComponents`, `Dispatcher`, `Router`, `InboundManager`, `OutboundManager`, and protocol implementations |
| `clash-doc` | Configuration & API documentation / schema metadata helpers | Supports config doc generation and metadata validation |
| `clash-dns` | Local DNS server listeners (UDP/TCP/DoT/DoH/DoH3) | Exposes `watfaq_dns::DNSError` and listener futures driven by `DnsRunner` |
| `clash-netstack` | Userspace TCP/IP stack (`smoltcp`) for TUN | Provides packet streams/sinks consumed by `TunRunner` |
| `clash-ffi` | C ABI bindings for mobile & native hosts | Bridges `start_scaffold` / `shutdown` across `extern "C"` without unwinding panics |

At runtime, a proxied TCP stream or UDP session flows through `RuntimeComponents` as follows:

```text
Inbound (HTTP / SOCKS5 / Mixed / TProxy / Redir / Protocol Inbounds / TUN via clash-netstack)
  │  builds Session (source, destination, network, inbound metadata)
  ▼
Dispatcher (clash-lib/src/app/dispatcher/)
  ├──► DNS Resolver & Fake-IP (clash-lib/src/app/dns/, clash-dns)
  ├──► Router (clash-lib/src/app/router/) ──► matches rules / rule-providers
  └──► OutboundManager (clash-lib/src/app/outbound/)
         └──► Proxy Groups / Built-in Outbounds / WebAssembly Plugins ──► Remote Peer
```

`ApiRunner` (`clash-lib/src/app/api/`) runs alongside `RuntimeComponents` to serve the REST/WebSocket controller, MCP endpoints, and `PUT /configs` hot reloads.

### Engineering Guides { #engineering-guides }

| Topic | Primary Primitive / Reference | What It Covers |
| --- | --- | --- |
| [Cancellation Safety](cancellation-safety.md) | [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety) | Avoiding dropped bytes, lost messages, and deadlocks when futures are cancelled mid-poll |
| [Graceful Shutdown](graceful-shutdown.md) | [`CancellationToken`](https://docs.rs/tokio-util/latest/tokio_util/sync/struct.CancellationToken.html) | Coordinating process exit, FFI shutdown, and hot reloads without leaking sockets or routes |
| [Structured Concurrency](structured-concurrency.md) | [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) | Bounding task lifetimes, enforcing backpressure, and preventing orphaned background tasks |
| [Error Handling](error-handling.md) | `thiserror`, `anyhow`, `std::io::Error` | Choosing the right error type per layer, preserving error chains, and handling boundaries cleanly |

#### How These Four Practices Fit Together { #how-they-fit-together }

In ClashRS, a single inbound connection or subsystem lifecycle touches all four areas at once:

1. **Structured concurrency** gives every spawned task a clear owner (a `JoinSet`, an `AbortOnDropHandle`, a `Runner`, or an enclosing `select!`), so background work cannot outlive its subsystem.
2. **Graceful shutdown** propagates a `CancellationToken` hierarchy from `start` (invoked by `start_scaffold_with_overrides`) down to `ApiRunner`, `DnsRunner`, `InboundManager`, `TunRunner`, and provider fetchers so listeners release ports, pipes, and OS routes cleanly before a hot reload or exit completes.
3. **Cancellation safety** ensures that when a `tokio::select!` branch wins—whether it is a cancellation signal, a timer, or a peer message—the losing branches do not silently lose buffered packets, corrupt framing state, or leave locks/permits wedged.
4. **Error handling** keeps failures typed at library and data-plane boundaries, attaches context without duplicating logs, and turns transient peer or upstream errors into isolated session teardown instead of crashing the core.

### Contribution & AI-Assisted PR Rules { #contribution-rules }

- **PR scope**: Keep each PR focused on a single change. Open an issue to discuss large changes or new features before implementing them. Bug fixes should clearly explain how the issue was reproduced and verified.
- **AI-assisted contributions**: Using AI tools is allowed, but contributors must read and be able to explain every changed line, independently verify both the problem and the fix, and answer review questions directly. Unread or untested PRs may be closed.
- **Coding standards**:
    - Extend existing helpers and abstractions rather than duplicating logic, and remove replaced code in the same PR.
    - Avoid unused parameters and dead code.
    - Prefer a single `new` constructor (using an options struct when a type takes many arguments).
    - Never use `.unwrap()` or `.expect()`—including in tests (return `Result` from test functions and propagate with `?`).

### Local Verification Before Opening a PR { #local-verification }

Run formatting, lints, and tests from the `clash-rs` repository root before submitting changes:

```bash
cargo +nightly fmt --all --check
cargo clippy --workspace --all-features --all-targets
cargo test --all --all-features
```

!!! tip "Git Workflow"
    Never commit or push directly to `master`. Create a feature branch and open a pull request with focused tests covering both the happy path and cancellation/error paths.
