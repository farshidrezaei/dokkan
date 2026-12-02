# AGENTS.md — Dokkan Permanent Engineering Constitution

This document is the permanent engineering contract for **Dokkan (دکان)**. Every contributor and coding agent must read and obey it before designing, editing, or reviewing code.

Source specification: `docs/SPECIFICATION.md`.

---

## 1. Product Scope & Identity

- **Dokkan (دکان)** is an offline-first, single-user, Persian-only (`fa`, `RTL`) desktop shop management application built specifically for small retail and repair shops (e.g., electrical supplies & repairs, hardware, spare parts, general retail), designed for effortless usability by older shopkeepers.
- **Tech Stack**: Tauri 2 + Rust + Nuxt 4 (`ssr: false`) + Nuxt UI + Tailwind CSS 4 + SQLite (`rusqlite` bundled).
- **Target Platforms**: Developed and tested on Linux; built and distributed primarily for **Windows** (`.exe` NSIS / `.msi`) alongside Linux.
- **Local-First (ADR-001)**: Core operations (inventory, anti-inflation bulk pricing, POS sales, repair tickets, customers, reports, printing, barcode scanning, rotating backups) must function 100% offline with a single-file SQLite database.
- **Modular Monolith**: Application runs as a clean, single desktop client with strict layer boundaries.

---

## 2. Non-Negotiable Coding Rules

### 2.1. Naming and Readability
- Never use abbreviations in variable, function, method, class, component, module, or type names unless the abbreviation is an established technical term or protocol name (`HTTP`, `HTTPS`, `MIME`, `API`, `URL`, `URI`, `UUID`, `JSON`, `HTML`, `CSS`, `SQL`, `IPC`, `UI`, `RTL`, `LTR`, `ID`, `CLI`, `CI`, `SVG`, `USB`, `HID`, `PIN`, `POS`, `PDF`, `CSV`).
- Forbidden abbreviations: `cfg`, `ctx`, `mgr`, `svc`, `repo` (use `repository`), `req`, `res`, `msg` (use `message`), `usr` (use `user`), `val` (use `value`), `env` (use `environment`), `auth` (use `authentication` / `credential`), `inv` (use `inventory` / `invoice`), `cust` (use `customer`), `qty` (use `quantity`), `prc` (use `price`), `prod` (use `product`), `cat` (use `category`), `tx` (use `transaction`), `db` (use `database` in identifiers; file extensions `.db`/`.sqlite` allowed).
- Boolean identifiers must carry explicit prefixes:
  - Rust: `is_`, `has_`, `can_`, `should_`
  - TypeScript: `is`, `has`, `can`, `should`
- Functions and methods must state intent clearly without cryptic identifiers.

### 2.2. No Hardcoded Values & Zero Hardcoded Strings Contract
Every non-structural value must belong to one of six categories:
1. **Enum** — finite, explicitly defined set of states or variants (`RepairStatus`, `PaymentMethod`, `TransactionKind`, `ThemeMode`, `BackupRotationStatus`).
2. **Configuration value** — user- or application-configurable setting (`ShopConfiguration`, `ThemeSettings`, `BackupConfiguration`, `PrintConfiguration`).
3. **Named constant** — true invariant (`DEFAULT_PAGE_SIZE`, `MAX_BACKUP_RETENTION_COUNT`, `BARCODE_SCAN_MAX_INTERVAL_MILLISECONDS`).
4. **Design token** — visual design decision (`--dk-primary`, `--dk-surface`, `--dk-border`, `@theme` tokens).
5. **Translation key** — any user-facing text (`$t('inventory.empty.title')`, `t('common.actions.save')`).
6. **Domain value** — value belonging to a persisted business entity.

**Zero Hardcoded Strings Contract**: Never scatter magic numbers, literal UI colors/hex values, or hardcoded user-facing strings (e.g. titles, labels, placeholders, button texts, empty states, tooltips, hints, error banners, print labels) inside components, pages, layouts, composables, schemas, or handlers. Every string intended for humans **MUST** be localized through `$t('...')` / `t('...')` with keys defined in `i18n/locales/fa.json`. Hardcoded strings fail the Definition of Done.

### 2.3. Theme Customization & `--dk-*` Token System
- Dokkan must support full user customization of theme colors (primary, accent, background surfaces, semantic status colors) alongside built-in default themes (`Dokkan Light` as default for high daylight/shop readability, and `Dokkan Dark`).
- All visual tokens must use the `--dk-*` namespace (`--dk-background`, `--dk-surface`, `--dk-surface-elevated`, `--dk-border`, `--dk-foreground`, `--dk-muted`, `--dk-primary`, `--dk-accent`, `--dk-success`, `--dk-warning`, `--dk-danger`, `--dk-info`).
- Dynamic overrides must flow through CSS custom properties without breaking WCAG contrast standards (`>= 4.5:1` for body text).

