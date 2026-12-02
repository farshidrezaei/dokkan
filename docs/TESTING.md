# Testing Strategy — Dokkan

A feature is complete only when all applicable automated checks pass after the final edit.

---

## 1. Test Layers

1. **Rust Domain Unit & Table-Driven Tests (`cargo test`)**:
   - Located in `src-tauri/src/domain/*` (`validation/`, pricing math, error mapping).
   - Table-driven tests covering valid/invalid inputs, null bytes, path traversal, negative monetary values, and anti-inflation rounding edges.
2. **Rust SQLite Integration Tests (`cargo test`)**:
   - Uses isolated temporary SQLite databases (`tempfile::tempdir()`).
   - Verifies schema migrations, atomic POS sale + stock decrement, repair parts consumption, bulk price update + `price_history` recording, and weekly `VACUUM INTO` backup + pre-restore snapshot + restore verification.
3. **Frontend & Schema Tests (`npm run test:unit`)**:
   - Vitest suites testing Zod schemas (`app/schemas/`), Persian currency-in-words formatting, customer ledger labels, Jalali date utilities, and `validate-i18n` enforcement.
4. **Static Verification Gate**:
   - `npm run validate:i18n` — zero missing keys & zero hardcoded Persian strings.
   - `npm run validate:architecture` — file-size limits (no God files), zero explicit `any`, zero production `.unwrap()`/`.expect()`.
   - `npm run typecheck` — TypeScript `strict: true` check via `nuxt typecheck`.
   - `npm run check` — runs i18n, architecture, typecheck, and unit tests together.
   - `cargo check` / `cargo clippy` — zero warnings in Rust backend (`src-tauri/clippy.toml` & `src-tauri/rustfmt.toml`).

---

## 2. Commands

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
```
