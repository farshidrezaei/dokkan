use crate::domain::error::ApplicationError;
use crate::infrastructure::migrations::apply_initial_schema_and_migrations;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, Transaction};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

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
        apply_initial_schema_and_migrations(&connection)?;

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
        apply_initial_schema_and_migrations(&reopened)?;
        *guard = reopened;

        Ok(())
    }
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
