# 命令行、环境变量与构建特性

本页列出 `clash-rs` 可执行文件支持的全部命令行参数、运行时环境变量与 Cargo 构建特性。

## 命令行参数

```text
Usage: clash-rs [OPTIONS]
```

| 参数 | 短参数 / 别名 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `--directory <DIRECTORY>` | `-d` | 当前工作目录（`.`） | 指定工作目录（`$CWD`），配置中的相对路径均基于此解析。在 `--compatibility` 模式下，还会将进程工作目录切换至此目录。 |
| `--config <FILE>` | `-c`、`-f` | `config.yaml` | 配置文件路径（`<directory>/<FILE>`，启动时可指向 `-d` 外绝对路径）；缺失时自动创建 `port: 7890`（`-t` 下不创建并退出 `1`）。 |
| `--test-config` | `-t` | `false` | 仅解析并校验配置文件后退出（成功退出码 `0`，失败或配置文件不存在时退出码 `1`）。 |
| `--version` | `-v`、`-V` | `false` | 打印版本信息（`clash-rs <version>`）后退出。 |
| `--log-file <LOG_FILE>` | `-l` | 无 | 在终端输出之外将日志追加写入文件（文件不存在时自动创建；支持直接传入绝对路径，相对路径基于 `$CWD` 解析）。 |
| `--controller-ipc <IPC_PATH>` | `--ext-ctl-unix`、`--ext-ctl-pipe`（亦兼容单横线 `-ext-ctl-unix`、`-ext-ctl-pipe`） | 无 | 覆盖配置中的 `external-controller-ipc`（Unix Domain Socket 或 Windows Named Pipe 路径），配置热重载时自动保留。 |
| `--controller-pipe-sddl <SDDL>` | 仅 Windows（绑定环境变量 `LISTEN_NAMEDPIPE_SDDL`） | 无 | 设置控制器 Windows Named Pipe 的 SDDL 安全描述符。CLI 参数优先于环境变量，热重载时保留。 |
| `--compatibility` | — | `false` | 开启 Mihomo 兼容模式（默认 `Country.mmdb`/`geosite.dat` 与独立 `clash-rs-cache.db`）。见[兼容与迁移](../guides/compatibility.md)。 |
| `--strict-config` | — | `false` | 严格配置模式：拒绝任意嵌套层级上的未知 YAML 字段。默认关闭（静默忽略未知字段以兼容 Mihomo 等配置）。注意：通过 `PUT /configs` 热重载时不应用严格模式。 |
| `--help-improve` | — | `false` | 开启可选的崩溃上报（Sentry）。 |
| `--help` | `-h` | — | 打印帮助信息。 |

### 常用命令示例

```bash
# 指定工作目录与配置文件运行
clash-rs -d /etc/clash -c config.yaml

# 严格校验配置文件（排查拼写错误或不支持的字段）
clash-rs -d /etc/clash -c config.yaml -t --strict-config

# 以 Mihomo 兼容模式启动并开启 Unix Socket 控制接口
clash-rs --compatibility -d ~/.config/mihomo -f config.yaml --ext-ctl-unix /tmp/clash-rs.sock

# 将日志同时输出到文件
clash-rs -d ./data -c config.yaml -l clash.log
```

## 运行时环境变量

