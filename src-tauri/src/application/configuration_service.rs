use crate::domain::authentication::{hash_pin_code, verify_pin_code};
use crate::domain::error::ApplicationError;
use crate::domain::jalali::{format_jalali_week_key, local_today_naive_date};
use crate::domain::models::{
    BootstrapState, ChangePinInput, SetupShopInput, ShopConfiguration, ThemeMode,
    UpdateShopConfigurationInput, DEFAULT_AUTO_LOCK_MINUTES,
};
use crate::domain::validation::{
    validate_no_control_characters, validate_phone_number, validate_pin_code,
    validate_safe_backup_path, validate_shop_name, validate_theme_color_tokens,
    MAXIMUM_AUTO_LOCK_MINUTES, MAXIMUM_BACKUP_RETENTION_WEEKS, MAXIMUM_STALE_DAYS,
    MINIMUM_AUTO_LOCK_MINUTES, MINIMUM_BACKUP_RETENTION_WEEKS, MINIMUM_STALE_DAYS,
};
use crate::infrastructure::{backup_repository, database::DatabaseHandle, settings_repository};
use crate::services::backup_service;

pub fn get_bootstrap_state(
    database_handle: &DatabaseHandle,
) -> Result<BootstrapState, ApplicationError> {
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    let has_pin = settings_repository::load_owner_pin_hash(database_handle)?.is_some();
    let is_locked = configuration.is_initialized && has_pin;

    if configuration.is_initialized {
        let _ = backup_service::ensure_weekly_backup_if_needed(database_handle);
    }

    let current_week = format_jalali_week_key(local_today_naive_date());
    let has_weekly_backup =
        backup_repository::has_backup_for_jalali_week(database_handle, &current_week)?;

    Ok(BootstrapState {
        configuration,
        is_locked,
        has_weekly_backup,
    })
}

pub fn complete_initial_setup(
    database_handle: &DatabaseHandle,
    input: SetupShopInput,
) -> Result<ShopConfiguration, ApplicationError> {
    validate_shop_name(&input.shop_name)?;
    validate_phone_number(&input.phone_number)?;
    validate_no_control_characters(&input.address)?;
    validate_pin_code(&input.owner_pin)?;

    let backup_path = if input.backup_directory_path.trim().is_empty() {
        database_handle
            .default_backup_directory()
            .to_string_lossy()
            .to_string()
    } else {
        validate_safe_backup_path(&input.backup_directory_path)?;
        input.backup_directory_path.trim().to_string()
    };

    let existing = settings_repository::load_shop_configuration(database_handle)?;
    let pin_hash = hash_pin_code(input.owner_pin.trim())?;
    settings_repository::save_owner_pin_hash(database_handle, &pin_hash)?;

    let next_configuration = ShopConfiguration {
        shop_name: input.shop_name.trim().to_string(),
        phone_number: input.phone_number.trim().to_string(),
        address: input.address.trim().to_string(),
        currency_unit: input.currency_unit,
        has_repairs_module: input.has_repairs_module,
        stale_price_threshold_days: existing.stale_price_threshold_days,
        print_paper_profile: input.print_paper_profile,
        backup_directory_path: backup_path,
        backup_retention_weeks: existing.backup_retention_weeks,
        theme_mode: existing.theme_mode,
        custom_theme_tokens: existing.custom_theme_tokens,
        auto_lock_minutes: DEFAULT_AUTO_LOCK_MINUTES,
        is_initialized: true,
    };

    settings_repository::save_shop_configuration(database_handle, &next_configuration)?;
    Ok(next_configuration)
}

pub fn verify_owner_pin(
    database_handle: &DatabaseHandle,
    pin_code: &str,
) -> Result<bool, ApplicationError> {
    database_handle.ensure_pin_attempt_allowed()?;
    validate_pin_code(pin_code)?;
    let Some(stored_hash) = settings_repository::load_owner_pin_hash(database_handle)? else {
        database_handle.record_pin_attempt_outcome(false);
        return Err(ApplicationError::AuthenticationFailed);
    };
    let is_valid = verify_pin_code(pin_code.trim(), &stored_hash)?;
    database_handle.record_pin_attempt_outcome(is_valid);
    if !is_valid {
        return Err(ApplicationError::AuthenticationFailed);
    }
    Ok(true)
}

