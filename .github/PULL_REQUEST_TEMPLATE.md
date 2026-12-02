## Summary

<!-- Briefly describe what this PR changes and why -->

## Checklist

- [ ] Follows [AGENTS.md](./AGENTS.md) architecture, naming, and `--dk-*` token rules
- [ ] All user-facing strings added to `i18n/locales/fa.json` (no hardcoded text)
- [ ] Dual-layer validation implemented (Zod + Rust `domain/validation.rs`) if inputs changed
- [ ] `pnpm run check` passes (`validate:i18n`, `validate:architecture`, `typecheck`, `test:unit`)
- [ ] `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` passes
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml` passes
- [ ] Affected `docs/` files updated synchronously
