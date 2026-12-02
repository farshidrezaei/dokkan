# Dokkan (دکان) — Product & Technical Specification

## 1. Product Vision

**Dokkan** is an offline-first desktop shop management application built for independent Iranian shopkeepers (starting with an electrical goods & repair shop, adaptable to any retail or service shop). It solves five daily pain points:
1. **Inventory blindness & inflation pricing**: Fast lookup of stock, purchase vs. selling prices, price staleness alerts, and one-click bulk percentage price updates with automatic rounding.
2. **Repair tracking & customer follow-up**: Dedicated repair tickets with status workflow, consumed spare parts linked to inventory, repair fee, and instant customer contact actions when a repair is ready.
3. **Fast counter checkout**: Keyboard-first & USB HID barcode-scanner-ready POS checkout with instant receipt printing (80mm thermal or A5/A4).
4. **Clear cashflow visibility**: Income vs. expense tracking with daily, weekly, and monthly Jalali (Shamsi) reports and charts.
5. **Fear-free data safety**: Automatic rotating weekly SQLite backups + one-click restore with automatic pre-restore safety snapshot, protected by single-user PIN authentication.

---

## 2. Target User & Usability Profile

- **Primary User**: Single-user shop owner (often older adults, limited tech familiarity, working in bright shop lighting).
- **Usability Mandates**:
  - Senior-first legibility (`>= 16px` base font, crisp `Vazirmatn` font, high contrast `Dokkan Light` default theme).
  - Unambiguous Persian labels alongside every icon.
  - Thousands separator formatting + **Persian amount-in-words** preview under currency inputs to prevent zero-count mistakes.
  - Configurable currency unit (`Toman` default, or `Rial`) stored in `ShopConfiguration`.
  - Configurable **Shop Profile** (`has_repairs_module`) so pure retail shops can hide repair navigation without clutter.

---

## 3. Core Functional Modules

### 3.1. Authentication & First-Run Onboarding
- First launch onboarding wizard:
  - Shop name, phone, address (printed on receipts/repair slips).
  - Currency unit (`Toman` / `Rial`).
  - Shop profile toggle (`enable_repairs_module`).
  - Owner PIN setup (4–8 digits, Argon2id hashed in SQLite; never stored or logged in plaintext).
  - Automatic backup folder selection (warns if inside same system drive without external/secondary path).
- Lock screen / session lock after configurable inactivity timeout (`auto_lock_minutes`, 0–240 minutes, default 15) or manual lock button, with 5-attempt PIN lockout rate limiting (30 seconds).

### 3.2. Inventory & Anti-Inflation Bulk Pricing
- Products:
  - `id`, `sku`, `barcode` (unique optional), `name`, `category_id`, `unit` (piece, meter, box, etc.), `purchase_price`, `selling_price`, `stock_quantity`, `minimum_stock_alert`, `custom_attributes_json`, `price_updated_at`, `is_archived`, `created_at`, `updated_at`.
- Price Staleness Indicator:
  - Products whose `price_updated_at` exceeds configurable threshold (default `30` days) show a clear warning badge so goods are not accidentally sold at outdated inflation prices.
- **Anti-Inflation Bulk Price Update**:
  - Filter by category or all active products.
  - Apply percentage increase/decrease (e.g. `+15%`) + rounding rule (`none`, `nearest_1000`, `nearest_5000`, `nearest_10000`).
  - Preview table before confirming (Tier 2 Hold-to-Confirm).
  - Writes atomic `price_history` audit entries for every modified product.

### 3.3. POS Quick Sale & Barcode Scanning
- Global / page-aware USB HID barcode listener (detects rapid keystroke burst + `Enter` without requiring manual click into input).
- Search products by name, SKU, or barcode.
- Cart with per-line quantity and unit selling price editing, discount, total & change-due calculation, payment method (`cash`, `card_transfer`, `credit_ledger`), default walk-in quick sale mode, and searchable customer selection by name or phone (mandatory if `credit_ledger` / partial payment).
- Atomic SQLite transaction: inserts `sales` + `sale_items`, decrements `products.stock_quantity`, records `cash_transactions` entry (for paid amount), and updates customer balance if owed.
- Print preview modal & receipt printing (`80mm` thermal or `A5`/`A4`) via clean print layout (`PrintableDocumentContent` + `PrintablePreviewModal` + `plugin:webview|print`), including paid amount and remaining credit.

### 3.4. Repair Tickets (`has_repairs_module`)
- Status lifecycle (`RepairStatus`):
  - `received` (تحویل گرفته شد) -> `diagnosing` (در حال بررسی) -> `in_repair` (در حال تعمیر) -> `ready_for_pickup` (آماده تحویل) -> `delivered` (تحویل و تسویه شد) | `cancelled` (لغو شد).
