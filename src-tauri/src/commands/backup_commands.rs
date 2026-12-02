use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::BackupRecord;
use crate::infrastructure::{backup_repository, database::DatabaseHandle};
use crate::services::backup_service;
use tauri::State;

#[tauri::command]
pub fn list_backup_records(
    database_state: State<'_, DatabaseHandle>,
) -> Result<Vec<BackupRecord>, ApplicationErrorPayload> {
    backup_repository::list_backup_records(&database_state).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn create_manual_backup(
    database_state: State<'_, DatabaseHandle>,
    override_directory: Option<String>,
) -> Result<BackupRecord, ApplicationErrorPayload> {
    backup_service::create_manual_backup(&database_state, override_directory.as_deref())
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn restore_from_backup_file(
    database_state: State<'_, DatabaseHandle>,
    backup_file_path: String,
) -> Result<(), ApplicationErrorPayload> {
    backup_service::restore_from_backup_file(&database_state, &backup_file_path)
        .map_err(ApplicationErrorPayload::from)
}
