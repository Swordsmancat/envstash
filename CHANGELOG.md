# Changelog

All notable changes to **EnvStash** will be documented in this file.

## [0.1.0] - 2026-12-31

### Added
- Initial Windows desktop release built with Tauri v2, Rust, React, and TypeScript.
- Multi-source local scanner: Windows uninstall registry apps, portable `.exe` folders, AI agent skills (`.agents`, `.claude`, `.codex`, `.cursor`, `.windsurf`, `.codeium/windsurf`, `.gemini`, `.opencode`), VS Code extensions & settings, Cursor/Windsurf user configs, and terminal/developer dotfiles.
- Zero-config auto-discovery across local drives (for known portable/tool folders) and common AI skill directories.
- Real Windows application icon extraction with in-memory caching and fallback monogram icons.
- 4-tier software download source resolver: `winget` -> local NTFS `Zone.Identifier` / registry traces -> GitHub Releases API -> optional OpenAI-compatible API fallback with HTTP reachability checks.
- Pre-export secret scanner, `%VAR%` path normalization, Git repository sync (`init`/`clone`/`pull`/`commit`/`push`), and backup-before-overwrite restore engine with live progress events.
- Local auto-saved draft (`%APPDATA%\envstash\draft.json`) so selections and resolved links persist across restarts.
- Bilingual UI (`zh-CN` & `en-US`) with compile-time translation parity and localized backend messages.
- Security hardening: restricted Tauri CSP, UTF-8 `stdin` JSON IPC for PowerShell helpers, and explicit confirmation warning for AI-suggested / unverified restore URLs.
- GitHub Actions CI & Windows Release workflows, MIT license, `CONTRIBUTING.md`, and `SECURITY.md`.