- Fields: ticket number (human-readable sequential), `customer_id`, `device_name`, `device_serial`, `reported_issue`, `technician_notes`, `estimated_cost`, `labor_fee`, `deposit_paid`, `settlement_paid_amount`, `status`, `received_at`, `completed_at`, `delivered_at`.
- Spare parts consumed on ticket (`repair_parts`): deducts from `products.stock_quantity` atomically when attached, restores if removed manually or automatically upon `cancelled` transition; closed (`delivered` / `cancelled`) tickets reject further mutations (`errors.repairTicketClosed`).
- Delivery settlement workflow (`complete_repair_delivery`): records final labor fee, payment method, and settlement payment amount, posting any unpaid remainder to the customer's ledger (`repair_credit`).
- One-click customer call/SMS/WhatsApp message template copy when `status == ready_for_pickup`.
- Printable customer repair claim slip (قبض تعمیر) with parts, labor fee, deposits, settlement, remaining balance, and customer signature line.

### 3.5. Customers & Credit/Debit Ledger
- Customer entity: `id`, `full_name`, `phone_number`, `secondary_phone`, `notes`, `balance` (positive = customer owes shop, negative = shop holds deposit/credit), `is_archived`, `created_at`, `updated_at`.
- Linked view (`CustomerDetailsModal`) with tabs for ledger transactions, customer purchase invoices, and repair tickets, plus printable customer statement (`customerStatement`).
- Debtors filter toggle and total shop receivables summary on the Customers page.
- Instant search by name or phone number.

### 3.6. Expenses, Income & Jalali Reports
- Manual expense categories (rent, electricity, tools, wholesale restock, miscellaneous) recorded in `expenses` / `cash_transactions`.
- Dashboard & Reports page:
  - Daily, Weekly, and Monthly summaries using local-timezone **Jalali (Shamsi)** calendar boundaries and readable Persian chart labels, including active repair deposits in repair cashflow without double-counting upon delivery.
  - Interactive income vs. expense vs. estimated gross profit charts (SVG/Canvas chart rendered cleanly with `--dk-*` tokens, accessible tooltips and legends).
  - Low-stock items list & stale-price items list.

### 3.7. Rotating Weekly Backups & Safe Restore
- Automatic backup scheduler checks on app startup and background interval whether current Jalali week already has a backup.
- Uses SQLite atomic `VACUUM INTO` to write a consistent snapshot named `dokkan-backup-YYYY-MM-DD-HHMMSS.sqlite` (Jalali date prefix).
- **Rotation Policy**: Retains the latest `N` backups (configurable, default `8` weeks) and safely deletes older rotated backups only within the designated Dokkan backup folder.
- **One-Click Manual Backup & USB Export**: Export directly to a user-selected directory (e.g. USB flash drive).
- Every newly generated backup snapshot (`VACUUM INTO`) is immediately verified via `verify_backup_sqlite_integrity` (`PRAGMA integrity_check` + core table validation).
- **Safe Restore (Tier 2 Hold-to-Confirm)**:
  1. Validates selected `.sqlite` file integrity (`PRAGMA integrity_check` + schema version check).
  2. Automatically creates an emergency pre-restore snapshot of the current database.
  3. Replaces active database cleanly and restarts/reloads state.

---

## 4. Relational Database Schema (SQLite)

