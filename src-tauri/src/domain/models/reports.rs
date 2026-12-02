use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CashflowPeriod {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseInput {
    pub category: String,
    pub title: String,
    pub amount: i64,
    pub notes: Option<String>,
    pub expense_date: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateExpenseInput {
    pub id: String,
    pub category: String,
    pub title: String,
    pub amount: i64,
    pub notes: Option<String>,
    pub expense_date: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryValuationSummary {
    pub total_products_count: usize,
    pub total_stock_units: f64,
    pub total_cost_value: i64,
    pub total_retail_value: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopSellingProductStat {
    pub product_id: String,
    pub product_name: String,
    pub total_quantity_sold: f64,
    pub total_revenue: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseRecord {
    pub id: String,
    pub category: String,
    pub title: String,
    pub amount: i64,
    pub notes: Option<String>,
    pub expense_date: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CashflowSeriesPoint {
    pub label: String,
    pub income_amount: i64,
    pub expense_amount: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CashflowReport {
    pub total_sales_income: i64,
    pub total_repair_income: i64,
    pub total_expenses: i64,
    pub estimated_gross_profit: i64,
    pub net_cashflow: i64,
    pub series: Vec<CashflowSeriesPoint>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub today_sales_total: i64,
    pub today_expenses_total: i64,
    pub ready_repairs_count: usize,
    pub stale_prices_count: usize,
    pub low_stock_count: usize,
    pub is_weekly_backup_healthy: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRecord {
    pub id: String,
    pub file_path: String,
    pub file_name: String,
    pub file_size_bytes: i64,
    pub backup_kind: String,
    pub jalali_week_key: String,
    pub created_at: String,
}
