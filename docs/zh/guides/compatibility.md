# Mihomo 兼容与迁移

ClashRS 可作为 Mihomo 的替代内核用于支持 ClashRS 的启动器（如 [Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu)、[Clash Macaron](../quick-start/gui.md#clash-macaron) 或 [Clash Verge Rev 兼容适配分支](../quick-start/gui.md#clash-verge-rev)），并以最小改造成本加载大多数现有 Mihomo 配置文件。

!!! note "安全路径在两种模式下均默认生效"
    无论普通模式还是兼容模式，ClashRS 默认均将配置文件引用的外部路径限定在工作目录（`-d`）以内。关于 `SAFE_PATHS` 与符号链接规则，请参阅 [安全模型与安全路径](security.md#safe-paths)。

## Mihomo 兼容模式

需要与 Mihomo 共享数据目录和 GeoData 文件时，启用兼容模式：

=== "命令行参数"

    ```bash
    clash-rs --compatibility -d ./profiles -f config.yaml
    ```

    该命令加载 `./profiles/config.yaml`，并将 `./profiles` 设为进程工作目录（省略 `-d` 时使用当前目录）。

=== "环境变量"

    若启动器命令行固定，可在内核进程环境中设置：

    ```bash
    CLASH_RS_COMPATIBILITY_MODE=1   # 或 "true"（不区分大小写）
    ```

    如需关闭，移除该环境变量并去掉 `--compatibility` 后重启内核。

### 兼容模式带来的变化

1. **自动补全 GeoData 默认路径**（仅在 YAML 中未显式设置时生效，配置热重载后持续保留，并受 [安全路径](security.md#safe-paths) 约束）：

    | YAML 字段 | 兼容模式默认值 |
    | --- | --- |
    | `mmdb` | `Country.mmdb` |
    | `geosite` | `geosite.dat` |

2. **独立代理选择缓存文件**：
    - 开启 `profile.store-selected: true` 时，兼容模式读写 **`clash-rs-cache.db`**（普通模式使用 `cache.db`），避免与 Mihomo 互相覆盖缓存。
    - 热重载配置时会保持启动时选定的缓存文件名。

3. **兼容单短横线 IPC 参数**：
    - 命令行解析前会自动将 `-ext-ctl-unix` / `-ext-ctl-pipe` 规范化为 `--ext-ctl-unix` / `--ext-ctl-pipe`。

---

## 从 Mihomo 迁移常见差异速查

| Mihomo 特性 / 字段 | ClashRS 对应写法或现状 |
| --- | --- |
| `fwmark` | 请使用 `routing-mark` |
| `tun.inet4-address` / `tun.inet6-address` | 请使用 `tun.gateway` / `tun.gateway-v6` |
| `tun.auto-redirect: true`（Linux） | 当 `tun.enable: true` 时报错拒绝；请使用 `auto-route: true`（默认）配合 `so-mark` 与 `route-table` |
| `dns.enhanced-mode: redir-host` | 不支持（无操作）；请改用 `fake-ip` 或 `normal` |
| `dns.nameserver: ["system"]` | v0.14.1 起**已支持**，iOS 与 Android 除外（会跳过） |
| `dns.nameserver-policy` | **已支持**（支持单个上游或上游列表、逗号分隔多域名、`rule-set:` 键，按配置顺序匹配） |
| `hosts` 的值 | **已支持**（单个 IP、IP 列表或另一个域名） |
| `mmdb`（`geoip.metadb`） | **已支持**（同时兼容 MaxMind `geoip2::Country` 与 Mihomo `geoip.metadb`，含服务标签） |
| `proxies[].type: http / snell / ssr` | 不支持（YAML 解析报错） |
| `hysteria2`（`skip-cert-verify`、`up`/`down`） | `skip-cert-verify` 默认 `false`；`up`/`down` 支持 Mihomo 带宽字符串，按 `up > 0` 与 `Hysteria-CC-RX` 协商 Brutal 或保持 BBR（见[Hysteria2](../config/outbounds/hysteria2.md)）。 |
| `vmess` 省略 `cipher` | 需显式指定 `cipher: auto`（或具体算法） |
| `http` Provider 的 `header` | **已支持**，适用于 `proxy-providers`、`rule-providers` 与 `inbound-providers` |
| `proxy-groups` 的 `filter` / `include-all` | 未实现 |
| 规则 `FINAL`、`SUB-RULE`、`UID` | 不支持（`FINAL` 请改用 `MATCH`）；`IP-ASN` 已支持（配合 `asn-mmdb`） |
| `rule-providers` 的 `format: mrs` | 支持 `domain` 与 `ipcidr`（`classical` 不支持） |
| 位于 `-d` 之外的外部文件路径 | 默认受限；如需放行额外根目录，请参阅 [安全路径](security.md#safe-paths)（`SAFE_PATHS`） |
