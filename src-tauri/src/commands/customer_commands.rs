use crate::application::customer_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    CustomerHistory, CustomerInput, CustomerLedgerAdjustmentInput, CustomerRecord,
    CustomerSearchFilter, CustomerSearchResult,
};
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn list_customers(
    database_state: State<'_, DatabaseHandle>,
    include_archived: bool,
) -> Result<Vec<CustomerRecord>, ApplicationErrorPayload> {
    customer_service::list_customers(&database_state, include_archived)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn search_customers(
    database_state: State<'_, DatabaseHandle>,
    filter: CustomerSearchFilter,
) -> Result<CustomerSearchResult, ApplicationErrorPayload> {
    customer_service::search_customers(&database_state, filter)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn find_customer_by_phone(
    database_state: State<'_, DatabaseHandle>,
    phone_number: String,
) -> Result<Option<CustomerRecord>, ApplicationErrorPayload> {
    customer_service::find_customer_by_phone(&database_state, &phone_number)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn save_customer(
    database_state: State<'_, DatabaseHandle>,
    input: CustomerInput,
) -> Result<CustomerRecord, ApplicationErrorPayload> {
    customer_service::save_customer(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn set_customer_archived(
    database_state: State<'_, DatabaseHandle>,
    customer_id: String,
    is_archived: bool,
) -> Result<(), ApplicationErrorPayload> {
    customer_service::set_customer_archived(&database_state, &customer_id, is_archived)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn adjust_customer_ledger(
    database_state: State<'_, DatabaseHandle>,
    input: CustomerLedgerAdjustmentInput,
) -> Result<CustomerRecord, ApplicationErrorPayload> {
    customer_service::adjust_customer_ledger(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn get_customer_history(
    database_state: State<'_, DatabaseHandle>,
    customer_id: String,
) -> Result<CustomerHistory, ApplicationErrorPayload> {
    customer_service::get_customer_history(&database_state, &customer_id)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn permanently_delete_customer(
    database_state: State<'_, DatabaseHandle>,
    customer_id: String,
) -> Result<(), ApplicationErrorPayload> {
    customer_service::permanently_delete_customer(&database_state, &customer_id)
        .map_err(ApplicationErrorPayload::from)
}
