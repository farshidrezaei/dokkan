use crate::domain::error::ApplicationError;
use crate::domain::jalali::{
    format_jalali_date_slug, format_jalali_week_key, local_today_naive_date,
};
use crate::domain::models::BackupRecord;
use crate::domain::validation::validate_safe_backup_path;
use crate::infrastructure::{
    backup_repository,
    database::{verify_backup_sqlite_integrity, DatabaseHandle},
    settings_repository,
};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

const BACKUP_FILE_PREFIX: &str = "dokkan-backup-";
const PRE_RESTORE_PREFIX: &str = "dokkan-pre-restore-";

pub fn ensure_weekly_backup_if_needed(
    database_handle: &DatabaseHandle,
) -> Result<Option<BackupRecord>, ApplicationError> {
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    if !configuration.is_initialized {
        return Ok(None);
    }

    let today = local_today_naive_date();
    let current_week_key = format_jalali_week_key(today);
    if backup_repository::has_backup_for_jalali_week(database_handle, &current_week_key)? {
        return Ok(None);
    }

    let target_directory = resolve_backup_directory(database_handle, &configuration.backup_directory_path)?;
    let record = create_backup_snapshot(
        database_handle,
        &target_directory,
        "weekly_auto",
        configuration.backup_retention_weeks,
    )?;
    Ok(Some(record))
}

pub fn create_manual_backup(
    database_handle: &DatabaseHandle,
    override_directory: Option<&str>,
) -> Result<BackupRecord, ApplicationError> {
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    let target_directory = match override_directory.filter(|value| !value.trim().is_empty()) {
        Some(custom_path) => {
            validate_safe_backup_path(custom_path)?;
            PathBuf::from(custom_path.trim())
        }
        None => resolve_backup_directory(database_handle, &configuration.backup_directory_path)?,
    };

    create_backup_snapshot(
        database_handle,
        &target_directory,
        "manual",
        configuration.backup_retention_weeks,
    )
}

pub fn create_backup_snapshot(
    database_handle: &DatabaseHandle,
    target_directory: &Path,
    backup_kind: &str,
    retention_weeks: usize,
) -> Result<BackupRecord, ApplicationError> {
    let today = local_today_naive_date();
    let jalali_slug = format_jalali_date_slug(today);
    let jalali_week_key = format_jalali_week_key(today);
    let time_slug = Utc::now().format("%H%M%S").to_string();
    let file_name = format!("{BACKUP_FILE_PREFIX}{jalali_slug}-{time_slug}.sqlite");
    let target_file_path = target_directory.join(file_name);

    database_handle.vacuum_into_file(&target_file_path)?;
    verify_backup_sqlite_integrity(&target_file_path)?;
    let metadata = fs::metadata(&target_file_path)?;
    let file_size_bytes = metadata.len() as i64;

    let record = backup_repository::record_backup_entry(
        database_handle,
        &target_file_path,
        file_size_bytes,
        backup_kind,
        &jalali_week_key,
    )?;

    prune_rotated_backups(database_handle, retention_weeks)?;
    Ok(record)
}

pub fn restore_from_backup_file(
    database_handle: &DatabaseHandle,
    backup_file_path: &str,
) -> Result<(), ApplicationError> {
    validate_safe_backup_path(backup_file_path)?;
    let source_path = Path::new(backup_file_path.trim());

    let today = local_today_naive_date();
    let jalali_slug = format_jalali_date_slug(today);
    let time_slug = Utc::now().format("%H%M%S").to_string();
    let snapshot_name = format!("{PRE_RESTORE_PREFIX}{jalali_slug}-{time_slug}.sqlite");
    let pre_restore_path = database_handle.default_backup_directory().join(snapshot_name);

    database_handle.replace_from_validated_backup(source_path, &pre_restore_path)?;
    Ok(())
}

fn resolve_backup_directory(
    database_handle: &DatabaseHandle,
    configured_path: &str,
) -> Result<PathBuf, ApplicationError> {
    let trimmed = configured_path.trim();
    if trimmed.is_empty() {
        return Ok(database_handle.default_backup_directory().to_path_buf());
    }
    validate_safe_backup_path(trimmed)?;
    Ok(PathBuf::from(trimmed))
}

fn prune_rotated_backups(
    database_handle: &DatabaseHandle,
    retention_weeks: usize,
) -> Result<(), ApplicationError> {
    let keep_count = retention_weeks.max(1);
    let all_records = backup_repository::list_backup_records(database_handle)?;
    let weekly_records: Vec<_> = all_records
        .into_iter()
        .filter(|record| record.backup_kind == "weekly_auto")
        .collect();

    for stale_record in weekly_records.into_iter().skip(keep_count) {
        let path = Path::new(&stale_record.file_path);
        if path.exists()
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(BACKUP_FILE_PREFIX))
        {
            let _ = fs::remove_file(path);
        }
        backup_repository::delete_backup_record(database_handle, &stale_record.id)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::{CurrencyUnit, PrintPaperProfile, SetupShopInput};
    use crate::application::configuration_service::complete_initial_setup;
    use tempfile::tempdir;

    #[test]
    fn integration_weekly_backup_rotation_and_restore() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        complete_initial_setup(
            &handle,
            SetupShopInput {
                shop_name: "Alavi Electric".to_string(),
                phone_number: "09121234567".to_string(),
                address: "Tehran".to_string(),
                currency_unit: CurrencyUnit::Toman,
                has_repairs_module: true,
                print_paper_profile: PrintPaperProfile::Thermal80mm,
                backup_directory_path: backup_directory.to_string_lossy().to_string(),
                owner_pin: "1405".to_string(),
            },
        )
        .expect("setup shop");

        let first = ensure_weekly_backup_if_needed(&handle).expect("weekly backup");
        assert!(first.is_some());

        let second_same_week = ensure_weekly_backup_if_needed(&handle).expect("idempotent same week");
        assert!(second_same_week.is_none());

        let manual = create_manual_backup(&handle, None).expect("manual backup");
        assert!(Path::new(&manual.file_path).exists());

        restore_from_backup_file(&handle, &manual.file_path).expect("restore works cleanly");
        assert!(handle.verify_health().unwrap_or(false));
    }
}
