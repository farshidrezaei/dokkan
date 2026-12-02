use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("Invalid input: {translation_key}")]
    InvalidInput {
        translation_key: &'static str,
        details: Option<String>,
    },

    #[error("Entity not found: {0}")]
    NotFound(String),

    #[error("Conflict: {translation_key}")]
    Conflict { translation_key: &'static str },

    #[error("Database failure: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Filesystem failure: {0}")]
    Filesystem(#[from] std::io::Error),

    #[error("Authentication failed")]
    AuthenticationFailed,

    #[error("Authentication rate limited for {remaining_seconds} seconds")]
    AuthenticationRateLimited { remaining_seconds: u64 },

    #[error("Backup operation failed: {0}")]
    BackupFailed(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationErrorPayload {
    pub code: &'static str,
    pub translation_key: &'static str,
    pub details: Option<String>,
}

impl From<ApplicationError> for ApplicationErrorPayload {
    fn from(error: ApplicationError) -> Self {
        match error {
            ApplicationError::InvalidInput {
                translation_key,
                details,
            } => Self {
                code: "INVALID_INPUT",
                translation_key,
                details,
            },
            ApplicationError::NotFound(details) => Self {
                code: "NOT_FOUND",
                translation_key: "errors.notFound",
                details: Some(details),
            },
            ApplicationError::Conflict { translation_key } => Self {
                code: "CONFLICT",
                translation_key,
                details: None,
            },
            ApplicationError::Database(_) => Self {
                code: "DATABASE_FAILURE",
                translation_key: "errors.databaseFailure",
                details: None,
            },
            ApplicationError::Filesystem(_) => Self {
                code: "FILESYSTEM_FAILURE",
                translation_key: "errors.unexpected",
                details: None,
            },
            ApplicationError::AuthenticationFailed => Self {
                code: "AUTHENTICATION_FAILED",
                translation_key: "errors.authenticationFailed",
                details: None,
            },
            ApplicationError::AuthenticationRateLimited { remaining_seconds } => Self {
                code: "AUTHENTICATION_RATE_LIMITED",
                translation_key: "errors.tooManyPinAttempts",
                details: Some(remaining_seconds.to_string()),
            },
            ApplicationError::BackupFailed(_) => Self {
                code: "BACKUP_FAILED",
                translation_key: "errors.backupFailed",
                details: None,
            },
        }
    }
}
