pub mod configuration_service;
pub mod customer_service;
pub mod inventory_service;
pub mod repair_service;
pub mod reports_service;
pub mod sales_service;

use crate::domain::error::ApplicationError;
use crate::infrastructure::database::DatabaseHandle;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationHealthStatus {
    pub is_database_healthy: bool,
    pub application_version: &'static str,
}

pub fn check_application_health(
    database_handle: &DatabaseHandle,
) -> Result<ApplicationHealthStatus, ApplicationError> {
    let is_database_healthy = database_handle.verify_health()?;
    Ok(ApplicationHealthStatus {
        is_database_healthy,
        application_version: env!("CARGO_PKG_VERSION"),
    })
}
