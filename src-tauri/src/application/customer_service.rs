use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CustomerHistory, CustomerInput, CustomerLedgerAdjustmentInput, CustomerRecord,
    CustomerSearchFilter, CustomerSearchResult,
};
use crate::domain::validation::{
    validate_customer_input, validate_customer_ledger_adjustment, validate_required_text,
};
use crate::infrastructure::{
    customer_repository, database::DatabaseHandle, repair_repository, sales_repository,
};

pub fn list_customers(
    database_handle: &DatabaseHandle,
    include_archived: bool,
) -> Result<Vec<CustomerRecord>, ApplicationError> {
    customer_repository::list_customers(database_handle, include_archived)
}

pub fn search_customers(
    database_handle: &DatabaseHandle,
    filter: CustomerSearchFilter,
) -> Result<CustomerSearchResult, ApplicationError> {
    customer_repository::search_customers(database_handle, &filter)
}

pub fn find_customer_by_phone(
    database_handle: &DatabaseHandle,
    phone_number: &str,
) -> Result<Option<CustomerRecord>, ApplicationError> {
    customer_repository::find_customer_by_phone(database_handle, phone_number)
}

pub fn save_customer(
    database_handle: &DatabaseHandle,
    input: CustomerInput,
) -> Result<CustomerRecord, ApplicationError> {
    validate_customer_input(&input)?;
    customer_repository::upsert_customer(database_handle, &input)
}

pub fn set_customer_archived(
    database_handle: &DatabaseHandle,
    customer_id: &str,
    is_archived: bool,
) -> Result<(), ApplicationError> {
    validate_required_text(customer_id, 1, 80)?;
    customer_repository::set_customer_archived(database_handle, customer_id, is_archived)
}

pub fn adjust_customer_ledger(
    database_handle: &DatabaseHandle,
    input: CustomerLedgerAdjustmentInput,
) -> Result<CustomerRecord, ApplicationError> {
    validate_customer_ledger_adjustment(&input)?;
    customer_repository::record_customer_ledger_adjustment(database_handle, &input)
}

pub fn get_customer_history(
    database_handle: &DatabaseHandle,
    customer_id: &str,
) -> Result<CustomerHistory, ApplicationError> {
    validate_required_text(customer_id, 1, 80)?;
    let customer = customer_repository::get_customer_by_id(database_handle, customer_id)?
        .ok_or_else(|| ApplicationError::NotFound(customer_id.to_string()))?;
    let ledger_entries =
        customer_repository::list_customer_ledger_entries(database_handle, customer_id)?;
    let recent_sales = sales_repository::list_recent_sales(database_handle, Some(customer_id), 50)?;
    let repair_tickets =
        repair_repository::list_repair_tickets(database_handle, Some(customer_id))?;

    Ok(CustomerHistory {
        customer,
        ledger_entries,
        recent_sales,
        repair_tickets,
    })
}

pub fn permanently_delete_customer(
    database_handle: &DatabaseHandle,
    customer_id: &str,
) -> Result<(), ApplicationError> {
    validate_required_text(customer_id, 1, 80)?;
    customer_repository::permanently_delete_customer(database_handle, customer_id)
}
