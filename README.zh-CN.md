# EnvStash

**基于 Tauri v2、Rust 与 React 构建的 Windows 跨设备环境、软件、Skills 与个人配置同步桌面工具。**

[English](./README.md) | [简体中文](./README.zh-CN.md)

> **平台支持**：目前仅支持 Windows 10/11（`v0.1.0`）。  
> **安全提示**：API Key 与 GitHub Token 仅保存在本机 `%APPDATA%\envstash\local-settings.json`（不会推到 Git）。同步清单与配置请务必使用**私有** Git 仓库，详情见 [SECURITY.md](./SECURITY.md)。

## 界面预览

| 工作台 | 扫描与勾选 |
| :---: | :---: |
| ![工作台](./docs/screenshots/overview-zh.png) | ![扫描与勾选](./docs/screenshots/scan-zh.png) |

![来源解析与 AI 补全](./docs/screenshots/resolve.png)

## 核心特性

- **多维度扫描**
  - **已安装软件**：扫描 Windows 注册表卸载项（`HKLM` / `WOW6432Node` / `HKCU`），自动过滤系统补丁与运行时噪音，并提取显示**应用真实图标**。
  - **绿色版 `.exe` 目录**：扫描自定义工具目录，读取 PE 版本元数据、发布者及可执行文件图标。
  - **Skills**：扫描 `.agents\skills` 等目录，自动区分 Git 仓库（记录 remote 与分支）和本地目录（打包进 `bundle/skills/`）。
  - **VS Code 与终端配置**：收集 VS Code 扩展、`settings.json`、`keybindings.json`、`snippets/`、Windows Terminal、PowerShell `$PROFILE`、Starship、`.gitconfig`、`.wslconfig`、`.npmrc`（默认不勾选）。
- **四级下载源解析**
  1. `winget` 包管理器匹配（若本机已安装）。
  2. 本地线索取证：注册表 `URLInfoAbout` 与 `Downloads` 目录安装包的 NTFS `Zone.Identifier` 备用数据流。
  3. GitHub API：检索最新 Release 的 Windows 资产（`.exe` / `.msi` / `.zip`）。
  4. **OpenAI 兼容 API 兜底**：使用自己的 API 节点定位难找的工具地址，并执行 HTTP 可达性校验与人工核对标记。
- **安全与跨机兼容**
  - 导出前自动扫描 `.env`、私钥、API Key、Token 等敏感内容并默认跳过。
  - API Key、GitHub Token 与代理仅保存于本机 `%APPDATA%\envstash\local-settings.json`，**不会推送到 Git 仓库**。
  - 所有路径归一化为 `%USERPROFILE%`、`%APPDATA%`、`%LOCALAPPDATA%` 等环境变量，避免不同设备用户名差异。
- **安全的拉取与恢复**
  - 执行前生成 Dry-Run 差异计划。
  - 覆盖已有配置前自动备份至 `%APPDATA%\envstash\backups\<时间戳>\`。
  - 支持 GitHub 下载镜像前缀与 HTTP 代理。
- **多语言支持**
  - 内置简体中文（`zh-CN`）与英文（`en-US`）一键切换。

## 开发与构建

```bash
pnpm install
pnpm tauri dev
pnpm tauri build
```

## 同步仓库结构

```text
envstash-sync/
├── manifest.toml
├── bundle/
│   ├── skills/
│   ├── vscode/
│   └── terminal/
└── .gitignore
```

## 参与贡献与开源协议

欢迎提交 Issue 或 PR，请参阅 [CONTRIBUTING.md](./CONTRIBUTING.md) 与 [CHANGELOG.md](./CHANGELOG.md)。

本项目基于 [MIT](./LICENSE) 协议开源。
