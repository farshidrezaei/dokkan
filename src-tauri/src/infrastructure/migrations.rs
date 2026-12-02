use crate::domain::error::ApplicationError;
use rusqlite::Connection;

pub const INITIAL_SCHEMA_SQL: &str = r#"
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS owner_credentials (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    pin_hash TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS categories (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS products (
    id TEXT PRIMARY KEY,
    category_id TEXT REFERENCES categories(id),
    sku TEXT,
    barcode TEXT UNIQUE,
    name TEXT NOT NULL,
    unit TEXT NOT NULL,
    purchase_price INTEGER NOT NULL,
    selling_price INTEGER NOT NULL,
    stock_quantity REAL NOT NULL,
    minimum_stock_alert REAL NOT NULL,
    custom_attributes_json TEXT NOT NULL DEFAULT '{}',
    price_updated_at TEXT NOT NULL,
    is_archived INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS price_history (
    id TEXT PRIMARY KEY,
    product_id TEXT NOT NULL REFERENCES products(id),
    previous_selling_price INTEGER NOT NULL,
    new_selling_price INTEGER NOT NULL,
    change_reason TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS customers (
    id TEXT PRIMARY KEY,
    full_name TEXT NOT NULL,
    phone_number TEXT NOT NULL,
    secondary_phone TEXT,
    notes TEXT,
    balance INTEGER NOT NULL DEFAULT 0,
    is_archived INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sales (
    id TEXT PRIMARY KEY,
    invoice_number INTEGER NOT NULL UNIQUE,
    customer_id TEXT REFERENCES customers(id),
    subtotal_amount INTEGER NOT NULL,
    discount_amount INTEGER NOT NULL DEFAULT 0,
    total_amount INTEGER NOT NULL,
    paid_amount INTEGER NOT NULL,
    payment_method TEXT NOT NULL,
    status TEXT NOT NULL,
    notes TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sale_items (
    id TEXT PRIMARY KEY,
    sale_id TEXT NOT NULL REFERENCES sales(id),
    product_id TEXT NOT NULL REFERENCES products(id),
    product_name_snapshot TEXT NOT NULL,
    quantity REAL NOT NULL,
    unit_purchase_price INTEGER NOT NULL,
    unit_selling_price INTEGER NOT NULL,
    line_total INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS repair_tickets (
    id TEXT PRIMARY KEY,
    ticket_number INTEGER NOT NULL UNIQUE,
    customer_id TEXT NOT NULL REFERENCES customers(id),
    device_name TEXT NOT NULL,
    device_serial TEXT,
    reported_issue TEXT NOT NULL,
    technician_notes TEXT,
    status TEXT NOT NULL,
    estimated_cost INTEGER NOT NULL DEFAULT 0,
    labor_fee INTEGER NOT NULL DEFAULT 0,
    deposit_paid INTEGER NOT NULL DEFAULT 0,
    settlement_paid_amount INTEGER NOT NULL DEFAULT 0,
    received_at TEXT NOT NULL,
    completed_at TEXT,
    delivered_at TEXT,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS repair_parts (
    id TEXT PRIMARY KEY,
    repair_ticket_id TEXT NOT NULL REFERENCES repair_tickets(id),
    product_id TEXT NOT NULL REFERENCES products(id),
    product_name_snapshot TEXT NOT NULL,
    quantity REAL NOT NULL,
    unit_purchase_price INTEGER NOT NULL,
    unit_selling_price INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS expenses (
    id TEXT PRIMARY KEY,
    category TEXT NOT NULL,
    title TEXT NOT NULL,
    amount INTEGER NOT NULL,
    notes TEXT,
    expense_date TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS customer_ledger_entries (
    id TEXT PRIMARY KEY,
    customer_id TEXT NOT NULL REFERENCES customers(id),
    entry_kind TEXT NOT NULL,
    amount INTEGER NOT NULL,
    reference_id TEXT,
    notes TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS backup_records (
    id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL,
    file_size_bytes INTEGER NOT NULL,
    backup_kind TEXT NOT NULL,
    jalali_week_key TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS stock_movements (
    id TEXT PRIMARY KEY,
    product_id TEXT NOT NULL REFERENCES products(id),
    movement_kind TEXT NOT NULL,
    quantity_delta REAL NOT NULL,
    quantity_after REAL NOT NULL,
    reference_id TEXT,
    notes TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS purchase_invoices (
    id TEXT PRIMARY KEY,
    invoice_number INTEGER NOT NULL UNIQUE,
    supplier_name TEXT NOT NULL,
    total_amount INTEGER NOT NULL,
    notes TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS purchase_invoice_items (
    id TEXT PRIMARY KEY,
    purchase_invoice_id TEXT NOT NULL REFERENCES purchase_invoices(id),
    product_id TEXT NOT NULL REFERENCES products(id),
    product_name_snapshot TEXT NOT NULL,
    quantity REAL NOT NULL,
    unit_purchase_price INTEGER NOT NULL,
    line_total INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sale_returns (
    id TEXT PRIMARY KEY,
    sale_id TEXT NOT NULL REFERENCES sales(id),
    total_refund_amount INTEGER NOT NULL,
    notes TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sale_return_items (
    id TEXT PRIMARY KEY,
    sale_return_id TEXT NOT NULL REFERENCES sale_returns(id),
    sale_item_id TEXT NOT NULL REFERENCES sale_items(id),
    product_id TEXT NOT NULL REFERENCES products(id),
    quantity REAL NOT NULL,
    unit_selling_price INTEGER NOT NULL,
    line_total INTEGER NOT NULL
);
"#;

pub fn apply_initial_schema_and_migrations(connection: &Connection) -> Result<(), ApplicationError> {
    connection.execute_batch(INITIAL_SCHEMA_SQL)?;
    run_schema_migrations(connection)
}

fn run_schema_migrations(connection: &Connection) -> Result<(), ApplicationError> {
    let mut statement = connection.prepare("PRAGMA table_info(repair_tickets)")?;
    let columns = statement.query_map([], |row| row.get::<_, String>(1))?;
    let mut has_settlement_column = false;
    for column_result in columns {
        if column_result? == "settlement_paid_amount" {
            has_settlement_column = true;
            break;
        }
    }
    drop(statement);

    if !has_settlement_column {
        connection.execute(
            "ALTER TABLE repair_tickets ADD COLUMN settlement_paid_amount INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }

    Ok(())
}