### 2.4. Modularity (No God Files or God Components)
Strictly prohibited:
- God files, God classes, God components, giant composables, giant Rust modules, excessively large functions.
- Business logic or raw IPC/SQL assumptions inside Vue components.
- Direct database queries or filesystem operations inside Tauri command handlers.
- Duplicated validation or persistence logic.

Split modules by domain responsibility:
- **Rust (`src-tauri/src/`)**: `application/`, `configuration/`, `domain/`, `infrastructure/`, `services/`, `commands/`, `events/`.
- **Frontend (`app/`)**: `components/` (by domain feature: `layout/`, `inventory/`, `sales/`, `repairs/`, `customers/`, `reports/`, `backup/`, `settings/`, `common/`), `composables/`, `layouts/`, `pages/`, `stores/`, `types/`, `utils/`, `schemas/`, `assets/css/`.

### 2.5. Rust Safety & Process Execution
- **Never** use `.unwrap()` or `.expect()` in production Rust paths without a documented, mathematically guaranteed invariant.
- Propagate typed domain and infrastructure errors with `thiserror` and map cleanly to safe, structured `ApplicationError` command responses.
- **Never invoke shell strings via interpolation**.
- Never log PIN codes, credential hashes, customer personal notes, or sensitive financial backups.

### 2.6. TypeScript, Nuxt UI & Senior-First RTL Discipline
- TypeScript `strict: true` is mandatory.
- **Nuxt UI first**: Always check official Nuxt UI components before writing custom UI primitives.
- **Minimal custom CSS**: Use Nuxt UI props/variants, Tailwind v4 utilities, and centralized `--dk-*` CSS tokens. Use CSS logical properties (`ms-*`, `me-*`, `ps-*`, `pe-*`, `start-*`, `end-*`, `text-start`, `text-end`) exclusively.
- **Senior-First Readability**: Base font size `>= 16px`, high contrast, icons always paired with clear Persian labels on primary navigation and actions, `tabular-nums` for all prices/quantities/dates, Persian amount-in-words helper below currency inputs, and explicit Jalali (Shamsi) calendar dates everywhere.

### 2.7. Zero-CLS Skeleton Loading Standard
- **Never use generic spinners (`UIcon` spinner, CSS spinner) or text labels for views, modal bodies, sidebars, cards, panels, or lists.**
- Every loading state must be a high-fidelity, dimension-accurate skeleton built with `USkeleton`.
- Skeletons must mirror the exact geometry, hierarchy, borders, padding, badges, and layout of the resolved content to guarantee **zero Cumulative Layout Shift (CLS)**.
- Spinner loaders are strictly confined to inline button action states (`UButton :loading="..."`) during brief in-flight actions.

### 2.8. Modal Architecture & Surface Contract
- **Never render a modal or dialog without an opaque surface background (`bg-[var(--dk-surface)]`) and border (`border-[var(--dk-border)]`).**
- Every modal container (`content` slot / root wrapper) must have:
  - Background surface: `bg-[var(--dk-surface)]`
  - Border and elevation: `border border-[var(--dk-border)] shadow-2xl rounded-2xl`
  - Backdrop overlay: `fixed inset-0 bg-black/60`
  - Proper padding, header with title and close button, body, and action footer.
- The default `app/app.config.ts` modal slot defines `content: 'bg-[var(--dk-surface)] border border-[var(--dk-border)] shadow-2xl rounded-2xl overflow-hidden focus:outline-none'`. Never override it with `bg-transparent` or strip its background surface.

### 2.9. Critical Action Confirmations & Actionable Undo Contract
- **Never trigger a destructive or mutating operation without appropriate tiered confirmation**:
  - **Tier 1 (Standard Dialog)**: Reversible mutating operations (Void/Return Invoice, Change Repair Status to Cancelled, Single Product Archive).
  - **Tier 2 (Hold-to-Confirm)**: High-impact reversible/system operations (Bulk Anti-Inflation Price Update on Inventory/Category, Restore Backup over Current Database).
  - **Tier 3 (Type-to-Confirm Keyword)**: Catastrophic destructive operations (Permanently Delete Customer with History, Factory Reset Shop Data).
- **Actionable Undo**: Whenever a mutating operation is reversible (e.g., archive product, revert single price edit, cancel repair status change), the success toast notification must offer a one-click Undo action via `notifyUndoable`.
- **Detailed Error Reporting**: All failure notifications must pass `formatApplicationError(error)` to `notifyError` using localized error keys so generic unhandled messages never appear.

