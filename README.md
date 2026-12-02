# دکان (Dokkan)

Offline-first, Persian (`RTL`), senior-friendly desktop shop management application for independent retail and repair shops.

## Stack

- **Desktop Runtime**: Tauri 2 (Rust)
- **Database**: SQLite (single-file via `rusqlite` bundled)
- **Frontend**: Nuxt 4 (`ssr: false`) + Nuxt UI + Tailwind CSS 4 + Pinia + Zod

## Core Capabilities

- Inventory & anti-inflation bulk percentage pricing with rounding and staleness alerts
- Fast counter POS checkout with USB HID barcode scanner support
- Repair ticket workflow with spare-parts stock deduction & customer contact helpers
- Customer directory & credit/debit ledger
- Daily, weekly, and monthly Jalali cashflow reports & charts
- Printable receipts (`80mm` thermal & `A5`/`A4`)
- Automatic rotating weekly SQLite backups & safe pre-snapshot restore
- Single-user PIN lock authentication

## Documentation

- [AGENTS.md](./AGENTS.md) — Permanent engineering constitution
- [docs/SPECIFICATION.md](./docs/SPECIFICATION.md) — Product scope & SQLite schema
- [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md) — Modular monolith boundaries
- [docs/DECISIONS.md](./docs/DECISIONS.md) — Architectural decision records
- [docs/DESIGN-SYSTEM.md](./docs/DESIGN-SYSTEM.md) — `--dk-*` tokens & senior-first UI rules
- [docs/I18N.md](./docs/I18N.md) — Persian-only RTL & zero hardcoded strings contract
- [docs/TESTING.md](./docs/TESTING.md) — Verification & test commands
- [docs/DEVELOPMENT.md](./docs/DEVELOPMENT.md) — Linux development & Windows release build