pub fn update_shop_configuration(
    database_handle: &DatabaseHandle,
    input: UpdateShopConfigurationInput,
) -> Result<ShopConfiguration, ApplicationError> {
    validate_shop_name(&input.shop_name)?;
    validate_phone_number(&input.phone_number)?;
    validate_no_control_characters(&input.address)?;

    if !(MINIMUM_STALE_DAYS..=MAXIMUM_STALE_DAYS).contains(&input.stale_price_threshold_days) {
        return Err(ApplicationError::InvalidInput {
            translation_key: "errors.validationFailure",
            details: None,
        });
    }

    if !(MINIMUM_BACKUP_RETENTION_WEEKS..=MAXIMUM_BACKUP_RETENTION_WEEKS)
        .contains(&input.backup_retention_weeks)
    {
        return Err(ApplicationError::InvalidInput {
            translation_key: "errors.validationFailure",
            details: None,
        });
    }

    if !(MINIMUM_AUTO_LOCK_MINUTES..=MAXIMUM_AUTO_LOCK_MINUTES).contains(&input.auto_lock_minutes) {
        return Err(ApplicationError::InvalidInput {
            translation_key: "errors.validationFailure",
            details: None,
        });
    }

    let backup_path = if input.backup_directory_path.trim().is_empty() {
        database_handle
            .default_backup_directory()
            .to_string_lossy()
            .to_string()
    } else {
        validate_safe_backup_path(&input.backup_directory_path)?;
        input.backup_directory_path.trim().to_string()
    };

    if input.theme_mode == ThemeMode::Custom {
        let Some(tokens) = input.custom_theme_tokens.as_ref() else {
            return Err(ApplicationError::InvalidInput {
                translation_key: "errors.validationFailure",
                details: None,
            });
        };
        validate_theme_color_tokens(tokens)?;
    }

    let existing = settings_repository::load_shop_configuration(database_handle)?;
    let updated = ShopConfiguration {
        shop_name: input.shop_name.trim().to_string(),
        phone_number: input.phone_number.trim().to_string(),
        address: input.address.trim().to_string(),
        currency_unit: input.currency_unit,
        has_repairs_module: input.has_repairs_module,
        stale_price_threshold_days: input.stale_price_threshold_days,
        print_paper_profile: input.print_paper_profile,
        backup_directory_path: backup_path,
        backup_retention_weeks: input.backup_retention_weeks,
        theme_mode: input.theme_mode,
        custom_theme_tokens: input.custom_theme_tokens,
        auto_lock_minutes: input.auto_lock_minutes,
        is_initialized: existing.is_initialized,
    };

    settings_repository::save_shop_configuration(database_handle, &updated)?;
    Ok(updated)
}

pub fn change_owner_pin(
    database_handle: &DatabaseHandle,
    input: ChangePinInput,
) -> Result<(), ApplicationError> {
    verify_owner_pin(database_handle, &input.current_pin)?;
    validate_pin_code(&input.new_pin)?;
    let next_hash = hash_pin_code(input.new_pin.trim())?;
    settings_repository::save_owner_pin_hash(database_handle, &next_hash)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::{CurrencyUnit, PrintPaperProfile, SetupShopInput};
    use tempfile::tempdir;

    #[test]
    fn integration_pin_verification_rate_limits_after_five_failures() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        complete_initial_setup(
            &handle,
            SetupShopInput {
                shop_name: "Test Shop".to_string(),
                phone_number: "09121112233".to_string(),
                address: "Tehran".to_string(),
                currency_unit: CurrencyUnit::Toman,
                has_repairs_module: true,
                print_paper_profile: PrintPaperProfile::Thermal80mm,
                backup_directory_path: backup_directory.to_string_lossy().to_string(),
                owner_pin: "1405".to_string(),
            },
        )
        .expect("setup shop");

        assert!(verify_owner_pin(&handle, "1405").expect("correct pin"));

        for _ in 0..5 {
            let attempt_error =
                verify_owner_pin(&handle, "9999").expect_err("wrong pin attempt");
            assert!(matches!(attempt_error, ApplicationError::AuthenticationFailed));
        }

        let lockout_error =
            verify_owner_pin(&handle, "1405").expect_err("should rate limit sixth attempt");
        assert!(matches!(
            lockout_error,
            ApplicationError::AuthenticationRateLimited { .. }
        ));
    }
}
