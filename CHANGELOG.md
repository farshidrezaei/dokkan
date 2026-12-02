# Changelog

All notable changes to **Dokkan (دکان)** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-02

### Added
- **Offline-First Desktop Core**: Tauri 2 + Rust + SQLite (`rusqlite` bundled) with ordered schema migrations and single-user Argon2id PIN lock.
- **Inventory & Anti-Inflation Pricing**: Category management, custom attributes, unit selector, barcode/SKU search, low-stock & stale-price alerts, purchase invoices, stock movement audit trail, and bulk percentage price updates with rounding and price history.
- **Counter POS & Invoices**: Fast barcode-ready sales counter, cart management, cash/card/transfer/credit payments, partial returns, invoice voiding, and dedicated invoices management page.
- **Repairs Module**: Repair ticket workflow, status tracking, spare-part stock consumption/restoration, delivery settlement, and thermal/A5/A4 printing.
- **Customers & Ledger**: Customer directory with duplicate-phone detection, debtor filtering, manual payments/charges, and full purchase/repair/ledger history.
- **Jalali Reports & Analytics**: Daily, weekly, monthly, yearly, and custom Jalali date range cashflow reports, category breakdown, and CSV export.
- **Backups & Restore**: Rotating weekly SQLite `VACUUM INTO` backups with pre-restore safety snapshots.
- **Theme Customizer**: Independent Light/Dark toggle, 9 built-in theme presets, Primary & Neutral palette selectors, and dynamic border radius (`--ui-radius` / `--dk-*`).
- **Multi-Platform Installers**: Windows NSIS (`.exe`) & MSI (`.msi`) with in-place upgrade support, plus universal macOS (`.dmg`) and Linux builds.
