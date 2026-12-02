use crate::domain::error::ApplicationError;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, Transaction};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const INITIAL_SCHEMA_SQL: &str = r#"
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
"#;

#[derive(Default)]
struct PinAttemptState {
    consecutive_failures: u32,
    locked_until: Option<DateTime<Utc>>,
}

pub struct DatabaseHandle {
    database_path: PathBuf,
    default_backup_directory: PathBuf,
    connection: Mutex<Connection>,
    pin_attempt_state: Mutex<PinAttemptState>,
}

const MAXIMUM_CONSECUTIVE_PIN_FAILURES: u32 = 5;
const PIN_LOCKOUT_SECONDS: i64 = 30;

impl DatabaseHandle {
    pub fn open_and_migrate(
        database_path: &Path,
        default_backup_directory: &Path,
    ) -> Result<Self, ApplicationError> {
        if let Some(parent_directory) = database_path.parent() {
            fs::create_dir_all(parent_directory)?;
        }
        fs::create_dir_all(default_backup_directory)?;

        let connection = Connection::open(database_path)?;
        connection.execute_batch(INITIAL_SCHEMA_SQL)?;
        run_schema_migrations(&connection)?;

        Ok(Self {
            database_path: database_path.to_path_buf(),
            default_backup_directory: default_backup_directory.to_path_buf(),
            connection: Mutex::new(connection),
            pin_attempt_state: Mutex::new(PinAttemptState::default()),
        })
    }

    pub fn ensure_pin_attempt_allowed(&self) -> Result<(), ApplicationError> {
        let mut guard = self
            .pin_attempt_state
            .lock()
            .map_err(|_| ApplicationError::BackupFailed("pin limiter lock poisoned".to_string()))?;
        if let Some(locked_until) = guard.locked_until {
            let remaining = (locked_until - Utc::now()).num_seconds();
            if remaining > 0 {
                return Err(ApplicationError::AuthenticationRateLimited {
                    remaining_seconds: remaining as u64,
                });
            }
            guard.consecutive_failures = 0;
            guard.locked_until = None;
        }
        Ok(())
    }

    pub fn record_pin_attempt_outcome(&self, is_success: bool) {
        let Ok(mut guard) = self.pin_attempt_state.lock() else {
            return;
        };
        if is_success {
            guard.consecutive_failures = 0;
            guard.locked_until = None;
            return;
        }
        guard.consecutive_failures = guard.consecutive_failures.saturating_add(1);
        if guard.consecutive_failures >= MAXIMUM_CONSECUTIVE_PIN_FAILURES {
            guard.locked_until = Some(Utc::now() + chrono::Duration::seconds(PIN_LOCKOUT_SECONDS));
        }
    }

    pub fn default_backup_directory(&self) -> &Path {
        &self.default_backup_directory
    }

    pub fn with_connection<T>(
        &self,
        operation: impl FnOnce(&Connection) -> Result<T, ApplicationError>,
    ) -> Result<T, ApplicationError> {
        let guard = self
            .connection
            .lock()
            .map_err(|_| ApplicationError::BackupFailed("database lock poisoned".to_string()))?;
        operation(&guard)
    }

    pub fn with_transaction<T>(
        &self,
        operation: impl FnOnce(&Transaction<'_>) -> Result<T, ApplicationError>,
    ) -> Result<T, ApplicationError> {
        let mut guard = self
            .connection
            .lock()
            .map_err(|_| ApplicationError::BackupFailed("database lock poisoned".to_string()))?;
        let transaction = guard.transaction()?;
        let outcome = operation(&transaction)?;
        transaction.commit()?;
        Ok(outcome)
    }

    pub fn verify_health(&self) -> Result<bool, ApplicationError> {
        self.with_connection(|connection| {
            let outcome: String =
                connection.query_row("PRAGMA quick_check;", [], |row| row.get(0))?;
            Ok(outcome == "ok")
        })
    }

    pub fn vacuum_into_file(&self, target_path: &Path) -> Result<(), ApplicationError> {
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }
        if target_path.exists() {
            fs::remove_file(target_path)?;
        }

        let target_string = target_path.to_string_lossy().to_string();
        self.with_connection(|connection| {
            connection.execute("VACUUM INTO ?1", params![target_string])?;
            Ok(())
        })
    }