### 2.10. Dual-Layer Input Validation Contract (Zod & Rust Domain)
- **Mandatory Dual-Layer Validation**: Every user-configurable input, form field, action argument, or external payload **MUST** be validated on **both** the frontend (strict **Zod** schemas in `app/schemas/`) and the backend (Rust domain validators in `src-tauri/src/domain/validation.rs`).
- **Frontend Zod Standard (`app/schemas/`)**:
  - Every schema issue must map directly to a translation key (`i18n` error key in `fa.json`), never hardcoded strings.
  - UI forms must perform pre-flight `safeParse()` checks before invoking Tauri IPC commands.
- **Backend Rust Standard (`src-tauri/src/domain/validation.rs`)**:
  - Rust backend must never trust frontend inputs.
  - All command handlers and domain services must invoke the corresponding `validate_*` function before executing business logic or writing to SQLite/disk.
  - Reject null bytes (`\0`), control characters, path traversals (`..`), invalid phone numbers, negative quantities/prices, and out-of-range values with typed `ApplicationError::InvalidInput`.

---

## 3. Single-Locale Persian (`fa`, `RTL`) & Zero-Missing-Key Contract

- **Single Mandatory Locale**: Persian (`fa`, `dir: 'rtl'`). Bilingual `en.json` is intentionally excluded.
- **Zero Missing Keys & Zero Hardcoded Strings Law**: Every user-facing UI text, label, placeholder, tooltip, badge, status message, modal header, empty state, print heading, and validation error must live in `i18n/locales/fa.json` and be referenced via `$t('...')` or `t('...')`.
- **Automated Verification Contract**: `scripts/validate-i18n.mjs` runs on every check/CI. It verifies:
  1. Valid JSON and zero empty translation values in `i18n/locales/fa.json`.
  2. Every `t('...')` / `$t('...')` key referenced across `.vue` and `.ts` exists in `i18n/locales/fa.json`.
  3. Zero hardcoded Persian text literals inside `.vue` templates/scripts and `.ts` files (outside `i18n/locales/fa.json` and test fixtures).

---

## 4. Testing Constitution

A feature is **not** complete when it compiles. Required coverage:
- **Table-driven tests** (Rust & TypeScript) for domain validation, anti-inflation percentage/rounding math, Jalali date conversions, and currency formatting.
- **Real SQLite integration tests** executing real queries/transactions against temporary SQLite databases (sale + stock decrement, repair ticket + part consumption, bulk price update + price history log, rotating weekly backup + pre-restore safety snapshot + restore verification).
- **Frontend & i18n enforcement tests** verifying Zod schemas, UI state rendering, theme tokens, RTL layout, and `validate-i18n.mjs`.

---

## 5. Mandatory Project Documentation

### 5.1. Zero-Drift Synchronization Contract
Whenever code is added, updated, or removed (Tauri IPC commands, Rust domain modules/services, SQLite migrations, frontend components, composables, stores, or configuration), all affected documentation **MUST** be updated synchronously within the same task.

### 5.2. Monitored Documentation Suite
- `AGENTS.md` — Permanent engineering constitution
- `README.md` — Product overview and quick start
- `docs/SPECIFICATION.md` — Functional scope, SQLite schema, workflows
- `docs/ARCHITECTURE.md` — System architecture and module boundaries
- `docs/DECISIONS.md` — Architectural Decision Records (ADRs)
- `docs/DESIGN-SYSTEM.md` — `--dk-*` tokens, themes, typography, senior-first UX
- `docs/I18N.md` — Single-locale `fa` RTL rules and validation enforcement
- `docs/TESTING.md` — Testing strategy and commands
- `docs/DEVELOPMENT.md` — Linux development and Windows release workflow
- `docs/modules/` — Deep module specifications

---

## 6. Definition of Done Checklist

1. Follows modular architecture and strict layer boundaries.
2. Zero prohibited abbreviations in identifiers.
3. Zero hardcoded numbers, colors, or user-facing strings.
4. No God files or oversized components.
5. Nuxt UI used first; custom CSS limited to `--dk-*` tokens and justified utilities.
6. All user-facing strings reside in `i18n/locales/fa.json` and pass `scripts/validate-i18n.mjs`.
7. Verified in `fa` (`RTL`) across Light, Dark, and Custom themes.
8. High-fidelity zero-CLS `USkeleton` implemented for all loading states, plus empty and error states.
9. Strict dual-layer input validation (Zod `app/schemas/` + Rust `domain/validation.rs`).
10. Table-driven, integration, and frontend/i18n tests written and passing.
11. Formatting, linting, type checking, and test suites executed after final edits.
12. Documentation synchronously updated across affected `docs/` files.
