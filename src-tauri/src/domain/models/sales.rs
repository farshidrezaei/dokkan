use serde::{Deserialize, Serialize};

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
    #[serde(default)]
    pub cash_paid_amount: Option<i64>,
    #[serde(default)]
    pub card_paid_amount: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleReturnItemInput {
    pub sale_item_id: String,
    pub quantity: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSaleReturnInput {
    pub sale_id: String,
    pub items: Vec<SaleReturnItemInput>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleReturnRecord {
    pub id: String,
    pub sale_id: String,
    pub total_refund_amount: i64,
    pub notes: Option<String>,
    pub created_at: String,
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
