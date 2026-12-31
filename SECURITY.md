# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in **EnvStash**, please do **not** open a public issue with sensitive details. Use GitHub's private vulnerability reporting feature (or contact the repository maintainer directly) with reproduction steps and impact.

## Current Security Model (v0.1.0)

- **Local settings & secrets**: OpenAI-compatible API keys, GitHub tokens, and proxy settings are stored **only** in `%APPDATA%\envstash\local-settings.json` and are never written to your sync Git repository. They are currently stored as plaintext JSON on disk (OS keyring / Windows Credential Manager integration is planned).
- **Pre-export secret scanning**: Before exporting skills or config files to your sync repo, EnvStash scans filenames and text content for common keys, tokens, and private key blocks, defaulting matching files to **Skip**. Automated scanning is best-effort—always review diffs before pushing to a remote repository, and use a **private** Git repository.
- **AI-suggested URLs**: Software download URLs suggested by an AI model are flagged as `ai_suggested`, unchecked by default in the restore plan, and require explicit user confirmation before executing.
- **Subprocess safety**: File path batches sent to PowerShell for PE metadata and icon extraction are passed over UTF-8 JSON via `stdin` rather than interpolated into command lines.
- **CSP**: The desktop window enforces a restricted Content Security Policy in `src-tauri/tauri.conf.json`.
