use crate::domain::error::ApplicationError;
use crate::domain::models::BackupRecord;
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::params;
use std::path::Path;
use uuid::Uuid;

pub fn record_backup_entry(
    database_handle: &DatabaseHandle,
    file_path: &Path,
    file_size_bytes: i64,
    backup_kind: &str,
    jalali_week_key: &str,
) -> Result<BackupRecord, ApplicationError> {
    let identifier = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();
    let path_string = file_path.to_string_lossy().to_string();
    let file_name = file_path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path_string.clone());

    database_handle.with_connection(|connection| {
        connection.execute(
            "INSERT INTO backup_records (id, file_path, file_size_bytes, backup_kind, jalali_week_key, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                identifier,
                path_string,
                file_size_bytes,
                backup_kind,
                jalali_week_key,
                timestamp
            ],
        )?;
        Ok(())
    })?;

    Ok(BackupRecord {
        id: identifier,
        file_path: path_string,
        file_name,
        file_size_bytes,
        backup_kind: backup_kind.to_string(),
        jalali_week_key: jalali_week_key.to_string(),
        created_at: timestamp,
    })
}

pub fn list_backup_records(
    database_handle: &DatabaseHandle,
) -> Result<Vec<BackupRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, file_path, file_size_bytes, backup_kind, jalali_week_key, created_at
             FROM backup_records
             ORDER BY created_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            let file_path: String = row.get(1)?;
            let file_name = Path::new(&file_path)
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| file_path.clone());
            Ok(BackupRecord {
                id: row.get(0)?,
                file_path,
                file_name,
                file_size_bytes: row.get(2)?,
                backup_kind: row.get(3)?,
                jalali_week_key: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        let mut records = Vec::new();
        for row_result in rows {
            records.push(row_result?);
        }
        Ok(records)
    })
}

pub fn has_backup_for_jalali_week(
    database_handle: &DatabaseHandle,
    jalali_week_key: &str,
) -> Result<bool, ApplicationError> {
    database_handle.with_connection(|connection| {
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM backup_records WHERE jalali_week_key = ?1",
            params![jalali_week_key],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    })
}

pub fn delete_backup_record(
    database_handle: &DatabaseHandle,
    backup_id: &str,
) -> Result<(), ApplicationError> {
    database_handle.with_connection(|connection| {
        connection.execute("DELETE FROM backup_records WHERE id = ?1", params![backup_id])?;
        Ok(())
    })
}
