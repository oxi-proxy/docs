# ClashRS 用户手册

[![Deploy](https://github.com/oxi-proxy/docs/actions/workflows/deploy.yml/badge.svg)](https://github.com/oxi-proxy/docs/actions/workflows/deploy.yml)
[![License: CC0-1.0](https://img.shields.io/badge/License-CC0%201.0-lightgrey.svg)](LICENSE)

本仓库托管 [ClashRS](https://github.com/oxi-proxy/clash-rs) 的英文与简体中文双语用户手册，基于 [Zensical](https://zensical.org/) 构建，当前文档适用于 **ClashRS v0.12.2**。

- 在线阅读：[语言选择入口](https://docs.oxi-proxy.dev/clash/) · [English](https://docs.oxi-proxy.dev/clash/en/) · [简体中文](https://docs.oxi-proxy.dev/clash/zh/)
- 覆盖内容：快速开始（安装、图形客户端与面板）、基础配置、通用类型与传输层、DNS、TUN、多协议入站与出站（含 WebAssembly 出站插件）、代理组、路由规则、Providers、完整配置示例、参考（CLI / 环境变量与构建特性、REST API 与外部控制）、指南（用 Tailscale 访问家里内网、Mihomo 兼容与迁移、安全模型与安全路径、透明代理与网关部署、服务端与多用户部署、MCP 与 AI 助手），以及开发指南（扩展与集成：WebAssembly 插件开发、FFI 与移动端集成；内核贡献：取消安全性、优雅关闭、结构化并发、错误处理）。

## 仓库结构

| 路径 | 说明 |
| --- | --- |
| `docs/en/`、`docs/zh/` | 英文与简体中文 Markdown 文档源码，两边保持相同相对路径 |
| `shared/full-example.md` | 双语复用的完整配置示例片段，由 `config/full.md` 通过 snippets 引入 |
| `landing/` | 手写静态页，按相同路径复制到 `site/`：站点首页（`index.html`）、`404.html`、`/clash/` 语言选择页（`clash/index.html`）与共享样式 |
| `overrides/` | Zensical 主题覆写（`main.html` 实现当前页跨语言切换）与站点图标（`assets/images/clashrs.png`） |
| `zensical.toml`、`zensical.zh.toml` | 英文与简体中文站点配置及导航菜单 |
| `build_site.rs` | Cargo script：通过 `uvx` 以 `--clean --strict` 构建双语站点并将 `landing/` 复制到 `site/` |
| `tests/check_site.rs` | Cargo script：校验生成站点中的站内链接、搜索索引、语言声明与 `hreflang` 映射 |
| `.github/workflows/` | GitHub Pages 构建部署（`deploy.yml`）与 PR 提交邮箱检查（`email-check.yml`） |

## 本地构建与预览

环境要求：

- **Rust nightly** 工具链（用于运行 `cargo +nightly -Zscript`）
- **[uv](https://docs.astral.sh/uv/)**（用于按需通过 `uvx` 运行固定版本的 `zensical==0.1.6`，无需手动创建虚拟环境或安装 Python 依赖）

### 完整双语构建与校验

在仓库根目录构建英文、简体中文两套站点与共享入口页，并运行站点完整性检查：

```sh
cargo +nightly -Zscript build_site.rs
cargo +nightly -Zscript tests/check_site.rs
uv run python -m http.server 8000 --bind 127.0.0.1 --directory site
```

打开 <http://127.0.0.1:8000/> 查看站点首页，<http://127.0.0.1:8000/clash/> 为语言选择入口，两套站点分别位于 `/clash/en/` 与 `/clash/zh/`。

`tests/check_site.rs` 会自动验证：

- `site/` 内所有指向 `docs.oxi-proxy.dev` 的站内链接与静态资源均真实存在；
- 英文与简体中文的 `search.json` 语言配置及页面收录完整；
- 每个文档页面的 `<html lang="...">`、导航语言菜单与 `<link rel="alternate" hreflang="...">` 在 `/clash/en/` 和 `/clash/zh/` 间一一对应。

### 单语言实时预览

仅编辑某一种语言并需要保存自动刷新时，可直接通过 `uvx` 启动 Zensical 开发服务器：

```sh
# 英文
uvx zensical==0.1.6 serve -f zensical.toml

# 简体中文
uvx zensical==0.1.6 serve -f zensical.zh.toml
```

> Windows 下单语言预览请追加 `--with tzdata`（例如 `uvx --with tzdata zensical==0.1.6 serve -f zensical.zh.toml`）；`build_site.rs` 已在 Windows 上自动附带该参数。单语言预览不包含另一语言目录与 `/clash/` 入口页，如需验证跨语言切换请使用上方的完整双语构建与预览流程。

## 维护与贡献

欢迎提交 Issue 或 Pull Request 完善文档，提交前请注意：

- **双语路径对齐**：在 `docs/en/` 与 `docs/zh/` 中保持完全一致的相对路径。`overrides/main.html` 依赖该约定将语言切换菜单指向当前文章对应的另一语言版本，且 `tests/check_site.rs` 会对此做严格检查。
- **同步导航配置**：新增或移动页面时，需同步更新 `zensical.toml` 与 `zensical.zh.toml` 中的 `nav` 条目。尚未完成翻译的页面可先在对应路径放置附带英文原文链接的简短说明。
- **共享完整示例**：英文与简体中文的完整配置示例页均通过 `--8<-- "full-example.md"` 引入 `shared/full-example.md`，更新示例时只需编辑这一份文件。
- **本地验证**：提交前请执行 `cargo +nightly -Zscript build_site.rs` 与 `cargo +nightly -Zscript tests/check_site.rs`，确保 `--strict` 构建与双语契约检查全部通过。
- **提交邮箱规则**：Pull Request 会自动运行 [email-check.yml](.github/workflows/email-check.yml)，提交作者邮箱不可命中 [.github/email-blacklist.txt](.github/email-blacklist.txt) 中的域名规则。

## 自动部署

推送到 `main` 分支后，[.github/workflows/deploy.yml](.github/workflows/deploy.yml) 会通过 Rust nightly 与 `uv` 执行 `build_site.rs` 和 `tests/check_site.rs`，并将 `site/` 作为 GitHub Pages Artifact 部署上线。

仓库的 GitHub Pages 设置为：

- **Source**：GitHub Actions
- **Custom domain**：`docs.oxi-proxy.dev`

## 相关链接

- 源码仓库：[oxi-proxy/clash-rs](https://github.com/oxi-proxy/clash-rs)
- 版本发布：[GitHub Releases](https://github.com/oxi-proxy/clash-rs/releases)
- 容器镜像：[ghcr.io/oxi-proxy/clash-rs](https://github.com/oxi-proxy/clash-rs/pkgs/container/clash-rs)
- 交流社区：[Telegram 用户群](https://t.me/thisisnotclash)

## 许可证

本仓库文档依据 [CC0 1.0 Universal](LICENSE) 协议贡献至公有领域。
