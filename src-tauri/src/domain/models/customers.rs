use super::repairs::RepairTicketRecord;
use super::sales::SaleRecord;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerRecord {
    pub id: String,
    pub full_name: String,
    pub phone_number: String,
    pub secondary_phone: Option<String>,
    pub notes: Option<String>,
    pub balance: i64,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerInput {
    pub id: Option<String>,
    pub full_name: String,
    pub phone_number: String,
    pub secondary_phone: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerLedgerEntryRecord {
    pub id: String,
    pub customer_id: String,
    pub entry_kind: String,
    pub amount: i64,
    pub reference_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerLedgerAdjustmentInput {
    pub customer_id: String,
    pub entry_kind: String,
    pub amount: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerHistory {
    pub customer: CustomerRecord,
    pub ledger_entries: Vec<CustomerLedgerEntryRecord>,
    pub recent_sales: Vec<SaleRecord>,
    pub repair_tickets: Vec<RepairTicketRecord>,
}