Core tables (managed via ordered SQLite migrations in `src-tauri/src/infrastructure/migrations/`):
1. `app_settings` (`key TEXT PRIMARY KEY`, `value_json TEXT NOT NULL`, `updated_at TEXT NOT NULL`)
2. `owner_credentials` (`id INTEGER PRIMARY KEY CHECK (id = 1)`, `pin_hash TEXT NOT NULL`, `updated_at TEXT NOT NULL`)
3. `categories` (`id TEXT PRIMARY KEY`, `name TEXT NOT NULL UNIQUE`, `sort_order INTEGER NOT NULL DEFAULT 0`, `created_at TEXT NOT NULL`)
4. `products` (`id TEXT PRIMARY KEY`, `category_id TEXT REFERENCES categories(id)`, `sku TEXT`, `barcode TEXT UNIQUE`, `name TEXT NOT NULL`, `unit TEXT NOT NULL`, `purchase_price INTEGER NOT NULL`, `selling_price INTEGER NOT NULL`, `stock_quantity REAL NOT NULL`, `minimum_stock_alert REAL NOT NULL`, `custom_attributes_json TEXT NOT NULL DEFAULT '{}'`, `price_updated_at TEXT NOT NULL`, `is_archived INTEGER NOT NULL DEFAULT 0`, `created_at TEXT NOT NULL`, `updated_at TEXT NOT NULL`)
5. `price_history` (`id TEXT PRIMARY KEY`, `product_id TEXT NOT NULL REFERENCES products(id)`, `previous_selling_price INTEGER NOT NULL`, `new_selling_price INTEGER NOT NULL`, `change_reason TEXT NOT NULL`, `created_at TEXT NOT NULL`)
6. `customers` (`id TEXT PRIMARY KEY`, `full_name TEXT NOT NULL`, `phone_number TEXT NOT NULL`, `secondary_phone TEXT`, `notes TEXT`, `balance INTEGER NOT NULL DEFAULT 0`, `is_archived INTEGER NOT NULL DEFAULT 0`, `created_at TEXT NOT NULL`, `updated_at TEXT NOT NULL`)
7. `sales` (`id TEXT PRIMARY KEY`, `invoice_number INTEGER NOT NULL UNIQUE`, `customer_id TEXT REFERENCES customers(id)`, `subtotal_amount INTEGER NOT NULL`, `discount_amount INTEGER NOT NULL DEFAULT 0`, `total_amount INTEGER NOT NULL`, `paid_amount INTEGER NOT NULL`, `payment_method TEXT NOT NULL`, `status TEXT NOT NULL`, `notes TEXT`, `created_at TEXT NOT NULL`)
8. `sale_items` (`id TEXT PRIMARY KEY`, `sale_id TEXT NOT NULL REFERENCES sales(id)`, `product_id TEXT NOT NULL REFERENCES products(id)`, `product_name_snapshot TEXT NOT NULL`, `quantity REAL NOT NULL`, `unit_purchase_price INTEGER NOT NULL`, `unit_selling_price INTEGER NOT NULL`, `line_total INTEGER NOT NULL`)
9. `repair_tickets` (`id TEXT PRIMARY KEY`, `ticket_number INTEGER NOT NULL UNIQUE`, `customer_id TEXT NOT NULL REFERENCES customers(id)`, `device_name TEXT NOT NULL`, `device_serial TEXT`, `reported_issue TEXT NOT NULL`, `technician_notes TEXT`, `status TEXT NOT NULL`, `estimated_cost INTEGER NOT NULL DEFAULT 0`, `labor_fee INTEGER NOT NULL DEFAULT 0`, `deposit_paid INTEGER NOT NULL DEFAULT 0`, `settlement_paid_amount INTEGER NOT NULL DEFAULT 0`, `received_at TEXT NOT NULL`, `completed_at TEXT`, `delivered_at TEXT`, `updated_at TEXT NOT NULL`)
10. `repair_parts` (`id TEXT PRIMARY KEY`, `repair_ticket_id TEXT NOT NULL REFERENCES repair_tickets(id)`, `product_id TEXT NOT NULL REFERENCES products(id)`, `product_name_snapshot TEXT NOT NULL`, `quantity REAL NOT NULL`, `unit_purchase_price INTEGER NOT NULL`, `unit_selling_price INTEGER NOT NULL`, `created_at TEXT NOT NULL`)
11. `expenses` (`id TEXT PRIMARY KEY`, `category TEXT NOT NULL`, `title TEXT NOT NULL`, `amount INTEGER NOT NULL`, `notes TEXT`, `expense_date TEXT NOT NULL`, `created_at TEXT NOT NULL`)
12. `customer_ledger_entries` (`id TEXT PRIMARY KEY`, `customer_id TEXT NOT NULL REFERENCES customers(id)`, `entry_kind TEXT NOT NULL`, `amount INTEGER NOT NULL`, `reference_id TEXT`, `notes TEXT`, `created_at TEXT NOT NULL`)
13. `backup_records` (`id TEXT PRIMARY KEY`, `file_path TEXT NOT NULL`, `file_size_bytes INTEGER NOT NULL`, `backup_kind TEXT NOT NULL`, `jalali_week_key TEXT NOT NULL`, `created_at TEXT NOT NULL`)

All monetary columns store integer amounts in the shop's configured base currency (`Toman` or `Rial`) to prevent floating-point rounding drift.

---

## 5. Non-Goals (MVP Scope Guardrails)

- No multi-user roles or cloud sync in MVP.
- No Iranian tax authority (سامانه مودیان) API integration.
- No raw ESC/POS USB driver bypassing OS print spooler in MVP (OS print dialog + CSS `80mm` / `A5` / `A4` layouts cover all Windows/Linux printers reliably).
