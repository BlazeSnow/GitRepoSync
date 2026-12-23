# DEVELOPMENT.md — Git Repo Sync 开发文档

本文档是开发文档的主入口，详细内容拆分至 [references/](./references/) 目录。开发人员须同时遵守 [AGENTS.md](./AGENTS.md) 中的约定。

> 按照约定：每完成一项功能，需同步更新本文件（及相关 references 文档）与 CHANGELOG.md。

## 1. 项目简介

Git Repo Sync 是一款跨平台的 Git 仓库同步桌面软件，用于将仓库从源地址同步到目标地址，并支持通过 Agent（MCP）进行自动化操作。

仓库列表即物理实况：每次扫描基地址下的一级子目录得到真实列表，源地址与备份目标由 `.git/config` 派生，数据库只保存同步状态——物理目录消失的仓库自动出列表，不会被同步重新拉回。仓库的克隆与远端由用户自行管理，软件不代管。

MCP 以 stdio 方式对外暴露 9 个工具（仓库列表、同步触发与停止、状态查询、日志、同步历史与基地址读写）。

## 2. 技术栈

| 层级     | 技术                                                                    |
| -------- | ----------------------------------------------------------------------- |
| 桌面框架 | Tauri 2                                                                 |
| 后端     | Rust                                                                    |
| 前端 UI  | shadcn/ui（React + TypeScript + Tailwind CSS），i18n 采用 react-i18next，表格行重排动画采用 motion |
| 数据库   | SQLite（rusqlite bundled，WAL 模式）                                    |
| 打包发布 | GitHub Actions → GitHub Releases（支持 beta 版本）                      |

## 3. 文档索引

| 文档                                          | 内容                                                                       |
| --------------------------------------------- | -------------------------------------------------------------------------- |
| [environment.md](./references/environment.md) | 环境准备与常用命令：基础依赖、各平台系统依赖、终端编码（GBK 与 UTF-8）处理 |
| [features.md](./references/features.md)       | 功能设计：用户登录、同步仓库、日志、MCP、设置、多语言、外观主题（深色模式）  |
| [release.md](./references/release.md)         | 版本号规则与发布流程：version.ps1 / tag.ps1、GitHub Releases、beta 版本    |

## 4. 快速开始

```powershell
.\run.ps1               # 构建并后台启动 Debug 版（源码有改动时自动增量重建，脚本立即返回）
.\run.ps1 -Dev          # 开发模式（前端热重载 + Rust 增量编译，占用终端）
.\run.ps1 -Build        # 打包发布版安装包
```

脚本会自动切换终端为 UTF-8、检查依赖并在首次运行时安装前端依赖。等价的原始命令：

```bash
pnpm install            # 安装前端依赖
pnpm tauri dev          # 以开发模式启动（前端热重载 + Rust 增量编译）
pnpm tauri build        # 构建发布版安装包
```

测试命令（本地运行）：

```bash
pnpm test                                # 前端单元测试（vitest）
pnpm build                               # 前端类型检查（tsc）与构建
cd src-tauri && cargo fmt --all -- --check  # Rust 格式检查
cd src-tauri && cargo clippy --all-targets -- -D warnings  # Rust 静态检查（零警告）
cd src-tauri && cargo test               # 后端单元测试
```

**PR 质量门禁**：合入 `main` 的 PR 由 [.github/workflows/check.yml](./.github/workflows/check.yml) 执行检查（共 5 个 job），全部通过才可合入；同一 PR 推送新提交自动取消仍在运行的旧检查（`concurrency`），避免卡住的旧 run 阻塞：

1. `version-consistency`：版本文件与 `package.json` 一致性校验（`ci/check-version.sh`）
2. `frontend`：`pnpm test` 与 `pnpm build`（ubuntu）
3. `backend`（3 个 job）：`cargo fmt --all -- --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`，矩阵覆盖 `ubuntu-22.04` / `windows-latest` / `macos-latest` 三个平台（后端编译依赖 `dist/`，CI 中先执行 `pnpm build`）。Linux 测试门禁只装 `libwebkit2gtk-4.1-dev`（`ci/linux-deps.sh` 默认精简模式，IPv4 + `--no-install-recommends` + 超时重试）；发版打包 `release.yml` 调 `ci/linux-deps.sh --bundle` 额外安装图标/AppImage 打包所需依赖。Linux 依赖步骤超时上限 8 分钟、`backend` job 上限 25 分钟

环境搭建与更多命令见 [references/environment.md](./references/environment.md)。

## 5. 项目结构

```
├── .github/workflows/   # CI：release.yml（打 tag 发布）+ check.yml（PR 质量门禁）
├── ci/                  # CI 辅助脚本（版本一致性校验、Linux 依赖）
├── AGENTS.md            # 开发/Agent 约定（禁止修改）
├── CHANGELOG.md         # 变更记录（每完成一项功能后更新）
├── README.md            # 面向用户的项目说明（下载、上手、MCP 接入、FAQ）
├── DEVELOPMENT.md       # 开发文档主入口
├── version.ps1          # 版本号同步（package.json → tauri.conf / Cargo）
├── tag.ps1              # 版本一致性检查 + 打 tag 发布
├── run.ps1              # 快速启动（Debug 运行 / 开发模式 / 打包）
├── references/          # 开发文档详细内容
│   ├── environment.md   # 环境准备与常用命令
│   ├── features.md      # 功能设计与实现说明
│   └── release.md       # 版本号规则与发布流程
├── src/                 # 前端代码（React + TypeScript）
│   ├── components/      # 页面组件、弹窗组件与 shadcn/ui 风格基础组件（ui/）
│   ├── i18n/            # 前端语言词典（zh.ts / en.ts，i18n.ts 负责初始化）
│   ├── lib/             # Tauri 命令封装（api.ts）、类型、主题（theme.ts）、工具函数
│   └── main.tsx
├── src-tauri/           # Rust 后端
│   ├── locales/         # Fluent 语言包（zh-CN / en-US）
│   ├── src/             # main / state / lang / auth / repos / scan / sync / git / mcp（+ mcp/tools）/ help / settings
│   ├── Cargo.toml
│   └── tauri.conf.json
├── index.html
├── package.json
├── vite.config.ts```

## 6. 开发约定

1. [AGENTS.md](./AGENTS.md) 禁止修改。
2. 每完成一项功能，同步更新 CHANGELOG.md 与本文件（及相关 references 文档）。
3. 注意终端 GBK 与 UTF-8 编码问题，详见 [references/environment.md](./references/environment.md)。
4. 跨平台要求：所有功能需在 Windows、macOS、Linux 上可用；路径处理使用跨平台 API（如 `std::path::Path`），禁止硬编码路径分隔符。
5. 分支约定：日常开发在 `dev` 分支进行，功能稳定后合入 `main` 分支。
6. 界面文案术语基准（本地仓库目录、源地址、备份远端、`API Key` 等）见 [features.md](./references/features.md)「文案与术语基准」；新增 i18n/FTL 键需中英文同步并随废弃功能清理旧键。
