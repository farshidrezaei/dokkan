# Testing Strategy — Dokkan

A feature is complete only when all applicable automated checks pass after the final edit.

---

## 1. Test Layers

1. **Rust Domain Unit & Table-Driven Tests (`cargo test`)**:
   - Located in `src-tauri/src/domain/*` (`validation.rs`, pricing math, error mapping).
   - Table-driven tests covering valid/invalid inputs, null bytes, path traversal, negative monetary values, and anti-inflation rounding edges.
2. **Rust SQLite Integration Tests (`cargo test`)**:
   - Uses isolated temporary SQLite databases (`tempfile::tempdir()`).
   - Verifies schema migrations, atomic POS sale + stock decrement, repair parts consumption, bulk price update + `price_history` recording, and weekly `VACUUM INTO` backup + pre-restore snapshot + restore verification.
3. **Frontend & Schema Tests (`pnpm test:unit`)**:
   - Vitest suites testing Zod schemas (`app/schemas/`), Persian currency-in-words formatting, Jalali date utilities, and `validate-i18n` enforcement.
4. **Static Verification Gate**:
   - `pnpm run validate:i18n` — zero missing keys & zero hardcoded Persian strings.
   - `pnpm run typecheck` — TypeScript `strict: true` check via `nuxt typecheck`.
   - `cargo check` / `cargo clippy` — zero warnings in Rust backend.

---

## 2. Commands

```bash
pnpm run validate:i18n
pnpm run typecheck
pnpm test:unit
cargo test --manifest-path src-tauri/Cargo.toml
```
