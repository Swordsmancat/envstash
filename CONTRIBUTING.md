# Contributing to EnvStash

Thanks for your interest in contributing to **EnvStash**!

## Development Setup

Requirements (Windows 10/11):
- Node.js 22+ and pnpm 11+
- Rust stable toolchain (`x86_64-pc-windows-msvc`)
- Visual Studio Build Tools (MSVC) & Edge WebView2

```bash
pnpm install
pnpm tauri dev
```

## Checks Before Opening a PR

```bash
pnpm build
cd src-tauri && cargo check && cargo test
```

## Guidelines

- **Keep secrets out of Git**: Never commit real API keys, tokens, or personal sync manifests.
- **Maintain i18n parity**: When adding UI strings, update both `src/i18n/en.ts` and `src/i18n/zh.ts` (TypeScript enforces matching keys).
- **Platform honesty**: EnvStash currently targets Windows; guard any Windows-only APIs with `#[cfg(windows)]`.
- **Small, focused PRs**: Explain the problem, change, and how you tested it.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](./LICENSE).