| 环境变量 | 格式 / 取值 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `CLASH_RS_COMPATIBILITY_MODE` | `1` 或 `true`（忽略首尾空白与大小写） | 关闭 | 等同于传入 `--compatibility`，适合命令行固定的启动器。 |
| `SAFE_PATHS` | 绝对目录列表（Unix 用 `:` 分隔，Windows 用 `;` 分隔） | 空 | 允许配置文件在工作目录之外额外访问的根目录（用于 GeoData、Provider、证书、`external-ui`、重载路径等）。详见 [安全路径](../guides/security.md#safe-paths)。 |
| `SKIP_SAFE_PATH_CHECK` | `1`、`t`、`T`、`true`、`TRUE`、`True` | 关闭 | 跳过安全路径校验。 |
| `LISTEN_NAMEDPIPE_SDDL` | Windows SDDL 字符串 | `D:(A;;GRGW;;;BU)(A;;GRGW;;;SY)` | 未传 `--controller-pipe-sddl` 时，为 Windows Named Pipe 控制接口应用的默认 SDDL。 |
| `CLASH_RS_MEM_LIMIT_MB` | `<MB>`、`<MB>:soft` 或 `<MB>:hard`（`MB > 0`） | `0`（不限制） | 启用内存上限管理；启用 `jemallocator` 且未设 `MALLOC_CONF` 时还将 arena 回收调至 `1000` ms（见下）。 |
| `CLASH_RS_MEM_HARD_RATIO` | 浮点数（`>= 1.0`，设为 `0` 禁用 Hard 驱逐） | `2.0` | 相对 `CLASH_RS_MEM_LIMIT_MB` 的 Hard 模式触发倍率；触发时关闭 20% 活跃连接。 |
| `MALLOC_CONF` | 标准 jemalloc 配置字符串 | 未设置 | 一旦设置，ClashRS 不会在启用 `CLASH_RS_MEM_LIMIT_MB` 时覆盖 jemalloc 回收参数。 |
| `RUST_LOG` | `tracing_subscriber` 过滤指令 | `warn,clash=<log-level>` | 设置且有效时覆盖默认日志过滤规则。 |
| `CLASH_RS_BACKOFF_ROUNDS` | 正整数 | `12` | 自动健康检查对连续失败 3 次及以上死节点的退避轮数（每 `N` 轮重试一次）。 |
| `CLASH_RS_HEALTHCHECK_CONCURRENCY` | 正整数 | `8` | 代理健康检查最大并发数。 |
| `SSLKEYLOGFILE` | 文件路径 | 未设置 | 设置后启用 `rustls::KeyLogFile` 导出 TLS 密钥日志，便于 Wireshark 抓包调试。 |

若编译启用了 `jemallocator`（Windows MSVC 上自动跳过）且未设置 `MALLOC_CONF`，设置 `CLASH_RS_MEM_LIMIT_MB` 时会将 jemalloc arena 的 `dirty_decay_ms` 与 `muzzy_decay_ms` 调低至 `1000` ms 以加速 RSS 回收。

## Cargo 特性组合（Features） { #cargo-features }

| 特性名 | 包含能力 |
| --- | --- |
| `default`（`clash-bin`） | `standard`、`dashboard`（`aws-lc-rs` 已无条件作为唯一加密后端） |
| `standard` | `shadowsocks`、`tuic`、`ssh`、`shadowquic`、`wireguard`、`tailscale`、`zero_copy`、`tproxy`、`tun`、`redir`、`mcp` |
| `plus` | `standard` 全部能力 + `onion`（Tor）+ `plugin`（WebAssembly 出站插件） |
| `plugin` | 基于 Wasmtime 的 WebAssembly 出站协议插件 |
| `perf` | `plus` 全部能力 + `jemallocator`（Windows MSVC 上自动跳过 `jemallocator`） |
| `naive` / `naive-static` / `naive-download` | 多数[官方预编译包](../config/outbounds/naive.md)已内置 Naive 并静态链接 Cronet。Cargo 默认特性不包含 Naive。 |
| `telemetry` | OpenTelemetry / Jaeger 链路追踪导出 |

## Linux systemd 服务配置示例

```ini title="/etc/systemd/system/clash-rs.service"
[Unit]
Description=ClashRS Proxy Core
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=/usr/local/bin/clash-rs -d /etc/clash -c config.yaml
Restart=on-failure
RestartSec=3
AmbientCapabilities=CAP_NET_ADMIN CAP_NET_BIND_SERVICE
CapabilityBoundingSet=CAP_NET_ADMIN CAP_NET_BIND_SERVICE
LimitNOFILE=1048576

[Install]
WantedBy=multi-user.target
```

启用并启动服务：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now clash-rs
```
