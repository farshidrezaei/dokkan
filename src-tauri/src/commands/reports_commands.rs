use crate::application::reports_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    CashflowPeriod, CashflowReport, DashboardSummary, ExpenseInput, ExpenseRecord,
    InventoryValuationSummary, TopSellingProductStat, UpdateExpenseInput,
};
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn get_dashboard_summary(
    database_state: State<'_, DatabaseHandle>,
) -> Result<DashboardSummary, ApplicationErrorPayload> {
    reports_service::get_dashboard_summary(&database_state).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn get_cashflow_report(
    database_state: State<'_, DatabaseHandle>,
    period: CashflowPeriod,
    start_date: Option<String>,
    end_date: Option<String>,
) -> Result<CashflowReport, ApplicationErrorPayload> {
    reports_service::get_cashflow_report(&database_state, period, start_date, end_date)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn create_expense(
    database_state: State<'_, DatabaseHandle>,
    input: ExpenseInput,
) -> Result<ExpenseRecord, ApplicationErrorPayload> {
    reports_service::create_expense(&database_state, input).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn update_expense(
    database_state: State<'_, DatabaseHandle>,
    input: UpdateExpenseInput,
) -> Result<ExpenseRecord, ApplicationErrorPayload> {
    reports_service::update_expense(&database_state, input).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn delete_expense(
    database_state: State<'_, DatabaseHandle>,
    expense_id: String,
) -> Result<(), ApplicationErrorPayload> {
    reports_service::delete_expense(&database_state, &expense_id)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_expenses(
    database_state: State<'_, DatabaseHandle>,
    limit: Option<usize>,
) -> Result<Vec<ExpenseRecord>, ApplicationErrorPayload> {
    reports_service::list_expenses(&database_state, limit).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn get_inventory_valuation(
    database_state: State<'_, DatabaseHandle>,
) -> Result<InventoryValuationSummary, ApplicationErrorPayload> {
    reports_service::get_inventory_valuation(&database_state)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_top_selling_products(
    database_state: State<'_, DatabaseHandle>,
    limit: Option<usize>,
) -> Result<Vec<TopSellingProductStat>, ApplicationErrorPayload> {
    reports_service::list_top_selling_products(&database_state, limit)
        .map_err(ApplicationErrorPayload::from)
}
