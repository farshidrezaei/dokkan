# Architectural Decision Records (ADRs)

## ADR-001: Local-First Single-File SQLite with Bundled Engine
- **Context**: Shop PCs often lack reliable internet, external database servers are fragile for non-technical users, and weekly backup/restore must be atomic and simple.
- **Decision**: Use `SQLite` via `rusqlite` (`bundled` feature) with WAL mode enabled during runtime and `VACUUM INTO` for atomic backups.
- **Consequences**: Zero external database installation on Windows or Linux; backups are portable single files; cross-compilation does not depend on host `libsqlite3`.

## ADR-002: Tauri 2 + Nuxt 4 (`ssr: false`) + Nuxt UI + Tailwind CSS 4
- **Context**: Target Windows shop hardware may be modest/older; UI must be strongly typed, RTL-native, and rapid to iterate while staying small in memory and bundle size.
- **Decision**: Use Tauri 2 (Rust backend) paired with Nuxt 4 static SPA (`ssr: false`), Nuxt UI components, and Tailwind CSS 4.
- **Consequences**: Small installer footprint, low RAM usage, strict separation between Rust domain/persistence and Vue UI presentation.

## ADR-003: Single-Locale Persian (`fa`, `RTL`) with Strict Translation Keys
- **Context**: Dokkan targets Iranian shopkeepers exclusively; bilingual UI adds unnecessary translation overhead, yet scattered hardcoded Persian strings hurt maintainability and testability.
- **Decision**: Exclude `en.json` and lock locale to `fa` (`dir: 'rtl'`), while strictly enforcing `$t('...')` / `t('...')` backed by `i18n/locales/fa.json` and `scripts/validate-i18n.mjs`.
- **Consequences**: Zero hardcoded human-readable strings in components, schemas, or handlers; single source of truth for Persian copy.

## ADR-004: OS Print Spooler via `@media print` for `80mm` Thermal and `A4`/`A5`
- **Context**: Supporting diverse thermal receipt printers and standard laser/inkjet office printers across Windows and Linux via raw USB ESC/POS requires per-printer driver quirks.
- **Decision**: Render dedicated print templates using `@media print` CSS rules supporting configurable paper profiles (`thermal_80mm`, `a5`, `a4`) invoked cleanly through the system print dialog.
- **Consequences**: Works out-of-the-box with any printer installed on Windows or Linux without custom USB driver conflicts.

## ADR-005: Global HID Keyboard Listener for USB Barcode Scanners
- **Context**: Standard shop USB barcode scanners emulate HID keyboards by typing characters rapidly followed by `Enter`.
- **Decision**: Implement a dedicated `useBarcodeScanner` composable that distinguishes rapid scanner bursts from human typing without forcing manual cursor focus for quick-scan flows.
- **Consequences**: Zero driver setup; works seamlessly across Windows and Linux.

## ADR-006: Rotating Weekly Backups with Pre-Restore Safety Snapshot
- **Context**: Older users can accidentally restore an outdated backup or suffer drive failure.
- **Decision**: Perform weekly automatic `VACUUM INTO` backups keyed by Jalali year-week, retain the newest `N` (default `8`) rotated files, support secondary folder/USB export, and always take an emergency snapshot of the active database before restoring an older file.
- **Consequences**: Near-zero risk of catastrophic data loss from either hardware failure or user error.
