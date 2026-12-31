# EnvStash

**Cross-machine environment, software, skills, and config sync desktop app for Windows, built with Tauri v2, Rust, and React.**

[English](./README.md) | [简体中文](./README.zh-CN.md)

> **Platform**: Windows 10/11 only (`v0.1.0`).  
> **Security Note**: API keys and GitHub tokens stay locally in `%APPDATA%\envstash\local-settings.json` (never pushed to Git). Always use a **private** Git repository for your sync manifests and dotfiles. See [SECURITY.md](./SECURITY.md) for details.

## Screenshots

| Overview | Scan & Select |
| :---: | :---: |
| ![Overview](./docs/screenshots/overview.png) | ![Scan & Select](./docs/screenshots/scan.png) |

![Source Resolution & AI Fallback](./docs/screenshots/resolve.png)

## Features

- **Multi-Source Scanning**
  - **Installed Software**: Scans Windows uninstall registry hives (`HKLM`, `WOW6432Node`, `HKCU`), extracts real application icons, and filters out system updates/runtime noise.
  - **Portable `.exe` Folders**: Scans user-configured tool directories and extracts PE version metadata and publisher info.
  - **Skills**: Scans `.agents\skills` and custom skill folders, distinguishing Git repositories (remote URL + ref) from local bundled skills.
  - **VS Code & Terminal Configs**: Collects VS Code extensions (`code --list-extensions`), `settings.json`, `keybindings.json`, `snippets/`, Windows Terminal settings, PowerShell `$PROFILE`, Starship, `.gitconfig`, `.wslconfig`, and `.npmrc` (unchecked by default).
- **4-Tier Download Source Resolution**
  1. `winget` exact match (when available locally).
  2. Local forensics: registry `URLInfoAbout` + NTFS `Zone.Identifier` alternate data streams inside `Downloads`.
  3. GitHub API: fetches the latest Release Windows asset (`.exe`, `.msi`, `.zip`).
  4. **OpenAI-Compatible API Fallback**: resolves hard-to-find tools using your own API endpoint, then verifies link reachability and flags results for manual confirmation.
- **Security & Portability**
  - Pre-export secret scanning catches `.env`, private keys, API keys, and tokens before committing to Git.
  - API keys, GitHub tokens, and proxy settings stay locally in `%APPDATA%\envstash\local-settings.json` and are **never** pushed to Git.
  - All paths are normalized to `%USERPROFILE%`, `%APPDATA%`, `%LOCALAPPDATA%`, etc., so manifests work across machines with different usernames.
- **Safe Pull & Restore**
  - Dry-run diff plan before making changes.
  - Automatic backups of overwritten configs in `%APPDATA%\envstash\backups\<timestamp>\`.
  - Optional GitHub download mirror prefix and HTTP proxy support.
- **Internationalization**
  - Built-in English (`en-US`) and Simplified Chinese (`zh-CN`) interface switching.

## Development

```bash
pnpm install
pnpm tauri dev
pnpm tauri build
```

## Sync Repository Layout

```text
envstash-sync/
├── manifest.toml
├── bundle/
│   ├── skills/
│   ├── vscode/
│   └── terminal/
└── .gitignore
```

## Contributing & License

Contributions are welcome — see [CONTRIBUTING.md](./CONTRIBUTING.md) and [CHANGELOG.md](./CHANGELOG.md).

Licensed under [MIT](./LICENSE).
