use crate::domain::pricing::PriceRoundingStrategy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyUnit {
    Toman,
    Rial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dark,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrintPaperProfile {
    #[serde(rename = "thermal_80mm")]
    Thermal80mm,
    A5,
    A4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairStatus {
    Received,
    Diagnosing,
    InRepair,
    ReadyForPickup,
    Delivered,
    Cancelled,
}

impl RepairStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Received => "received",
            Self::Diagnosing => "diagnosing",
            Self::InRepair => "in_repair",
            Self::ReadyForPickup => "ready_for_pickup",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse_value(value: &str) -> Option<Self> {
        match value {
            "received" => Some(Self::Received),
            "diagnosing" => Some(Self::Diagnosing),
            "in_repair" => Some(Self::InRepair),
            "ready_for_pickup" => Some(Self::ReadyForPickup),
            "delivered" => Some(Self::Delivered),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    CardTransfer,
    CreditLedger,
}

impl PaymentMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::CardTransfer => "card_transfer",
            Self::CreditLedger => "credit_ledger",
        }
    }

    pub fn parse_value(value: &str) -> Option<Self> {
        match value {
            "cash" => Some(Self::Cash),
            "card_transfer" => Some(Self::CardTransfer),
            "credit_ledger" => Some(Self::CreditLedger),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaleStatus {
    Completed,
    Voided,
}

impl SaleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Voided => "voided",
        }
    }

    pub fn parse_value(value: &str) -> Option<Self> {
        match value {
            "completed" => Some(Self::Completed),
            "voided" => Some(Self::Voided),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CashflowPeriod {
    Daily,
    Weekly,
    Monthly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColorTokens {
    pub background: String,
    pub surface: String,
    pub surface_elevated: String,
    pub border: String,
    pub foreground: String,
    pub muted: String,
    pub primary: String,
    pub primary_foreground: String,
    pub accent: String,
}

pub const DEFAULT_AUTO_LOCK_MINUTES: usize = 15;

fn default_auto_lock_minutes() -> usize {
    DEFAULT_AUTO_LOCK_MINUTES
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopConfiguration {
    pub shop_name: String,
    pub phone_number: String,
    pub address: String,
    pub currency_unit: CurrencyUnit,
    pub has_repairs_module: bool,
    pub stale_price_threshold_days: i64,
    pub print_paper_profile: PrintPaperProfile,
    pub backup_directory_path: String,
    pub backup_retention_weeks: usize,
    pub theme_mode: ThemeMode,
    pub custom_theme_tokens: Option<ThemeColorTokens>,
    #[serde(default = "default_auto_lock_minutes")]
    pub auto_lock_minutes: usize,
    pub is_initialized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapState {
    pub configuration: ShopConfiguration,
    pub is_locked: bool,
    pub has_weekly_backup: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupShopInput {
    pub shop_name: String,
    pub phone_number: String,
    pub address: String,
    pub currency_unit: CurrencyUnit,
    pub has_repairs_module: bool,
    pub print_paper_profile: PrintPaperProfile,
    pub backup_directory_path: String,
    pub owner_pin: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShopConfigurationInput {
    pub shop_name: String,
    pub phone_number: String,
    pub address: String,
    pub currency_unit: CurrencyUnit,
    pub has_repairs_module: bool,
    pub stale_price_threshold_days: i64,
    pub print_paper_profile: PrintPaperProfile,
    pub backup_directory_path: String,
    pub backup_retention_weeks: usize,
    pub theme_mode: ThemeMode,
    pub custom_theme_tokens: Option<ThemeColorTokens>,
    #[serde(default = "default_auto_lock_minutes")]
    pub auto_lock_minutes: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameCategoryInput {
    pub category_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePinInput {
    pub current_pin: String,
    pub new_pin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRecord {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductRecord {
    pub id: String,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub name: String,
    pub unit: String,
    pub purchase_price: i64,
    pub selling_price: i64,
    pub stock_quantity: f64,
    pub minimum_stock_alert: f64,
    pub custom_attributes: HashMap<String, String>,
    pub price_updated_at: String,
    pub is_price_stale: bool,
    pub is_low_stock: bool,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductInput {
    pub id: Option<String>,
    pub category_id: Option<String>,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub name: String,
    pub unit: String,
    pub purchase_price: i64,
    pub selling_price: i64,
    pub stock_quantity: f64,
    pub minimum_stock_alert: f64,
    pub custom_attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkPriceUpdateInput {
    pub category_id: Option<String>,
    pub percentage_change: f64,
    pub rounding_strategy: PriceRoundingStrategy,
    pub should_only_update_stale: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkPricePreviewItem {
    pub product_id: String,
    pub product_name: String,
    pub current_selling_price: i64,
    pub adjusted_selling_price: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkPriceUpdateResult {
    pub updated_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceHistoryRecord {
    pub id: String,
    pub product_id: String,
    pub previous_selling_price: i64,
    pub new_selling_price: i64,
    pub change_reason: String,
    pub created_at: String,
}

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

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleItemInput {
    pub product_id: String,
    pub quantity: f64,
    pub unit_selling_price: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSaleInput {
    pub customer_id: Option<String>,
    pub items: Vec<SaleItemInput>,
    pub discount_amount: i64,
    pub paid_amount: i64,
    pub payment_method: PaymentMethod,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleItemRecord {
    pub id: String,
    pub product_id: String,
    pub product_name_snapshot: String,
    pub quantity: f64,
    pub unit_purchase_price: i64,
    pub unit_selling_price: i64,
    pub line_total: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleRecord {
    pub id: String,
    pub invoice_number: i64,
    pub customer_id: Option<String>,
    pub customer_name: Option<String>,
    pub subtotal_amount: i64,
    pub discount_amount: i64,
    pub total_amount: i64,
    pub paid_amount: i64,
    pub payment_method: PaymentMethod,
    pub status: SaleStatus,
    pub notes: Option<String>,
    pub created_at: String,
    pub items: Vec<SaleItemRecord>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairTicketInput {
    pub id: Option<String>,
    pub customer_id: String,
    pub device_name: String,
    pub device_serial: Option<String>,
    pub reported_issue: String,
    pub technician_notes: Option<String>,
    pub estimated_cost: i64,
    pub labor_fee: i64,
    pub deposit_paid: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairPartInput {
    pub repair_ticket_id: String,
    pub product_id: String,
    pub quantity: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairSettlementInput {
    pub ticket_id: String,
    pub labor_fee: i64,
    pub settlement_paid_amount: i64,
    pub payment_method: PaymentMethod,
    pub technician_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairPartRecord {
    pub id: String,
    pub repair_ticket_id: String,
    pub product_id: String,
    pub product_name_snapshot: String,
    pub quantity: f64,
    pub unit_purchase_price: i64,
    pub unit_selling_price: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairTicketRecord {
    pub id: String,
    pub ticket_number: i64,
    pub customer_id: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub device_name: String,
    pub device_serial: Option<String>,
    pub reported_issue: String,
    pub technician_notes: Option<String>,
    pub status: RepairStatus,
    pub estimated_cost: i64,
    pub labor_fee: i64,
    pub deposit_paid: i64,
    pub settlement_paid_amount: i64,
    pub parts_total: i64,
    pub received_at: String,
    pub completed_at: Option<String>,
    pub delivered_at: Option<String>,
    pub updated_at: String,
    pub parts: Vec<RepairPartRecord>,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerHistory {
    pub customer: CustomerRecord,
    pub ledger_entries: Vec<CustomerLedgerEntryRecord>,
    pub recent_sales: Vec<SaleRecord>,
    pub repair_tickets: Vec<RepairTicketRecord>,
}
