use crate::domain::error::ApplicationError;
use crate::domain::jalali::{format_jalali_week_key, local_today_naive_date};
use crate::domain::models::{
    CashflowPeriod, CashflowReport, DashboardSummary, ExpenseInput, ExpenseRecord,
};
use crate::domain::validation::{validate_expense_input, validate_required_text};
use crate::infrastructure::{database::DatabaseHandle, reports_repository, settings_repository};

pub fn get_dashboard_summary(
    database_handle: &DatabaseHandle,
) -> Result<DashboardSummary, ApplicationError> {
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    let current_week_key = format_jalali_week_key(local_today_naive_date());
    reports_repository::compute_dashboard_summary(
        database_handle,
        configuration.stale_price_threshold_days,
        &current_week_key,
    )
}

pub fn get_cashflow_report(
    database_handle: &DatabaseHandle,
    period: CashflowPeriod,
) -> Result<CashflowReport, ApplicationError> {
    reports_repository::build_cashflow_report(database_handle, period)
}

pub fn create_expense(
    database_handle: &DatabaseHandle,
    input: ExpenseInput,
) -> Result<ExpenseRecord, ApplicationError> {
    validate_expense_input(&input)?;
    reports_repository::create_expense(database_handle, &input)
}

pub fn delete_expense(
    database_handle: &DatabaseHandle,
    expense_id: &str,
) -> Result<(), ApplicationError> {
    validate_required_text(expense_id, 1, 80)?;
    reports_repository::delete_expense(database_handle, expense_id)
}

pub fn list_expenses(
    database_handle: &DatabaseHandle,
    limit: Option<usize>,
) -> Result<Vec<ExpenseRecord>, ApplicationError> {
    reports_repository::list_expenses(database_handle, limit.unwrap_or(50).min(200))
}
