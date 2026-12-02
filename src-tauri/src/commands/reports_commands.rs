use crate::application::reports_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    CashflowPeriod, CashflowReport, DashboardSummary, ExpenseInput, ExpenseRecord,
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
) -> Result<CashflowReport, ApplicationErrorPayload> {
    reports_service::get_cashflow_report(&database_state, period)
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
