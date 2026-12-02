use crate::domain::pricing::PriceRoundingStrategy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameCategoryInput {
    pub category_id: String,
    pub name: String,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementRecord {
    pub id: String,
    pub product_id: String,
    pub movement_kind: String,
    pub quantity_delta: f64,
    pub quantity_after: f64,
    pub reference_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseInvoiceItemInput {
    pub product_id: String,
    pub quantity: f64,
    pub unit_purchase_price: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePurchaseInvoiceInput {
    pub supplier_name: String,
    pub items: Vec<PurchaseInvoiceItemInput>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseInvoiceItemRecord {
    pub id: String,
    pub product_id: String,
    pub product_name_snapshot: String,
    pub quantity: f64,
    pub unit_purchase_price: i64,
    pub line_total: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseInvoiceRecord {
    pub id: String,
    pub invoice_number: i64,
    pub supplier_name: String,
    pub total_amount: i64,
    pub notes: Option<String>,
    pub created_at: String,
    pub items: Vec<PurchaseInvoiceItemRecord>,
}
