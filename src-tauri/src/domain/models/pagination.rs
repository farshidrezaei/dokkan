use super::customers::CustomerRecord;
use super::repairs::RepairStatus;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PagedResult<T> {
    pub items: Vec<T>,
    pub total_count: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSearchFilter {
    pub include_archived: bool,
    pub search_query: Option<String>,
    pub category_id: Option<String>,
    pub only_stale_prices: bool,
    pub only_low_stock: bool,
    #[serde(default)]
    pub in_stock_only: bool,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerSearchFilter {
    pub include_archived: bool,
    pub search_query: Option<String>,
    pub debtors_only: bool,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerSearchResult {
    pub items: Vec<CustomerRecord>,
    pub total_count: usize,
    pub total_receivables: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairSearchFilter {
    pub search_query: Option<String>,
    pub status: Option<RepairStatus>,
    pub limit: usize,
    pub offset: usize,
}
