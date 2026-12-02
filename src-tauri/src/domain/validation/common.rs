use crate::domain::error::ApplicationError;
use crate::domain::models::ThemeColorTokens;
use std::path::Path;

pub const MINIMUM_PIN_LENGTH: usize = 4;
pub const MAXIMUM_PIN_LENGTH: usize = 8;
pub const MINIMUM_SHOP_NAME_LENGTH: usize = 2;
pub const MAXIMUM_SHOP_NAME_LENGTH: usize = 120;
pub const MINIMUM_PHONE_LENGTH: usize = 7;
pub const MAXIMUM_PHONE_LENGTH: usize = 15;
pub const MINIMUM_PERCENTAGE_CHANGE: f64 = -90.0;
pub const MAXIMUM_PERCENTAGE_CHANGE: f64 = 500.0;
pub const MAXIMUM_TEXT_FIELD_LENGTH: usize = 500;
pub const MINIMUM_STALE_DAYS: i64 = 1;
pub const MAXIMUM_STALE_DAYS: i64 = 365;
pub const MINIMUM_BACKUP_RETENTION_WEEKS: usize = 1;
pub const MAXIMUM_BACKUP_RETENTION_WEEKS: usize = 52;
pub const MINIMUM_AUTO_LOCK_MINUTES: usize = 0;
pub const MAXIMUM_AUTO_LOCK_MINUTES: usize = 240;

pub fn validate_no_control_characters(value: &str) -> Result<(), ApplicationError> {
    if value
        .chars()
        .any(|character| character == '\0' || character.is_control())
    {
        return Err(ApplicationError::InvalidInput {
            translation_key: "errors.validationFailure",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_required_text(
    value: &str,
    minimum_length: usize,
    maximum_length: usize,
) -> Result<(), ApplicationError> {
    validate_no_control_characters(value)?;
    let count = value.trim().chars().count();
    if !(minimum_length..=maximum_length).contains(&count) {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.required",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_optional_text(value: Option<&str>) -> Result<(), ApplicationError> {
    if let Some(text) = value {
        if text.chars().any(|character| character == '\0') {
            return Err(ApplicationError::InvalidInput {
                translation_key: "errors.validationFailure",
                details: None,
            });
        }
        if text.trim().chars().count() > MAXIMUM_TEXT_FIELD_LENGTH {
            return Err(ApplicationError::InvalidInput {
                translation_key: "errors.validationFailure",
                details: None,
            });
        }
    }
    Ok(())
}

pub fn validate_pin_code(pin_code: &str) -> Result<(), ApplicationError> {
    validate_no_control_characters(pin_code)?;
    let trimmed = pin_code.trim();
    let is_valid_length = (MINIMUM_PIN_LENGTH..=MAXIMUM_PIN_LENGTH).contains(&trimmed.len());
    let is_digits_only = trimmed.chars().all(|character| character.is_ascii_digit());

    if !is_valid_length || !is_digits_only {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.invalidPin",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_shop_name(shop_name: &str) -> Result<(), ApplicationError> {
    validate_required_text(shop_name, MINIMUM_SHOP_NAME_LENGTH, MAXIMUM_SHOP_NAME_LENGTH)
}

pub fn validate_phone_number(phone_number: &str) -> Result<(), ApplicationError> {
    validate_no_control_characters(phone_number)?;
    let trimmed = phone_number.trim();
    let is_valid_length = (MINIMUM_PHONE_LENGTH..=MAXIMUM_PHONE_LENGTH).contains(&trimmed.len());
    let is_valid_characters = trimmed
        .chars()
        .all(|character| character.is_ascii_digit() || matches!(character, '+' | '-' | ' '));

    if !is_valid_length || !is_valid_characters {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.invalidPhone",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_non_negative_amount(amount: i64) -> Result<(), ApplicationError> {
    if amount < 0 {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.nonNegativeNumber",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_positive_amount(amount: i64) -> Result<(), ApplicationError> {
    if amount <= 0 {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.positiveQuantity",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_non_negative_quantity(quantity: f64) -> Result<(), ApplicationError> {
    if !quantity.is_finite() || quantity < 0.0 {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.nonNegativeNumber",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_positive_quantity(quantity: f64) -> Result<(), ApplicationError> {
    if !quantity.is_finite() || quantity <= 0.0 {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.positiveQuantity",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_bulk_price_percentage(percentage: f64) -> Result<(), ApplicationError> {
    if !percentage.is_finite()
        || !(MINIMUM_PERCENTAGE_CHANGE..=MAXIMUM_PERCENTAGE_CHANGE).contains(&percentage)
    {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.invalidPercentage",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_safe_backup_path(raw_path: &str) -> Result<(), ApplicationError> {
    validate_no_control_characters(raw_path)?;
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.invalidPath",
            details: None,
        });
    }

    let path = Path::new(trimmed);
    let has_parent_traversal = path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir));

    if has_parent_traversal {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.invalidPath",
            details: None,
        });
    }

    Ok(())
}

pub fn validate_hex_color(value: &str) -> Result<(), ApplicationError> {
    validate_no_control_characters(value)?;
    let trimmed = value.trim();
    let bytes = trimmed.as_bytes();
    let is_valid = bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit());

    if !is_valid {
        return Err(ApplicationError::InvalidInput {
            translation_key: "errors.validationFailure",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_theme_color_tokens(tokens: &ThemeColorTokens) -> Result<(), ApplicationError> {
    for color in [
        &tokens.background,
        &tokens.surface,
        &tokens.surface_elevated,
        &tokens.border,
        &tokens.foreground,
        &tokens.muted,
        &tokens.primary,
        &tokens.primary_foreground,
        &tokens.accent,
    ] {
        validate_hex_color(color)?;
    }
    Ok(())
}
