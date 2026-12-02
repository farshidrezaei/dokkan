use crate::configuration::DEFAULT_BACKUP_RETENTION_WEEKS;
use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CurrencyUnit, PrintPaperProfile, ShopConfiguration, ThemeMode, DEFAULT_AUTO_LOCK_MINUTES,
};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::{params, OptionalExtension};

const SHOP_CONFIGURATION_SETTING_KEY: &str = "shop_configuration";

pub fn default_shop_configuration(default_backup_directory: &str) -> ShopConfiguration {
    ShopConfiguration {
        shop_name: String::new(),
        phone_number: String::new(),
        address: String::new(),
        currency_unit: CurrencyUnit::Toman,
        has_repairs_module: true,
        stale_price_threshold_days: 30,
        print_paper_profile: PrintPaperProfile::Thermal80mm,
        backup_directory_path: default_backup_directory.to_string(),
        backup_retention_weeks: DEFAULT_BACKUP_RETENTION_WEEKS,
        theme_mode: ThemeMode::Light,
        custom_theme_tokens: None,
        auto_lock_minutes: DEFAULT_AUTO_LOCK_MINUTES,
        is_initialized: false,
    }
}

pub fn load_shop_configuration(
    database_handle: &DatabaseHandle,
) -> Result<ShopConfiguration, ApplicationError> {
    let default_backup = database_handle
        .default_backup_directory()
        .to_string_lossy()
        .to_string();

    database_handle.with_connection(|connection| {
        let value_json: Option<String> = connection
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = ?1",
                params![SHOP_CONFIGURATION_SETTING_KEY],
                |row| row.get(0),
            )
            .optional()?;

        match value_json {
            Some(raw_json) => serde_json::from_str::<ShopConfiguration>(&raw_json).map_err(|_| {
                ApplicationError::BackupFailed("invalid stored configuration".to_string())
            }),
            None => Ok(default_shop_configuration(&default_backup)),
        }
    })
}

pub fn save_shop_configuration(
    database_handle: &DatabaseHandle,
    configuration: &ShopConfiguration,
) -> Result<(), ApplicationError> {
    let serialized = serde_json::to_string(configuration)
        .map_err(|_| ApplicationError::BackupFailed("cannot serialize configuration".to_string()))?;
    let timestamp = Utc::now().to_rfc3339();

    database_handle.with_connection(|connection| {
        connection.execute(
            "INSERT INTO app_settings (key, value_json, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![SHOP_CONFIGURATION_SETTING_KEY, serialized, timestamp],
        )?;
        Ok(())
    })
}

pub fn save_owner_pin_hash(
    database_handle: &DatabaseHandle,
    pin_hash: &str,
) -> Result<(), ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();
    database_handle.with_connection(|connection| {
        connection.execute(
            "INSERT INTO owner_credentials (id, pin_hash, updated_at)
             VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET pin_hash = excluded.pin_hash, updated_at = excluded.updated_at",
            params![pin_hash, timestamp],
        )?;
        Ok(())
    })
}

pub fn load_owner_pin_hash(
    database_handle: &DatabaseHandle,
) -> Result<Option<String>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let hash: Option<String> = connection
            .query_row(
                "SELECT pin_hash FROM owner_credentials WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(hash)
    })
}