    pub fn replace_from_validated_backup(
        &self,
        backup_file_path: &Path,
        pre_restore_snapshot_path: &Path,
    ) -> Result<(), ApplicationError> {
        verify_backup_sqlite_integrity(backup_file_path)?;
        self.vacuum_into_file(pre_restore_snapshot_path)?;

        let mut guard = self
            .connection
            .lock()
            .map_err(|_| ApplicationError::BackupFailed("database lock poisoned".to_string()))?;

        // Swap out the live file handle into an in-memory connection before overwriting on disk
        // so Windows file locking cannot reject replacing the active SQLite file.
        let placeholder = Connection::open_in_memory()?;
        let previous = std::mem::replace(&mut *guard, placeholder);
        drop(previous);

        remove_sqlite_sidecar_files(&self.database_path)?;
        fs::copy(backup_file_path, &self.database_path)?;

        let reopened = Connection::open(&self.database_path)?;
        reopened.execute_batch(INITIAL_SCHEMA_SQL)?;
        run_schema_migrations(&reopened)?;
        *guard = reopened;

        Ok(())
    }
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

pub fn verify_backup_sqlite_integrity(backup_file_path: &Path) -> Result<(), ApplicationError> {
    if !backup_file_path.exists() || !backup_file_path.is_file() {
        return Err(ApplicationError::BackupFailed(
            "backup file missing".to_string(),
        ));
    }

    let inspection = Connection::open(backup_file_path)?;
    let check_result: String =
        inspection.query_row("PRAGMA integrity_check;", [], |row| row.get(0))?;
    if check_result != "ok" {
        return Err(ApplicationError::BackupFailed(
            "backup integrity check failed".to_string(),
        ));
    }

    let has_settings_table: i64 = inspection.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='app_settings';",
        [],
        |row| row.get(0),
    )?;
    if has_settings_table == 0 {
        return Err(ApplicationError::BackupFailed(
            "not a valid dokkan database".to_string(),
        ));
    }

    Ok(())
}

fn remove_sqlite_sidecar_files(database_path: &Path) -> Result<(), ApplicationError> {
    let base = database_path.to_string_lossy();
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{base}{suffix}"));
        if sidecar.exists() {
            fs::remove_file(sidecar)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn integration_opens_sqlite_vacuums_and_restores_safely() {
        let temporary_directory = tempdir().expect("temp dir must be created");
        let database_path = temporary_directory.path().join("dokkan-test.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("database should open and migrate cleanly");

        handle
            .with_connection(|connection| {
                connection.execute(
                    "INSERT INTO categories (id, name, sort_order, created_at) VALUES (?1, ?2, ?3, ?4)",
                    params!["cat-1", "Electrical", 1, "2026-12-02T12:00:00Z"],
                )?;
                Ok(())
            })
            .expect("insert category");

        let backup_file = backup_directory.join("snapshot.sqlite");
        handle
            .vacuum_into_file(&backup_file)
            .expect("vacuum into snapshot");
        assert!(backup_file.exists());

        handle
            .with_connection(|connection| {
                connection.execute("DELETE FROM categories WHERE id = 'cat-1'", [])?;
                Ok(())
            })
            .expect("delete category");

        let pre_restore_file = backup_directory.join("pre-restore.sqlite");
        handle
            .replace_from_validated_backup(&backup_file, &pre_restore_file)
            .expect("restore should succeed");

        assert!(pre_restore_file.exists());
        let restored_count: i64 = handle
            .with_connection(|connection| {
                let count = connection.query_row(
                    "SELECT COUNT(*) FROM categories WHERE id = 'cat-1'",
                    [],
                    |row| row.get(0),
                )?;
                Ok(count)
            })
            .expect("query restored row");
        assert_eq!(restored_count, 1);
    }
}
