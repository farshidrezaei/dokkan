# Contributing to Dokkan (دکان)

Thank you for your interest in contributing to **Dokkan**! Before submitting a pull request, please read [AGENTS.md](./AGENTS.md) for the permanent engineering constitution.

## Prerequisites

- **Node.js**: `v24+` and **pnpm** (`v10+`)
- **Rust**: stable toolchain (`rustup`, `cargo`, `clippy`)
- **Tauri v2 system dependencies** for your OS (see [docs/DEVELOPMENT.md](./docs/DEVELOPMENT.md))

## Local Development

```bash
pnpm install
pnpm run tauri:dev
```

## Required Verification Before Opening a PR

All pull requests must pass both frontend and Rust checks:

```bash
# Frontend: i18n, architecture boundaries, TypeScript strict check, unit tests
pnpm run check

# Rust: lints and unit/integration tests against real SQLite
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

## Key Engineering Rules

1. **Persian-Only (`fa`, `RTL`)**: Every user-facing string must live in `i18n/locales/fa.json` and be accessed via `t(...)` / `$t(...)`. Never hardcode Persian or English UI strings in components or TypeScript files.
2. **Design Tokens**: Use `--dk-*` CSS tokens and Nuxt UI v4 components first. Never hardcode colors or use inline spinners for view loading states (use `USkeleton`).
3. **Dual-Layer Validation**: Validate all user inputs in both `app/schemas/` (Zod) and `src-tauri/src/domain/validation.rs` (Rust).
4. **No Prohibited Abbreviations**: Use full descriptive names (`repository`, `customer`, `inventory`, `transaction`, `database`).
5. **Documentation Sync**: Update affected files in `docs/` whenever commands, schema, or architecture change.

## Pull Request Process

1. Fork the repository and create a feature branch from `main`.
2. Keep commits focused and descriptive.
3. Ensure `pnpm run check`, `cargo clippy`, and `cargo test` pass cleanly.
4. Fill out the pull request template and submit for review.
