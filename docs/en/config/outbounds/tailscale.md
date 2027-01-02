# Tailscale Outbound (`type: tailscale`)

Integrates directly into a Tailscale tailnet or self-hosted Headscale coordination server as a userspace node.

For a complete setup, see [Reach Your Home Network with Tailscale](../../guides/home-network.md).

- **Feature**: `tailscale` (enabled in `standard` / default builds).
- **UDP**: Always enabled.
- **`connect-via`**: Not supported (does not use `CommonConfigOptions`).

## Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name` | `string` | Yes | — | Unique proxy name. |
| `auth-key` | `string` | No | `None` | Tailscale / Headscale pre-authentication key. |
| `hostname` | `string` | No | `None` | Requested tailnet hostname. |
| `state-dir` | `string` | No | `None` | Directory for persisting `<state-dir>/tailscale_state.json` (relative to config directory). If unset with `ephemeral: false`, state lives in memory only with a warning. |
| `control-url` | `string` | No | Official Tailscale control plane | Custom coordination server URL (e.g. Headscale). |
| `client-name` | `string` | No | `"clash-rs"` | Client identifier reported to the control server. |
| `ephemeral` | `bool` | No | `false` | Register as an ephemeral node (ignores `state-dir` persistence). |

## Self-hosted Headscale

- **HTTPS is required**, with a certificate from a public CA. Plain HTTP and self-signed certificates do not work.
- **Give nodes both IPv4 and IPv6 addresses**: set `prefixes.v4` and `prefixes.v6` in the Headscale config. With only one of them, ClashRS cannot connect.

## Example

```yaml
proxies:
  - name: tailnet
    type: tailscale
    auth-key: "tskey-auth-REPLACE_ME"
    hostname: clash-rs-node
    state-dir: tailscale-state
    control-url: "https://headscale.example.com"
    ephemeral: false
```
