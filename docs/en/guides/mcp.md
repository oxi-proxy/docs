# MCP & AI Assistant

ClashRS includes a [Model Context Protocol](https://modelcontextprotocol.io/) (MCP) server, so AI agents such as Claude Code can inspect and control a running core: explain how a destination is routed, look at failed connections, suggest rules, switch nodes and more. The built-in dashboard also has an **AI Assistant** page that chats with a model of your choice through the same tools.

The server is served by the external controller at `/mcp`. It speaks MCP protocol version `2026-07-28` (stateless Streamable HTTP) and still answers clients on older versions.

## Enabling

MCP is compiled into the default (`standard`) build and is on whenever `external-controller` or `external-controller-ipc` is set. To turn it off:

```yaml
mcp:
  enable: false
```

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `mcp.enable` | `bool` | `true` | Serve MCP at `/mcp` on the external controller, plus the OAuth endpoints agents use to sign in. |

There is no separate listener: MCP is served on the controller's own TCP and IPC listeners. Over IPC, `/mcp` relies on OS permissions like the rest of the API; agent sign-in and the dashboard need the TCP listener. Authorized agents are saved in `mcp.yaml` in the working directory (`-d`), together with the key that signs their tokens. The file is created when the first agent is authorized (mode `0600` on Unix). To revoke an agent, use **Settings → MCP** or the API below; to revoke every agent at once, stop ClashRS, delete the file and start it again. Deleting it while ClashRS runs has no effect, and the next sign-in writes it back.

## Who Can Call `/mcp`

| Caller | How it authenticates | Where from |
| --- | --- | --- |
| Dashboards and scripts | `Authorization: Bearer <secret>` with the controller `secret`; full access | Anywhere the controller listens |
| AI agents (Claude Code, other MCP clients) | OAuth 2.1 access token, after you approve the agent in the browser | This machine only: the request must use a `localhost`, `127.0.0.1` or `[::1]` host |
| Anyone, when no `secret` is set | No authentication; full access, including write and admin tools | This machine only, and only native clients or pages served from a loopback address; a controller without a secret cannot bind a non-loopback address |

The OAuth endpoints (`/.well-known/oauth-protected-resource[/mcp]`, `/.well-known/oauth-authorization-server`, `/.well-known/openid-configuration`, `/oauth/authorize`, `/oauth/token`) skip the controller secret check. They, and `/mcp` calls with an OAuth token, need a loopback peer and `Host`, and reject a browser `Origin` that is not a loopback address. The consent page (`/oauth/authorize`) accepts only its own origin.

## Connecting an AI Agent

Point the agent at the controller's `/mcp` URL on this machine. For Claude Code:

```sh
claude mcp add --transport http clash-rs http://127.0.0.1:9090/mcp
```

When the controller has a `secret`, the agent opens an approval page served by ClashRS on first use. Without a `secret`, local agents connect with full access and skip this page; set a `secret` if you want to approve agents and limit their access.

1. The page shows the agent's name and the site its metadata came from.
2. Choose the access to grant. Read access is always included. **Write** and **admin** appear only when the agent asks for them: write is checked by default (uncheck it for read-only), admin is not.
3. Enter the controller `secret` (when one is set) and approve. After five wrong secrets in a minute the page refuses further attempts for a while.

Agents register with [Client ID Metadata Documents](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/): the client ID is an HTTPS URL that ClashRS fetches. There is no dynamic registration and nothing to pre-register. ClashRS fetches these documents from public addresses only, and connects to the exact address it checked.

| Scope | Allows |
| --- | --- |
| `clash:read` | Every read-only tool |
| `clash:write` | Changes that are easy to undo: select a node, change mode, close connections, flush DNS, change runtime settings, update providers |
| `clash:admin` | Disruptive changes: reload the config, restart, download new geo databases |

Calling a tool without its scope returns `403` with `insufficient_scope`, and the agent can ask you for more access. This needs a client that sends the `Mcp-Method` and `Mcp-Name` headers (protocol `2026-07-28`); older clients, and a probe `url` without write, get a tool error instead. Access tokens last one hour; refresh tokens last 30 days and rotate on every use. Reusing an old refresh token revokes the agent.

### Managing Authorized Agents

The dashboard lists authorized agents under **Settings → MCP**, with the last time each was used, and can revoke them. The same is available through the API with the controller secret:

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/mcp/clients` | List authorized agents as `{"clients": [...]}`, each with `id`, `clientId`, `clientName`, `scope`, `createdAt` and `lastUsed` (Unix seconds; `null` until first use). |
| `DELETE` | `/mcp/clients/{id}` | Revoke an agent. Returns `204`, or `404` if unknown. |

## Tools

Each tool declares `readOnlyHint`; admin tools set `destructiveHint: true`, so clients can ask before running them.

| Tool | Scope | Description |
| --- | --- | --- |
| `get_status` | read | Version, run mode, traffic totals and rates, memory, connection count |
| `list_proxies` | read | Proxy groups with their current selection, or the members of one group |
| `test_delay` | read | Latency through a proxy or group. Passing any `url`, even the default, needs write; omit it for a read-only test |
| `test_group_members` | read | Latency of every member of a group. Passing any `url`, even the default, needs write; omit it for a read-only test |
| `list_rules` | read | Routing rules in match order |
| `explain_route` | read | How a destination would be routed: mode, matching rule, target and the chain each group selects. Does not open a connection |
| `list_connections` | read | Active connections with their rule and chain |
| `get_flows` | read | Top destinations by traffic |
| `dns_query` | read | Resolve a domain with the ClashRS resolver |
| `get_config` | read | Current general settings |
| `get_recent_logs` | read | Recent log lines (the last 1000 are kept; 100 by default), filtered by level or text |
| `list_proxy_providers`, `healthcheck_proxy_provider` | read | Proxy providers (subscriptions) and their health |
| `list_rule_providers`, `match_rule_provider` | read | Rule providers, and whether a domain or IP is in one |
| `list_connection_failures` | read | Recent failed outbound connects: destination, outbound, rule and error |
| `suggest_rules` | read | Rule suggestions from recent failures (below) |
| `audit_config` | read | Config check-up (below) |
| `check_leaks` | read | DNS and routing leak checks (below) |
| `select_proxy`, `set_mode`, `close_connections`, `flush_dns_cache` | write | Switch proxy or mode, close connections, flush DNS cache |
| `update_config`, `update_proxy_provider`, `update_rule_provider` | write | Runtime config patch (`update_config` is not written to the config file) and provider refreshes |
| `reload_config`, `restart`, `update_geo_databases` | admin | Reload from a file or YAML text, restart the process, refresh geo databases |

!!! note "Local process privacy"
    To avoid exposing local process details to AI models, MCP read tools omit `metadata.process` and `metadata.processPath` from `list_connections`, and redact `PROCESS-NAME` / `PROCESS-PATH` rule payloads (including inside `AND`/`OR`/`NOT` composites) to `""` across `list_rules`, `explain_route`, `list_connections`, `get_flows`, `list_connection_failures`, and `suggest_rules`.

### Rule Suggestions

ClashRS keeps the last 512 failed outbound connects, TCP and UDP. `suggest_rules` groups them, together with connections that sent data but never received any, by domain suffix and outbound. It returns `DOMAIN-SUFFIX` or `IP-CIDR` rule lines, the target to send them to (a proxy group for traffic that fails through DIRECT, DIRECT for traffic that fails through a proxy), and the index of the rule to insert them above. With `verify: true` it opens one test connection through DIRECT and one through the proxy group, without touching proxy health or delay history.

Suggestions are never applied automatically, and no MCP tool edits the config file: add them to the config and reload. An agent with its own file access, such as Claude Code, can edit the file and call `reload_config` with admin access.

### Config Check-up and Leak Checks

`audit_config` checks the loaded configuration and returns findings, each with a severity (`high`, `medium`, `low`, `info`), an explanation and a suggested fix:

- **Security:** HTTP/SOCKS/mixed listeners open to the LAN without `authentication`, a short secret on a network-facing controller, CORS `*`.
- **Rules:** no final `MATCH`, rules after `MATCH`, duplicates, and rules hidden by an earlier `DOMAIN-SUFFIX` or `IP-CIDR`.
- **Proxy groups:** empty or unused groups, health checks more often than every 60 seconds, automatic groups with one member.
- **DNS and TUN:** TUN without DNS or DNS hijack, TUN that routes nothing, strict route off, `ipv6` and `dns.ipv6` set differently.

`check_leaks` looks for traffic that escapes the proxy:

- `GEOIP` and `IP-CIDR` rules without `no-resolve`, which make ClashRS look up domains that a later rule proxies with its configured nameservers first.
- Plain-text nameservers whose queries go out directly. It follows `#proxy` through group selections and, with `dns.respect-rules`, the rule each server matches.
- DNS queries that TUN does not answer, and IPv6 that may bypass TUN on a machine with a global IPv6 address.

With `probe: true` it also compares the public IP seen through DIRECT and through the proxy, using `api.ipify.org`. Without `via`, the proxy is the final `MATCH` target in rule mode and `GLOBAL` in global mode; in direct mode there is nothing to compare, so the comparison reports an error unless you pass `via`. It also shows which resolver reaches authoritative DNS, using `whoami.akamai.net`. Neither tool changes anything.

## AI Assistant in the Dashboard

Open **AI Assistant** in the dashboard's top bar. The page runs a chat in your browser and lets the model use the MCP tools above, with the controller secret. Any tool that is not read-only, and any latency test given its own URL, waits for you to click **Allow** or **Decline**.

Choose the model under the settings button on the page:

| Provider | Base URL | Notes |
| --- | --- | --- |
| Anthropic | Empty for `https://api.anthropic.com`, or a compatible relay | Claude Opus 5.5 by default; Sonnet 5.5 and Haiku 5.5 are suggested, and any model name is accepted |
| OpenAI-compatible | Any Chat Completions endpoint, e.g. `https://api.openai.com/v1`, DeepSeek, OpenRouter, `http://127.0.0.1:11434/v1` (Ollama), LM Studio | The model must support tool (function) calling. The key may be empty for local servers |

- Requests go **from the browser straight to the provider**; ClashRS does not proxy them. The endpoint must allow browser requests (CORS). Local servers usually need it enabled, for example `OLLAMA_ORIGINS` for Ollama.
- API keys are stored in plain text in the browser's local storage and sent only to the configured endpoint; don't save one in a shared browser.
- Tool results, such as connection hosts, DNS answers and logs, are sent to the model provider as part of the chat.
- The page needs MCP on the core; if `mcp.enable: false` is set, it says so.
