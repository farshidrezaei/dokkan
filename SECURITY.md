# Security Policy

## Architecture & Threat Model

Dokkan is an **offline-first, single-user desktop application**:

- **No network telemetry or cloud sync**: All shop, customer, inventory, and financial data stays in a single local SQLite file inside the operating system's application data directory.
- **PIN Protection**: Owner PIN authentication uses **Argon2id** salted password hashing with rate-limiting after consecutive failed attempts.
- **Dual-Layer Validation**: Every input is validated on both the frontend (Zod schemas in `app/schemas/`) and the Rust backend (`src-tauri/src/domain/validation.rs`), rejecting null bytes, control characters, path traversal, and invalid financial/quantity bounds.
- **Safe Backups**: Backups use SQLite's atomic `VACUUM INTO` and create a pre-restore safety snapshot before overwriting the active database.

## Reporting a Vulnerability

If you discover a security vulnerability in Dokkan, please **do not** open a public GitHub issue.

Instead, report it privately via GitHub's **Security Advisories** ("Report a vulnerability" in the repository **Security** tab) with:

1. A clear description of the vulnerability and potential impact.
2. Steps to reproduce or a minimal proof of concept.
3. Affected version(s) and platform (Windows, macOS, or Linux).

We will acknowledge receipt and work on a fix as quickly as possible.
