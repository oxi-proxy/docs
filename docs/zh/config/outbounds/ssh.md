# SSH 出站（`type: ssh`）

- **编译特性**：`ssh`（默认 `standard` 构建已启用）。
- **UDP**：不支持（`false`）。
- 使用 **`connect-via`** 可经前置代理建立到 SSH 服务器的 TCP 连接。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `username` | `string` | 是 | — | SSH 登录用户名。 |
| `password` | `string` | 否 | 无 | 密码认证凭据。 |
| `private-key` | `string` | 否 | 无 | 若包含 `"PRIVATE KEY"` 视为内联私钥，否则视为文件路径（支持 `~` 展开为用户主目录）。 |
| `private-key-passphrase` | `string` | 否 | 无 | 加密私钥的解密口令。 |
| `host-key` | `list[string]` | 否 | 无 | 用于固定校验服务端主机密钥的 OpenSSH 公钥列表；为空/省略时不校验主机密钥。 |
| `host-key-algorithms` | `list[string]` | 否 | 无 | 支持 `ssh-ed25519`（`ed25519`）、`rsa-sha2-256`、`rsa-sha2-512`、`ssh-rsa`（`rsa`）、`ecdsa-sha2-nistp256`、`ecdsa-sha2-nistp384`、`ecdsa-sha2-nistp521`。 |
| `totp-opt` | map | 否 | 无 | 用于 keyboard-interactive 动态码认证：<br>- `otp-auth: "<BASE32_SECRET>"`（RFC 6238 默认参数）；或<br>- `common: { secret, screw, step, digits, algorithm }`（`algorithm`：`SHA1` \| `SHA256` \| `SHA512`）。 |

## 配置示例

```yaml
proxies:
  - name: ssh-bastion
    type: ssh
    server: ssh.example.com
    port: 22
    username: ops
    private-key: ~/.ssh/id_ed25519
    host-key:
      - "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExampleKeyData..."
    totp-opt:
      otp-auth: "JBSWY3DPEHPK3PXP"
```
