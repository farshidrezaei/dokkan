pub mod backup_commands;
pub mod configuration_commands;
pub mod customer_commands;
pub mod inventory_commands;
pub mod repair_commands;
pub mod reports_commands;
pub mod sales_commands;

use crate::application::{check_application_health, ApplicationHealthStatus};
use crate::domain::error::ApplicationErrorPayload;
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn get_application_health(
    database_state: State<'_, DatabaseHandle>,
) -> Result<ApplicationHealthStatus, ApplicationErrorPayload> {
    check_application_health(&database_state).map_err(ApplicationErrorPayload::from)
}
